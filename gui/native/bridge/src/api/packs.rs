//! The packs screen's controller: the catalog of packs to download, and the packs installed. The
//! library and its downloads are the app's, opened once at startup; each screen gets a controller
//! over them, so a download goes on when the screen closes.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;

use flutter_rust_bridge::frb;
use tolk_library::Library;
use tolk_pack::{Catalog, Pack};

use crate::frb_generated::StreamSink;
use crate::network::{Live, Network};
use crate::packs::{InstallJob, Packs};

/// Where the app reads the catalog of the latest pack release.
const CATALOG_URL: &str =
    "https://github.com/lumpsoid/tolk-data/releases/latest/download/catalog.json";

/// A catalog is a few kilobytes; more than this is not one.
const CATALOG_LIMIT: u64 = 1 << 20;

/// The packs screen's whole state, pulled after every change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacksView {
    pub catalog: CatalogStatus,
    /// The catalog's packs in its order, then installed packs it does not offer.
    pub packs: Vec<PackItem>,
}

/// Where the catalog stands. Installed packs are listed whatever it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogStatus {
    Idle,
    Loading,
    Loaded,
    Failed {
        message: String,
    },
    /// The catalog's packs are made for another version of the app.
    Unsupported,
}

/// A pack as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackItem {
    pub id: String,
    /// The id when the pack is known by nothing else: installed, unreadable and not offered.
    pub title: String,
    /// The source's version or date, as display text.
    pub source_version: Option<String>,
    /// What there is to download (`51 MB`), when the catalog offers the pack.
    pub download_size: Option<String>,
    /// The space the pack takes once installed (`137 MB`), when the catalog offers it.
    pub unpacked_size: Option<String>,
    pub state: PackState,
    /// Why the last install or removal of this pack failed.
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackState {
    /// Offered, not installed.
    Available,
    /// `percent` of the download, 0 to 100, has arrived.
    Downloading {
        percent: u32,
    },
    Installed,
    /// Installed, and the catalog offers a newer build.
    UpdateAvailable,
    /// Installed, but this app cannot open it. Installing it again replaces it.
    Unreadable {
        reason: String,
    },
}

/// Opens the pack library under `dir`, the app's support directory. Every packs screen works on
/// it; before it is open, none can be made.
#[frb(sync)]
pub fn open_library(dir: String) -> Result<(), String> {
    let library = Library::open(&Path::new(&dir).join("packs")).map_err(|e| e.to_string())?;
    let inner = PacksInner::new(library, Arc::new(Live::new()))?;
    // A second open, as after a hot restart, keeps the first.
    let _ = LIBRARY.set(inner);
    Ok(())
}

static LIBRARY: OnceLock<Arc<PacksInner>> = OnceLock::new();

/// The library opened by [`open_library`], for the screens' controllers.
pub(crate) fn library() -> Result<Arc<PacksInner>, String> {
    LIBRARY
        .get()
        .cloned()
        .ok_or_else(|| "the pack library is not open".to_owned())
}

/// One packs screen. Created when the screen opens, closed when it goes.
#[frb(opaque)]
pub struct PacksController {
    inner: Arc<PacksInner>,
    /// This controller's key in the library's listeners.
    listener: u64,
}

/// What the library's worker threads share with the controllers: the machine, the library on
/// disk, the network and the callbacks that ping Dart.
pub(crate) struct PacksInner {
    packs: Mutex<Packs>,
    library: Library,
    network: Arc<dyn Network>,
    listeners: Mutex<Listeners>,
    /// Called when a pack is installed or removed, as the search screen reopens its packs then.
    watchers: Mutex<Listeners>,
    next_listener: AtomicU64,
}

/// Callbacks by listener key.
type Listeners = HashMap<u64, Box<dyn Fn() + Send + Sync>>;

impl PacksController {
    /// Fetches the catalog unless it has it. Fails when the library is not open.
    #[frb(sync)]
    pub fn new() -> Result<PacksController, String> {
        Ok(PacksController::over(library()?))
    }

    #[frb(ignore)]
    fn over(inner: Arc<PacksInner>) -> PacksController {
        let listener = inner.new_listener();
        let generation = inner.packs().open();
        if let Some(generation) = generation {
            inner.fetch_catalog(generation);
        }
        PacksController { inner, listener }
    }

    /// The stream that ticks when work in the background changes the view. An intent reports its
    /// own change in its return value instead.
    #[frb(sync)]
    pub fn changes(&self, sink: StreamSink<()>) {
        self.on_change(Box::new(move || {
            let _ = sink.add(());
        }));
    }

    /// Fetches the catalog again. Returns whether the view changed.
    #[frb(sync)]
    pub fn refresh(&self) -> bool {
        let generation = self.inner.packs().refresh();
        generation.inspect(|&generation| self.inner.fetch_catalog(generation));
        generation.is_some()
    }

    /// Downloads and installs the catalog's pack `id`, replacing an installed one. Returns
    /// whether the view changed.
    #[frb(sync)]
    pub fn install(&self, id: String) -> bool {
        let job = self.inner.packs().install(&id);
        let Some(job) = job else {
            return false;
        };
        Arc::clone(&self.inner).run_install(id, job);
        true
    }

    /// Stops the download of `id`. Returns whether the view changed.
    #[frb(sync)]
    pub fn cancel(&self, id: String) -> bool {
        self.inner.packs().cancel(&id)
    }

    /// Removes the installed pack `id`. Returns whether the view changed.
    #[frb(sync)]
    pub fn remove(&self, id: String) -> bool {
        let mut packs = self.inner.packs();
        if !packs.remove(&id) {
            return false;
        }
        // Held across the removal: a quick unlink, and no install of `id` can land in between.
        let result = self.inner.library.remove(&id).map_err(|e| e.to_string());
        let removed = result.is_ok();
        packs.removed(&id, result);
        drop(packs);
        if removed {
            self.inner.packs_changed();
        }
        true
    }

    #[frb(sync)]
    pub fn view(&self) -> PacksView {
        self.inner.packs().view()
    }

    /// Stops ticking. Downloads go on.
    #[frb(sync)]
    pub fn close(&self) {
        self.inner.listeners().remove(&self.listener);
    }

    /// Sets what work that changed the view calls. Replaces this controller's earlier one.
    fn on_change(&self, notify: Box<dyn Fn() + Send + Sync>) {
        self.inner.listeners().insert(self.listener, notify);
    }
}

impl PacksInner {
    pub(crate) fn new(
        library: Library,
        network: Arc<dyn Network>,
    ) -> Result<Arc<PacksInner>, String> {
        let installed = library.installed().map_err(|e| e.to_string())?;
        Ok(Arc::new(PacksInner {
            packs: Mutex::new(Packs::new(installed)),
            library,
            network,
            listeners: Mutex::new(HashMap::new()),
            watchers: Mutex::new(HashMap::new()),
            next_listener: AtomicU64::new(0),
        }))
    }

    fn packs(&self) -> MutexGuard<'_, Packs> {
        self.packs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn listeners(&self) -> MutexGuard<'_, Listeners> {
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn watchers(&self) -> MutexGuard<'_, Listeners> {
        self.watchers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A key for a new listener or watcher.
    pub(crate) fn new_listener(&self) -> u64 {
        self.next_listener.fetch_add(1, Ordering::Relaxed)
    }

    /// Calls `notify` whenever a pack is installed or removed, until [`PacksInner::unwatch`].
    pub(crate) fn watch(&self, key: u64, notify: Box<dyn Fn() + Send + Sync>) {
        self.watchers().insert(key, notify);
    }

    pub(crate) fn unwatch(&self, key: u64) {
        self.watchers().remove(&key);
    }

    /// Every pack in the library this app can open, opened for searching.
    pub(crate) fn open_packs(&self) -> Result<Vec<Pack>, String> {
        self.library.open_packs().map_err(|e| e.to_string())
    }

    /// The pack `id`, opened for reading, or `None` when it is not installed.
    pub(crate) fn open_pack(&self, id: &str) -> Result<Option<Pack>, String> {
        self.library.open_pack(id).map_err(|e| e.to_string())
    }

    /// Tells the watchers a pack was installed or removed.
    pub(crate) fn packs_changed(&self) {
        for notify in self.watchers().values() {
            notify();
        }
    }

    fn fetch_catalog(self: &Arc<PacksInner>, generation: u64) {
        let inner = Arc::clone(self);
        thread::spawn(move || {
            let catalog = inner.network.get(CATALOG_URL).and_then(|body| {
                serde_json::from_reader::<_, Catalog>(body.take(CATALOG_LIMIT))
                    .map_err(|e| format!("not a catalog: {e}"))
            });
            let changed = inner.packs().catalog_fetched(generation, catalog);
            if changed {
                inner.ping();
            }
        });
    }

    fn run_install(self: Arc<PacksInner>, id: String, job: InstallJob) {
        thread::spawn(move || {
            let InstallJob {
                generation,
                offer,
                cancel,
            } = job;
            let result = self.network.get(&offer.url).and_then(|body| {
                self.library
                    .install(&offer, body, &cancel, |received| {
                        let changed = self.packs().progress(&id, generation, received);
                        if changed {
                            self.ping();
                        }
                    })
                    .map_err(|e| e.to_string())
            });
            let installed = result.is_ok();
            let changed = self.packs().install_ended(&id, generation, result);
            if changed {
                self.ping();
            }
            // On disk whatever the machine made of it, as when a cancel came too late.
            if installed {
                self.packs_changed();
            }
        });
    }

    fn ping(&self) {
        for notify in self.listeners().values() {
            notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::error::Error;
    use std::fs;
    use std::io::{self, Cursor, Read};
    use std::path::Path;
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex, PoisonError};
    use std::thread;
    use std::time::{Duration, Instant};

    use sha2::{Digest, Sha256};
    use tempfile::TempDir;
    use tolk_library::Library;
    use tolk_pack::{
        Catalog, CatalogPack, Entry, FORMAT_VERSION, Key, KeyKind, Language, PackInfo, PackWriter,
        Sense,
    };

    use super::{CATALOG_URL, CatalogStatus, PackState, PacksController, PacksInner, PacksView};
    use crate::api::entry::EntryContent;
    use crate::network::{Body, Live, Network};

    /// Tests return `Result` rather than unwrap, which the crate's lints deny.
    type TestResult = Result<(), Box<dyn Error>>;

    /// How long a test waits for a worker thread before failing.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Answers each URL with canned bytes, or with a body a test holds back.
    #[derive(Default)]
    struct FakeNetwork {
        bodies: Mutex<HashMap<String, Vec<u8>>>,
        held: Mutex<HashMap<String, Held>>,
    }

    /// A body that gives its first half, then waits for `go` before the rest, and says on
    /// `dropped` when its reader is done with it.
    struct Held {
        bytes: Vec<u8>,
        go: Receiver<()>,
        dropped: Sender<()>,
    }

    impl Network for FakeNetwork {
        fn get(&self, url: &str) -> Result<Body, String> {
            if let Some(held) = lock(&self.held).remove(url) {
                return Ok(Box::new(HeldBody { held, position: 0 }));
            }
            let bytes = lock(&self.bodies).get(url).cloned();
            let bytes = bytes.ok_or_else(|| format!("404 {url}"))?;
            Ok(Box::new(Cursor::new(bytes)))
        }
    }

    struct HeldBody {
        held: Held,
        position: usize,
    }

    impl Read for HeldBody {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let half = self.held.bytes.len() / 2;
            if self.position == half {
                let _ = self.held.go.recv();
            }
            let end = if self.position < half {
                half
            } else {
                self.held.bytes.len()
            };
            let n = (end - self.position).min(buf.len());
            buf[..n].copy_from_slice(&self.held.bytes[self.position..self.position + n]);
            self.position += n;
            Ok(n)
        }
    }

    impl Drop for HeldBody {
        fn drop(&mut self) {
            let _ = self.held.dropped.send(());
        }
    }

    fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        mutex.lock().unwrap_or_else(PoisonError::into_inner)
    }

    impl FakeNetwork {
        fn serve(&self, url: &str, bytes: Vec<u8>) {
            lock(&self.bodies).insert(url.to_owned(), bytes);
        }

        fn serve_catalog(&self, packs: Vec<CatalogPack>) -> TestResult {
            let catalog = Catalog {
                format_version: FORMAT_VERSION,
                packs,
            };
            self.serve(CATALOG_URL, serde_json::to_vec(&catalog)?);
            Ok(())
        }

        /// Serves `bytes` at `url` held back after the first half: send on the returned sender
        /// to let the rest through. The receiver hears when the body is dropped.
        fn hold(&self, url: &str, bytes: Vec<u8>) -> (Sender<()>, Receiver<()>) {
            let (go, wait) = mpsc::channel();
            let (dropped, done) = mpsc::channel();
            lock(&self.held).insert(
                url.to_owned(),
                Held {
                    bytes,
                    go: wait,
                    dropped,
                },
            );
            (go, done)
        }
    }

    /// A one-entry pack `id` as its download: the catalog's entry for it and the bytes.
    fn download(id: &str) -> Result<(CatalogPack, Vec<u8>), Box<dyn Error>> {
        let info = PackInfo {
            id: id.to_owned(),
            title: "Russian-English".to_owned(),
            headword_language: Language::parse("ru")?,
            gloss_language: Language::parse("en")?,
            source: "hand-written".to_owned(),
            source_version: "2026-12-01".to_owned(),
            license: "CC BY-SA 4.0".to_owned(),
            attribution: "Wiktionary contributors".to_owned(),
        };
        let dir = TempDir::new()?;
        let path = dir.path().join("pack");
        let mut writer = PackWriter::create(&path, &info)?;
        let entry = Entry {
            headword: "собака".to_owned(),
            part_of_speech: None,
            pronunciations: vec![],
            senses: vec![Sense {
                context: None,
                gloss: "dog".to_owned(),
                labels: vec![],
                examples: vec![],
                see: None,
            }],
            forms: vec![],
            related: vec![],
            etymology: None,
        };
        let key = Key {
            text: "собака".to_owned(),
            kind: KeyKind::Headword,
        };
        writer.add(&entry, &[key])?;
        writer.finish()?;
        let unpacked = fs::read(&path)?;
        let bytes = zstd::encode_all(unpacked.as_slice(), 3)?;
        let offer = CatalogPack {
            url: format!("https://example.org/{id}.pack.zst"),
            size: bytes.len() as u64,
            sha256: Sha256::digest(&bytes)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
            unpacked_size: unpacked.len() as u64,
            info,
        };
        Ok((offer, bytes))
    }

    /// A controller over a library in `dir`, and the pings of its changes.
    fn controller(
        dir: &Path,
        network: Arc<dyn Network>,
    ) -> Result<(PacksController, Receiver<()>), Box<dyn Error>> {
        let inner = PacksInner::new(Library::open(dir)?, network)?;
        let controller = PacksController::over(inner);
        let (ping, pings) = mpsc::channel();
        let ping = Mutex::new(ping);
        controller.on_change(Box::new(move || {
            let _ = lock(&ping).send(());
        }));
        Ok((controller, pings))
    }

    /// Waits for pings until the view passes `done`.
    fn wait(
        controller: &PacksController,
        pings: &Receiver<()>,
        done: impl Fn(&PacksView) -> bool,
    ) -> Result<PacksView, Box<dyn Error>> {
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

    fn loaded(view: &PacksView) -> bool {
        view.catalog == CatalogStatus::Loaded
    }

    fn settled(view: &PacksView) -> bool {
        view.packs
            .iter()
            .all(|pack| !matches!(pack.state, PackState::Downloading { .. }))
    }

    fn files(dir: &Path) -> Result<Vec<String>, Box<dyn Error>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(dir)? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    #[test]
    fn opening_lists_the_catalog() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let (offer, _) = download("ru-en")?;
        network.serve_catalog(vec![offer])?;
        let (controller, pings) = controller(dir.path(), network)?;
        let view = wait(&controller, &pings, loaded)?;
        assert_eq!(view.packs.len(), 1);
        assert_eq!(view.packs[0].state, PackState::Available);
        Ok(())
    }

    #[test]
    fn a_catalog_that_cannot_be_fetched_says_why() -> TestResult {
        let dir = TempDir::new()?;
        let (controller, pings) = controller(dir.path(), Arc::new(FakeNetwork::default()))?;
        let view = wait(&controller, &pings, |view| {
            matches!(view.catalog, CatalogStatus::Failed { .. })
        })?;
        assert!(view.packs.is_empty());
        Ok(())
    }

    #[test]
    fn install_downloads_checks_and_installs_the_pack() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let (offer, bytes) = download("ru-en")?;
        network.serve(&offer.url, bytes);
        network.serve_catalog(vec![offer])?;
        let (controller, pings) = controller(dir.path(), network)?;
        wait(&controller, &pings, loaded)?;
        assert!(controller.install("ru-en".to_owned()));
        let view = wait(&controller, &pings, settled)?;
        assert_eq!(view.packs[0].state, PackState::Installed);
        assert_eq!(view.packs[0].error, None);
        assert_eq!(files(dir.path())?, ["ru-en.pack"]);
        Ok(())
    }

    #[test]
    fn a_download_that_fails_its_checksum_is_not_installed() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let (mut offer, bytes) = download("ru-en")?;
        offer.sha256 = "0".repeat(64);
        network.serve(&offer.url, bytes);
        network.serve_catalog(vec![offer])?;
        let (controller, pings) = controller(dir.path(), network)?;
        wait(&controller, &pings, loaded)?;
        controller.install("ru-en".to_owned());
        let view = wait(&controller, &pings, settled)?;
        assert_eq!(view.packs[0].state, PackState::Available);
        assert_eq!(
            view.packs[0].error.as_deref(),
            Some("the download does not match the catalog")
        );
        assert!(files(dir.path())?.is_empty());
        Ok(())
    }

    #[test]
    fn a_cancelled_download_stops_and_leaves_nothing() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let (offer, bytes) = download("ru-en")?;
        let (go, dropped) = network.hold(&offer.url, bytes);
        network.serve_catalog(vec![offer])?;
        let port: Arc<dyn Network> = network.clone();
        let (controller, pings) = controller(dir.path(), port)?;
        wait(&controller, &pings, loaded)?;
        controller.install("ru-en".to_owned());
        wait(&controller, &pings, |view| {
            matches!(
                view.packs[0].state,
                PackState::Downloading { percent } if percent > 0
            )
        })?;
        assert!(controller.cancel("ru-en".to_owned()));
        assert_eq!(controller.view().packs[0].state, PackState::Available);
        go.send(())?;
        dropped.recv_timeout(PATIENCE)?;
        // The worker deletes its part file just after it lets go of the body.
        let deadline = Instant::now() + PATIENCE;
        while !files(dir.path())?.is_empty() {
            assert!(Instant::now() < deadline, "the part file stayed");
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(controller.view().packs[0].state, PackState::Available);
        assert_eq!(controller.view().packs[0].error, None);
        Ok(())
    }

    #[test]
    fn remove_deletes_an_installed_pack() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let (offer, bytes) = download("ru-en")?;
        network.serve(&offer.url, bytes);
        network.serve_catalog(vec![offer])?;
        let (controller, pings) = controller(dir.path(), network)?;
        wait(&controller, &pings, loaded)?;
        controller.install("ru-en".to_owned());
        wait(&controller, &pings, settled)?;
        assert!(controller.remove("ru-en".to_owned()));
        assert_eq!(controller.view().packs[0].state, PackState::Available);
        assert!(files(dir.path())?.is_empty());
        assert!(!controller.remove("ru-en".to_owned()));
        Ok(())
    }

    #[test]
    fn installing_and_removing_a_pack_tell_the_watchers() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let (offer, mut bytes) = download("ru-en")?;
        let (other, _) = download("sh-en")?;
        network.serve(&offer.url, bytes.clone());
        bytes.push(0);
        network.serve(&other.url, bytes);
        network.serve_catalog(vec![offer, other])?;
        let inner = PacksInner::new(Library::open(dir.path())?, network)?;
        let (told, tellings) = mpsc::channel();
        let told = Mutex::new(told);
        inner.watch(
            inner.new_listener(),
            Box::new(move || {
                let _ = lock(&told).send(());
            }),
        );
        let controller = PacksController::over(inner);
        let (ping, pings) = mpsc::channel();
        let ping = Mutex::new(ping);
        controller.on_change(Box::new(move || {
            let _ = lock(&ping).send(());
        }));
        wait(&controller, &pings, loaded)?;
        // A failed install changes no pack.
        controller.install("sh-en".to_owned());
        wait(&controller, &pings, settled)?;
        assert!(tellings.try_recv().is_err());
        controller.install("ru-en".to_owned());
        wait(&controller, &pings, settled)?;
        tellings.recv_timeout(PATIENCE)?;
        controller.remove("ru-en".to_owned());
        tellings.recv_timeout(PATIENCE)?;
        Ok(())
    }

    #[test]
    fn a_closed_controller_is_not_pinged() -> TestResult {
        let dir = TempDir::new()?;
        let network = Arc::new(FakeNetwork::default());
        let catalog = serde_json::to_vec(&Catalog {
            format_version: FORMAT_VERSION,
            packs: vec![],
        })?;
        // Held, so the fetch cannot land before the close.
        let (go, dropped) = network.hold(CATALOG_URL, catalog);
        let port: Arc<dyn Network> = network.clone();
        let (controller, pings) = controller(dir.path(), port)?;
        controller.close();
        go.send(())?;
        dropped.recv_timeout(PATIENCE)?;
        // The fetch lands just after it lets go of the body.
        let deadline = Instant::now() + PATIENCE;
        while controller.view().catalog != CatalogStatus::Loaded {
            assert!(Instant::now() < deadline, "the catalog never landed");
            thread::sleep(Duration::from_millis(10));
        }
        assert!(pings.try_recv().is_err());
        Ok(())
    }

    /// Live: downloads the smallest real pack from the latest release, searches it and reads
    /// what it found.
    /// `cargo test -p bridge -- --ignored`
    #[test]
    #[ignore = "downloads from GitHub"]
    fn a_real_pack_installs_and_is_searchable() -> TestResult {
        let dir = TempDir::new()?;
        let (controller, pings) = controller(dir.path(), Arc::new(Live::new()))?;
        let view = wait(&controller, &pings, |view| {
            view.catalog != CatalogStatus::Loading
        })?;
        assert_eq!(view.catalog, CatalogStatus::Loaded);
        assert!(controller.install("kaikki-en-sh".to_owned()));
        let view = wait(&controller, &pings, settled)?;
        let pack = view.packs.iter().find(|pack| pack.id == "kaikki-en-sh");
        assert_eq!(
            pack.map(|pack| (&pack.state, &pack.error)),
            Some((&PackState::Installed, &None))
        );
        let pack = tolk_pack::Pack::open(&dir.path().join("kaikki-en-sh.pack"))?;
        let hits = tolk_lookup::Lookup::new(vec![pack]).search("dog", 5)?;
        assert!(!hits.is_empty());
        let pack = tolk_pack::Pack::open(&dir.path().join("kaikki-en-sh.pack"))?;
        let content = crate::entry::show(&pack, hits[0].entry);
        assert!(
            matches!(&content, EntryContent::Shown { entry } if entry.headword == "dog"),
            "{content:?}"
        );
        Ok(())
    }
}
