//! The history screen's controller: the entries opened on this device, the latest first. The
//! entry screen records each one it shows; this screen lists them and hands one back to the
//! entry screen by its id.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use flutter_rust_bridge::frb;
use tolk_history::{History, Visit, Visited};

/// How many visits the screen lists.
const LIMIT: usize = 500;

/// The history screen's whole state, pulled after every change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryView {
    /// The latest first; empty when nothing was opened yet.
    Listed {
        items: Vec<HistoryItem>,
    },
    Failed {
        message: String,
    },
}

/// An opened entry as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryItem {
    /// What opens it again (`EntryController::visited`).
    pub visit: i64,
    /// As written for reading, stress marks and all (`соба́ка`).
    pub headword: String,
    /// Its pack's languages, as codes (`ru`, `en`).
    pub headword_language: String,
    pub gloss_language: String,
    pub part_of_speech: Option<String>,
    /// The first sense on one line, as it read when the entry was opened.
    pub summary: Option<String>,
}

/// Opens the history in `dir`, the app's support directory. Until it is open, entries are shown
/// but not remembered, and no history screen can be made.
#[frb(sync)]
pub fn open_history(dir: String) -> Result<(), String> {
    let history =
        History::open(&Path::new(&dir).join("history.sqlite")).map_err(|e| e.to_string())?;
    // A second open, as after a hot restart, keeps the first.
    let _ = HISTORY.set(Arc::new(HistoryStore::new(history)));
    Ok(())
}

static HISTORY: OnceLock<Arc<HistoryStore>> = OnceLock::new();

/// The history opened by [`open_history`], for the screens' controllers.
pub(crate) fn history() -> Result<Arc<HistoryStore>, String> {
    HISTORY
        .get()
        .cloned()
        .ok_or_else(|| "the history is not open".to_owned())
}

/// The history, shared by the screens that read and write it.
pub(crate) struct HistoryStore {
    history: Mutex<History>,
}

impl HistoryStore {
    pub(crate) fn new(history: History) -> HistoryStore {
        HistoryStore {
            history: Mutex::new(history),
        }
    }

    fn history(&self) -> MutexGuard<'_, History> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Records that `visit` was opened at `at`, seconds since the Unix epoch.
    pub(crate) fn record(&self, visit: &Visit, at: i64) -> Result<(), String> {
        self.history().record(visit, at).map_err(|e| e.to_string())
    }

    /// The visit `id`, or `None` when it is no longer in the history.
    pub(crate) fn visited(&self, id: i64) -> Result<Option<Visited>, String> {
        self.history().visited(id).map_err(|e| e.to_string())
    }

    fn view(&self) -> HistoryView {
        match self.history().recent(LIMIT) {
            Ok(visits) => HistoryView::Listed {
                items: visits.into_iter().map(item).collect(),
            },
            Err(error) => HistoryView::Failed {
                message: error.to_string(),
            },
        }
    }

    fn clear(&self) -> Result<(), String> {
        self.history().clear().map_err(|e| e.to_string())
    }
}

/// One history screen. Created when the screen opens; nothing runs in its background, so it has
/// no `close()`.
#[frb(opaque)]
pub struct HistoryController {
    store: Arc<HistoryStore>,
    view: Mutex<HistoryView>,
}

impl HistoryController {
    /// Reads the history. Fails when it is not open.
    #[frb(sync)]
    pub fn new() -> Result<HistoryController, String> {
        Ok(HistoryController::over(history()?))
    }

    #[frb(ignore)]
    fn over(store: Arc<HistoryStore>) -> HistoryController {
        let view = Mutex::new(store.view());
        HistoryController { store, view }
    }

    /// Reads the history again, as entries opened from the screen moved to the top. Returns
    /// whether the view changed.
    #[frb(sync)]
    pub fn refresh(&self) -> bool {
        self.show(self.store.view())
    }

    /// Forgets every opened entry. Returns whether the view changed.
    #[frb(sync)]
    pub fn clear(&self) -> bool {
        self.show(match self.store.clear() {
            Ok(()) => self.store.view(),
            Err(message) => HistoryView::Failed { message },
        })
    }

    #[frb(sync)]
    pub fn view(&self) -> HistoryView {
        self.current().clone()
    }

    fn current(&self) -> MutexGuard<'_, HistoryView> {
        self.view.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn show(&self, view: HistoryView) -> bool {
        let mut current = self.current();
        let changed = *current != view;
        *current = view;
        changed
    }
}

fn item(visited: Visited) -> HistoryItem {
    let Visited { id, visit, .. } = visited;
    HistoryItem {
        visit: id,
        headword: visit.headword,
        headword_language: visit.headword_language,
        gloss_language: visit.gloss_language,
        part_of_speech: visit.part_of_speech,
        summary: visit.summary,
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::sync::Arc;

    use tempfile::TempDir;
    use tolk_history::{History, Visit};

    use super::{HistoryController, HistoryItem, HistoryStore, HistoryView};

    type TestResult = Result<(), Box<dyn Error>>;

    fn visit(entry: i64, headword: &str) -> Visit {
        Visit {
            pack: "ru-en".to_owned(),
            entry,
            headword: headword.to_owned(),
            part_of_speech: Some("noun".to_owned()),
            summary: Some("dog".to_owned()),
            headword_language: "ru".to_owned(),
            gloss_language: "en".to_owned(),
        }
    }

    fn headwords(view: HistoryView) -> Vec<String> {
        match view {
            HistoryView::Listed { items } => items.into_iter().map(|item| item.headword).collect(),
            HistoryView::Failed { message } => vec![message],
        }
    }

    #[test]
    fn the_screen_lists_the_latest_first_and_follows_a_refresh() -> TestResult {
        let dir = TempDir::new()?;
        let store = Arc::new(HistoryStore::new(History::open(
            &dir.path().join("history.sqlite"),
        )?));
        store.record(&visit(1, "соба́ка"), 100)?;
        store.record(&visit(2, "пёс"), 200)?;
        let controller = HistoryController::over(Arc::clone(&store));
        let HistoryView::Listed { items } = controller.view() else {
            return Err("not listed".into());
        };
        assert_eq!(
            items[1],
            HistoryItem {
                visit: items[1].visit,
                headword: "соба́ка".to_owned(),
                headword_language: "ru".to_owned(),
                gloss_language: "en".to_owned(),
                part_of_speech: Some("noun".to_owned()),
                summary: Some("dog".to_owned()),
            }
        );
        assert_eq!(headwords(controller.view()), ["пёс", "соба́ка"]);

        assert!(!controller.refresh());
        store.record(&visit(1, "соба́ка"), 300)?;
        assert!(controller.refresh());
        assert_eq!(headwords(controller.view()), ["соба́ка", "пёс"]);
        Ok(())
    }

    #[test]
    fn clearing_empties_the_list() -> TestResult {
        let dir = TempDir::new()?;
        let store = Arc::new(HistoryStore::new(History::open(
            &dir.path().join("history.sqlite"),
        )?));
        store.record(&visit(1, "соба́ка"), 100)?;
        let controller = HistoryController::over(store);
        assert!(controller.clear());
        assert_eq!(controller.view(), HistoryView::Listed { items: vec![] });
        assert!(!controller.clear());
        Ok(())
    }
}
