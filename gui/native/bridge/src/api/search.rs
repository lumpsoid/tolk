//! The search screen's controller: what is typed, looked up in every installed pack as it is
//! typed. The packs are opened on a thread, when the screen opens and again whenever a pack is
//! installed or removed, and the screen is pinged when they are in.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use flutter_rust_bridge::frb;

use crate::api::packs::{PacksInner, library};
use crate::frb_generated::StreamSink;
use crate::search::Search;

/// The search screen's whole state, pulled after every change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchView {
    pub query: String,
    pub results: SearchResults,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchResults {
    /// The packs are being opened.
    Opening,
    /// No pack is installed: the packs screen is where to get one.
    NoPacks,
    /// Nothing is typed.
    Idle,
    /// What the query found, best first. Empty when nothing matches.
    Found {
        hits: Vec<SearchHit>,
    },
    Failed {
        message: String,
    },
}

/// An entry as the result list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// The pack the entry is in, and its place there: together, what opens the entry.
    pub pack: String,
    pub entry: i64,
    /// As written for reading, stress marks and all (`соба́ка`).
    pub headword: String,
    /// The pack's languages, as codes (`ru`, `en`).
    pub headword_language: String,
    pub gloss_language: String,
    pub part_of_speech: Option<String>,
    /// The first sense on one line.
    pub summary: Option<String>,
    pub kind: HitKind,
}

/// How an entry matched the query, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitKind {
    /// The headword as typed.
    Exact,
    /// The headword, but for case, diacritics or script.
    Folded,
    /// One of the headword's forms.
    Form,
    /// A headword or form that starts with the query.
    Prefix,
    /// A headword or form a typo or two away.
    Fuzzy,
}

/// One search screen. Created when the screen opens, closed when it goes.
#[frb(opaque)]
pub struct SearchController {
    inner: Arc<SearchInner>,
    library: Arc<PacksInner>,
    /// This controller's key among the library's watchers.
    watcher: u64,
}

/// What the thread opening the packs shares with the controller.
struct SearchInner {
    search: Mutex<Search>,
    notify: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
}

impl SearchController {
    /// Starts opening the installed packs. Fails when the library is not open.
    #[frb(sync)]
    pub fn new() -> Result<SearchController, String> {
        Ok(SearchController::over(library()?))
    }

    #[frb(ignore)]
    fn over(library: Arc<PacksInner>) -> SearchController {
        let inner = Arc::new(SearchInner {
            search: Mutex::new(Search::new()),
            notify: Mutex::new(None),
        });
        let watcher = library.new_listener();
        let (watching, packs) = (Arc::clone(&inner), Arc::clone(&library));
        library.watch(watcher, Box::new(move || watching.reopen(&packs)));
        inner.reopen(&library);
        SearchController {
            inner,
            library,
            watcher,
        }
    }

    /// The stream that ticks when the packs are opened, or opened again, and the results with
    /// them. A query reports its own change in its return value instead.
    #[frb(sync)]
    pub fn changes(&self, sink: StreamSink<()>) {
        self.on_change(Box::new(move || {
            let _ = sink.add(());
        }));
    }

    /// Looks `query` up. Returns whether the view changed.
    #[frb(sync)]
    pub fn submit(&self, query: String) -> bool {
        self.inner.search().submit(query)
    }

    #[frb(sync)]
    pub fn view(&self) -> SearchView {
        self.inner.search().view()
    }

    /// Stops ticking and stops following installs and removals.
    #[frb(sync)]
    pub fn close(&self) {
        self.library.unwatch(self.watcher);
        *self.inner.notify() = None;
    }

    /// Sets what opening the packs calls once it changed the view.
    fn on_change(&self, notify: Box<dyn Fn() + Send + Sync>) {
        *self.inner.notify() = Some(notify);
    }
}

impl SearchInner {
    fn search(&self) -> MutexGuard<'_, Search> {
        self.search.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn notify(&self) -> MutexGuard<'_, Option<Box<dyn Fn() + Send + Sync>>> {
        self.notify.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Opens the library's packs on a thread, then searches them for the query. Opening reads
    /// each pack's key set, too slow for the thread that draws the screen.
    fn reopen(self: &Arc<SearchInner>, library: &Arc<PacksInner>) {
        let generation = self.search().reopen();
        let (inner, library) = (Arc::clone(self), Arc::clone(library));
        thread::spawn(move || {
            let packs = library.open_packs();
            let changed = inner.search().reopened(generation, packs);
            if changed && let Some(notify) = &*inner.notify() {
                notify();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;
    use std::path::Path;
    use std::sync::mpsc::{self, Receiver};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::time::Duration;

    use tempfile::TempDir;
    use tolk_library::Library;
    use tolk_pack::{Entry, Key, KeyKind, Language, PackInfo, PackWriter, Sense};

    use super::{HitKind, SearchController, SearchResults, SearchView};
    use crate::api::packs::PacksInner;
    use crate::network::{Body, Network};

    /// Tests return `Result` rather than unwrap, which the crate's lints deny.
    type TestResult = Result<(), Box<dyn Error>>;

    /// How long a test waits for the packs to open before failing.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Search never downloads.
    struct NoNetwork;

    impl Network for NoNetwork {
        fn get(&self, url: &str) -> Result<Body, String> {
            Err(format!("offline: {url}"))
        }
    }

    /// Writes the pack `id` into the library in `dir`, one entry per `(headword, gloss, forms)`.
    fn write_pack(
        dir: &Path,
        id: &str,
        headword_language: &str,
        entries: &[(&str, &str, &[&str])],
    ) -> TestResult {
        let info = PackInfo {
            id: id.to_owned(),
            title: id.to_owned(),
            headword_language: Language::parse(headword_language)?,
            gloss_language: Language::parse("en")?,
            source: "hand-written".to_owned(),
            source_version: "2026-12-01".to_owned(),
            license: "CC BY-SA 4.0".to_owned(),
            attribution: "Wiktionary contributors".to_owned(),
        };
        let mut writer = PackWriter::create(&dir.join(format!("{id}.pack")), &info)?;
        for (headword, gloss, forms) in entries {
            let entry = Entry {
                headword: (*headword).to_owned(),
                part_of_speech: Some("noun".to_owned()),
                pronunciations: vec![],
                senses: vec![Sense {
                    context: None,
                    gloss: (*gloss).to_owned(),
                    labels: vec![],
                    examples: vec![],
                    see: None,
                }],
                forms: vec![],
                related: vec![],
                etymology: None,
            };
            let text = |text: &str| tolk_keys::key(text, &info.headword_language);
            let mut keys = vec![Key {
                text: text(headword),
                kind: KeyKind::Headword,
            }];
            keys.extend(forms.iter().map(|form| Key {
                text: text(form),
                kind: KeyKind::Form,
            }));
            writer.add(&entry, &keys)?;
        }
        writer.finish()?;
        Ok(())
    }

    fn russian(dir: &Path) -> TestResult {
        write_pack(
            dir,
            "ru-en",
            "ru",
            &[
                ("соба́ка", "dog", &["собаки", "собакой"]),
                ("собо́р", "cathedral", &[]),
                ("ко́шка", "cat", &[]),
            ],
        )
    }

    /// The library, a search controller over it, and the pings of its changes.
    type Searching = (Arc<PacksInner>, SearchController, Receiver<()>);

    /// Searching the library in `dir`.
    fn controller(dir: &Path) -> Result<Searching, Box<dyn Error>> {
        let library = PacksInner::new(Library::open(dir)?, Arc::new(NoNetwork))?;
        let (ping, pings) = mpsc::channel();
        let ping = Mutex::new(ping);
        let controller = SearchController::over(Arc::clone(&library));
        controller.on_change(Box::new(move || {
            let _ = ping.lock().unwrap_or_else(PoisonError::into_inner).send(());
        }));
        Ok((library, controller, pings))
    }

    /// Waits for pings until the view passes `done`.
    fn wait(
        controller: &SearchController,
        pings: &Receiver<()>,
        done: impl Fn(&SearchView) -> bool,
    ) -> Result<SearchView, Box<dyn Error>> {
        loop {
            let view = controller.view();
            if done(&view) {
                return Ok(view);
            }
            pings
                .recv_timeout(PATIENCE)
                .map_err(|_| format!("still {view:?}"))?;
        }
    }

    fn opened(view: &SearchView) -> bool {
        view.results != SearchResults::Opening
    }

    /// The headwords and kinds the view lists.
    fn found(view: &SearchView) -> Vec<(String, HitKind)> {
        match &view.results {
            SearchResults::Found { hits } => hits
                .iter()
                .map(|hit| (hit.headword.clone(), hit.kind))
                .collect(),
            _ => vec![],
        }
    }

    #[test]
    fn typing_lists_what_matches_best_first() -> TestResult {
        let dir = TempDir::new()?;
        russian(dir.path())?;
        let (_library, controller, pings) = controller(dir.path())?;
        let view = wait(&controller, &pings, opened)?;
        assert_eq!(view.results, SearchResults::Idle);

        assert!(controller.submit("соб".to_owned()));
        assert!(!controller.submit("соб".to_owned()));
        let view = controller.view();
        assert_eq!(view.query, "соб");
        assert_eq!(
            found(&view),
            [
                ("соба́ка".to_owned(), HitKind::Prefix),
                ("собо́р".to_owned(), HitKind::Prefix),
            ]
        );

        controller.submit("собаки".to_owned());
        assert_eq!(
            found(&controller.view()),
            [("соба́ка".to_owned(), HitKind::Form)]
        );
        Ok(())
    }

    #[test]
    fn a_hit_carries_what_the_list_shows_and_what_opens_it() -> TestResult {
        let dir = TempDir::new()?;
        russian(dir.path())?;
        let (_library, controller, pings) = controller(dir.path())?;
        wait(&controller, &pings, opened)?;
        controller.submit("кошка".to_owned());
        let SearchResults::Found { hits } = controller.view().results else {
            return Err("nothing found".into());
        };
        let hit = &hits[0];
        assert_eq!(hit.pack, "ru-en");
        assert_eq!(hit.headword_language, "ru");
        assert_eq!(hit.gloss_language, "en");
        assert_eq!(hit.part_of_speech.as_deref(), Some("noun"));
        assert_eq!(hit.summary.as_deref(), Some("cat"));
        assert_eq!(hit.kind, HitKind::Exact);
        let pack = tolk_pack::Pack::open(&dir.path().join("ru-en.pack"))?;
        let entries = pack.entries_for("кошка")?;
        assert_eq!(i64::from(entries[0].0), hit.entry);
        Ok(())
    }

    #[test]
    fn nothing_typed_or_nothing_found_lists_nothing() -> TestResult {
        let dir = TempDir::new()?;
        russian(dir.path())?;
        let (_library, controller, pings) = controller(dir.path())?;
        wait(&controller, &pings, opened)?;
        controller.submit("   ".to_owned());
        assert_eq!(controller.view().results, SearchResults::Idle);
        controller.submit("жираф".to_owned());
        assert_eq!(
            controller.view().results,
            SearchResults::Found { hits: vec![] }
        );
        Ok(())
    }

    #[test]
    fn an_empty_library_has_no_packs_to_search() -> TestResult {
        let dir = TempDir::new()?;
        let (_library, controller, pings) = controller(dir.path())?;
        let view = wait(&controller, &pings, opened)?;
        assert_eq!(view.results, SearchResults::NoPacks);
        controller.submit("собака".to_owned());
        assert_eq!(controller.view().results, SearchResults::NoPacks);
        Ok(())
    }

    #[test]
    fn an_installed_or_removed_pack_is_searched_or_not_from_then_on() -> TestResult {
        let dir = TempDir::new()?;
        let (library, controller, pings) = controller(dir.path())?;
        wait(&controller, &pings, opened)?;
        controller.submit("собака".to_owned());

        russian(dir.path())?;
        library.packs_changed();
        let view = wait(&controller, &pings, |view| !found(view).is_empty())?;
        assert_eq!(found(&view), [("соба́ка".to_owned(), HitKind::Exact)]);

        fs::remove_file(dir.path().join("ru-en.pack"))?;
        library.packs_changed();
        let view = wait(&controller, &pings, |view| {
            view.results == SearchResults::NoPacks
        })?;
        assert_eq!(view.query, "собака");
        Ok(())
    }

    #[test]
    fn a_closed_controller_follows_no_installs() -> TestResult {
        let dir = TempDir::new()?;
        let (library, controller, pings) = controller(dir.path())?;
        wait(&controller, &pings, opened)?;
        controller.close();
        russian(dir.path())?;
        // Unwatched, so nothing reopens the packs: no thread to wait for.
        library.packs_changed();
        assert_eq!(controller.view().results, SearchResults::NoPacks);
        Ok(())
    }
}
