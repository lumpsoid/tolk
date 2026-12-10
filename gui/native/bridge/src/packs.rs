//! The pack manager's state. Pure: it says which fetches, installs and removals it wants and
//! takes their outcomes back. The `PacksController` runs them.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tolk_library::Installed;
use tolk_pack::{Catalog, CatalogPack, FORMAT_VERSION, PackInfo};

use crate::api::packs::{CatalogStatus, PackItem, PackState, PacksView};

/// The catalog, the installed packs, and the downloads under way.
pub struct Packs {
    catalog: CatalogState,
    installed: Vec<Installed>,
    downloads: HashMap<String, Download>,
    /// The last install or removal of a pack that failed, by pack id, until the next one starts.
    errors: HashMap<String, String>,
    /// Bumped by every fetch and install, so an outcome nobody waits for any more is dropped.
    generation: u64,
}

enum CatalogState {
    NotFetched,
    Loading {
        generation: u64,
    },
    Loaded(Catalog),
    Failed(String),
    /// Made for another format than this app reads: nothing in it can be installed.
    Unsupported,
}

struct Download {
    generation: u64,
    received: u64,
    total: u64,
    cancel: Arc<AtomicBool>,
}

/// An install the machine wants run: download `offer` into the library, stopping once `cancel`
/// is set.
pub struct InstallJob {
    pub generation: u64,
    pub offer: CatalogPack,
    pub cancel: Arc<AtomicBool>,
}

impl Packs {
    pub fn new(installed: Vec<Installed>) -> Packs {
        Packs {
            catalog: CatalogState::NotFetched,
            installed,
            downloads: HashMap::new(),
            errors: HashMap::new(),
            generation: 0,
        }
    }

    /// Fetches the catalog when it has none and is not fetching one: what opening the screen
    /// asks for. Returns the fetch's generation.
    pub fn open(&mut self) -> Option<u64> {
        match self.catalog {
            CatalogState::Loaded(_) | CatalogState::Loading { .. } => None,
            _ => self.refresh(),
        }
    }

    /// Fetches the catalog again, unless a fetch is under way. Returns the fetch's generation.
    pub fn refresh(&mut self) -> Option<u64> {
        if matches!(self.catalog, CatalogState::Loading { .. }) {
            return None;
        }
        self.generation += 1;
        self.catalog = CatalogState::Loading {
            generation: self.generation,
        };
        Some(self.generation)
    }

    /// Takes a fetched catalog. Returns whether the state changed.
    pub fn catalog_fetched(&mut self, generation: u64, result: Result<Catalog, String>) -> bool {
        if !matches!(self.catalog, CatalogState::Loading { generation: g } if g == generation) {
            return false;
        }
        self.catalog = match result {
            Ok(catalog) if catalog.format_version == FORMAT_VERSION => {
                CatalogState::Loaded(catalog)
            }
            Ok(_) => CatalogState::Unsupported,
            Err(message) => CatalogState::Failed(message),
        };
        true
    }

    /// Starts installing the catalog's pack `id`, unless it is downloading already or the
    /// catalog does not offer it.
    pub fn install(&mut self, id: &str) -> Option<InstallJob> {
        if self.downloads.contains_key(id) {
            return None;
        }
        let offer = self.offer(id)?.clone();
        self.generation += 1;
        let cancel = Arc::new(AtomicBool::new(false));
        self.errors.remove(id);
        self.downloads.insert(
            id.to_owned(),
            Download {
                generation: self.generation,
                received: 0,
                total: offer.size,
                cancel: Arc::clone(&cancel),
            },
        );
        Some(InstallJob {
            generation: self.generation,
            offer,
            cancel,
        })
    }

    /// Takes how far a download has come. Returns whether the view changed enough to show: a
    /// whole percent, so a download pings at most a hundred times.
    pub fn progress(&mut self, id: &str, generation: u64, received: u64) -> bool {
        let Some(download) = self.download_mut(id, generation) else {
            return false;
        };
        let before = percent(download.received, download.total);
        download.received = received;
        percent(received, download.total) != before
    }

    /// Takes how an install ended. Returns whether the state changed.
    pub fn install_ended(
        &mut self,
        id: &str,
        generation: u64,
        result: Result<PackInfo, String>,
    ) -> bool {
        if self.download_mut(id, generation).is_none() {
            return false;
        }
        self.downloads.remove(id);
        match result {
            Ok(info) => {
                self.installed.retain(|installed| installed.id() != id);
                self.installed.push(Installed::Readable(info));
                self.installed.sort_by(|a, b| a.id().cmp(b.id()));
            }
            Err(message) => {
                self.errors.insert(id.to_owned(), message);
            }
        }
        true
    }

    /// Stops the download of `id`. Returns whether there was one.
    pub fn cancel(&mut self, id: &str) -> bool {
        let Some(download) = self.downloads.remove(id) else {
            return false;
        };
        download.cancel.store(true, Ordering::Relaxed);
        true
    }

    /// Asks to remove the installed pack `id`, stopping a download of it first. Returns whether
    /// it is installed, which is whether the shell should remove it.
    pub fn remove(&mut self, id: &str) -> bool {
        if !self.installed.iter().any(|installed| installed.id() == id) {
            return false;
        }
        self.cancel(id);
        self.errors.remove(id);
        true
    }

    /// Takes how a removal ended. The state always changes.
    pub fn removed(&mut self, id: &str, result: Result<(), String>) {
        match result {
            Ok(()) => self.installed.retain(|installed| installed.id() != id),
            Err(message) => {
                self.errors.insert(id.to_owned(), message);
            }
        }
    }

    pub fn view(&self) -> PacksView {
        let offers = match &self.catalog {
            CatalogState::Loaded(catalog) => catalog.packs.as_slice(),
            _ => &[],
        };
        let not_offered = self
            .installed
            .iter()
            .filter(|installed| !offers.iter().any(|offer| offer.info.id == installed.id()));
        let mut packs: Vec<PackItem> = offers
            .iter()
            .map(|offer| self.item(&offer.info.id, Some(offer)))
            .collect();
        packs.extend(not_offered.map(|installed| self.item(installed.id(), None)));
        PacksView {
            catalog: match &self.catalog {
                CatalogState::NotFetched => CatalogStatus::Idle,
                CatalogState::Loading { .. } => CatalogStatus::Loading,
                CatalogState::Loaded(_) => CatalogStatus::Loaded,
                CatalogState::Failed(message) => CatalogStatus::Failed {
                    message: message.clone(),
                },
                CatalogState::Unsupported => CatalogStatus::Unsupported,
            },
            packs,
        }
    }

    /// The pack `id` as the list shows it: from the catalog's `offer` when there is one, else
    /// from what is installed.
    fn item(&self, id: &str, offer: Option<&CatalogPack>) -> PackItem {
        let installed = self.installed.iter().find(|installed| installed.id() == id);
        let state = match (self.downloads.get(id), installed) {
            (Some(download), _) => PackState::Downloading {
                percent: percent(download.received, download.total),
            },
            (None, Some(Installed::Readable(info))) => match offer {
                Some(offer) if offer.info.source_version != info.source_version => {
                    PackState::UpdateAvailable
                }
                _ => PackState::Installed,
            },
            (None, Some(Installed::Unreadable { reason, .. })) => PackState::Unreadable {
                reason: reason.clone(),
            },
            (None, None) => PackState::Available,
        };
        let info = offer.map(|offer| &offer.info).or(match installed {
            Some(Installed::Readable(info)) => Some(info),
            _ => None,
        });
        PackItem {
            id: id.to_owned(),
            title: info.map_or_else(|| id.to_owned(), |info| info.title.clone()),
            source_version: info.map(|info| info.source_version.clone()),
            download_size: offer.map(|offer| size_text(offer.size)),
            unpacked_size: offer.map(|offer| size_text(offer.unpacked_size)),
            state,
            error: self.errors.get(id).cloned(),
        }
    }

    fn offer(&self, id: &str) -> Option<&CatalogPack> {
        match &self.catalog {
            CatalogState::Loaded(catalog) => catalog.packs.iter().find(|pack| pack.info.id == id),
            _ => None,
        }
    }

    fn download_mut(&mut self, id: &str, generation: u64) -> Option<&mut Download> {
        self.downloads
            .get_mut(id)
            .filter(|download| download.generation == generation)
    }
}

/// How much of `total` has been received, in whole percent from 0 to 100.
fn percent(received: u64, total: u64) -> u32 {
    let percent = received
        .min(total)
        .saturating_mul(100)
        .checked_div(total)
        .unwrap_or(0);
    u32::try_from(percent).unwrap_or(100)
}

/// A file size as display text, in megabytes (10^6 bytes): one decimal below ten.
fn size_text(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1e6;
    if megabytes < 10.0 {
        format!("{megabytes:.1} MB")
    } else {
        format!("{megabytes:.0} MB")
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::sync::atomic::Ordering;

    use tolk_library::Installed;
    use tolk_pack::{Catalog, CatalogPack, FORMAT_VERSION, Language, PackInfo};

    use super::{InstallJob, Packs};
    use crate::api::packs::{CatalogStatus, PackState};

    /// Tests return `Result` rather than unwrap, which the crate's lints deny.
    type TestResult = Result<(), Box<dyn Error>>;

    fn info(id: &str, version: &str) -> Result<PackInfo, Box<dyn Error>> {
        Ok(PackInfo {
            id: id.to_owned(),
            title: format!("{id} title"),
            headword_language: Language::parse("ru")?,
            gloss_language: Language::parse("en")?,
            source: "hand-written".to_owned(),
            source_version: version.to_owned(),
            license: "CC BY-SA 4.0".to_owned(),
            attribution: "Wiktionary contributors".to_owned(),
        })
    }

    fn installed(id: &str, version: &str) -> Result<Installed, Box<dyn Error>> {
        Ok(Installed::Readable(info(id, version)?))
    }

    fn offer(id: &str, version: &str) -> Result<CatalogPack, Box<dyn Error>> {
        Ok(CatalogPack {
            info: info(id, version)?,
            url: format!("https://example.org/{id}.pack.zst"),
            size: 200,
            sha256: "0".repeat(64),
            unpacked_size: 1000,
        })
    }

    /// A machine whose catalog offers `offers`.
    fn loaded(installed: Vec<Installed>, offers: Vec<CatalogPack>) -> Packs {
        let mut packs = Packs::new(installed);
        let generation = packs.open().unwrap_or_default();
        packs.catalog_fetched(
            generation,
            Ok(Catalog {
                format_version: FORMAT_VERSION,
                packs: offers,
            }),
        );
        packs
    }

    fn install(packs: &mut Packs, id: &str) -> Result<InstallJob, Box<dyn Error>> {
        Ok(packs.install(id).ok_or("no install started")?)
    }

    fn state(packs: &Packs, id: &str) -> Option<PackState> {
        packs
            .view()
            .packs
            .into_iter()
            .find(|item| item.id == id)
            .map(|item| item.state)
    }

    #[test]
    fn sizes_read_in_megabytes() {
        assert_eq!(super::size_text(3_060_660), "3.1 MB");
        assert_eq!(super::size_text(50_907_329), "51 MB");
        assert_eq!(super::size_text(136_978_432), "137 MB");
    }

    #[test]
    fn opening_fetches_the_catalog_once() {
        let mut packs = Packs::new(vec![]);
        assert!(packs.open().is_some());
        assert_eq!(packs.view().catalog, CatalogStatus::Loading);
        assert!(packs.open().is_none());
        assert!(packs.refresh().is_none());
    }

    #[test]
    fn a_catalog_of_another_format_offers_nothing() -> TestResult {
        let mut packs = Packs::new(vec![]);
        let generation = packs.open().unwrap_or_default();
        let catalog = Catalog {
            format_version: FORMAT_VERSION + 1,
            packs: vec![offer("ru-en", "1")?],
        };
        assert!(packs.catalog_fetched(generation, Ok(catalog)));
        assert_eq!(packs.view().catalog, CatalogStatus::Unsupported);
        assert!(packs.view().packs.is_empty());
        assert!(packs.install("ru-en").is_none());
        Ok(())
    }

    #[test]
    fn installed_packs_are_listed_when_the_catalog_fails() -> TestResult {
        let mut packs = Packs::new(vec![installed("ru-en", "1")?]);
        let generation = packs.open().unwrap_or_default();
        packs.catalog_fetched(generation, Err("offline".to_owned()));
        let view = packs.view();
        assert_eq!(
            view.catalog,
            CatalogStatus::Failed {
                message: "offline".to_owned()
            }
        );
        assert_eq!(view.packs.len(), 1);
        assert_eq!(view.packs[0].state, PackState::Installed);
        assert_eq!(view.packs[0].title, "ru-en title");
        assert_eq!(view.packs[0].download_size, None);
        Ok(())
    }

    #[test]
    fn a_newer_build_in_the_catalog_is_an_update() -> TestResult {
        let packs = loaded(
            vec![installed("ru-en", "1")?, installed("sh-en", "2")?],
            vec![
                offer("ru-en", "2")?,
                offer("sh-en", "2")?,
                offer("en-ru", "2")?,
            ],
        );
        assert_eq!(state(&packs, "ru-en"), Some(PackState::UpdateAvailable));
        assert_eq!(state(&packs, "sh-en"), Some(PackState::Installed));
        assert_eq!(state(&packs, "en-ru"), Some(PackState::Available));
        Ok(())
    }

    #[test]
    fn a_download_pings_once_per_percent() -> TestResult {
        let mut packs = loaded(vec![], vec![offer("ru-en", "1")?]);
        let job = install(&mut packs, "ru-en")?;
        assert!(packs.install("ru-en").is_none());
        assert!(!packs.progress("ru-en", job.generation, 1));
        assert!(packs.progress("ru-en", job.generation, 2));
        assert!(!packs.progress("ru-en", job.generation, 3));
        assert_eq!(
            state(&packs, "ru-en"),
            Some(PackState::Downloading { percent: 1 })
        );
        Ok(())
    }

    #[test]
    fn a_finished_install_is_installed_and_a_failed_one_says_why() -> TestResult {
        let mut packs = loaded(vec![], vec![offer("ru-en", "1")?, offer("sh-en", "1")?]);
        let ru = install(&mut packs, "ru-en")?;
        let sh = install(&mut packs, "sh-en")?;
        assert!(packs.install_ended("ru-en", ru.generation, Ok(info("ru-en", "1")?)));
        assert!(packs.install_ended("sh-en", sh.generation, Err("mismatch".to_owned())));
        assert_eq!(state(&packs, "ru-en"), Some(PackState::Installed));
        let sh = packs
            .view()
            .packs
            .into_iter()
            .find(|item| item.id == "sh-en");
        assert_eq!(
            sh.map(|item| (item.state, item.error)),
            Some((PackState::Available, Some("mismatch".to_owned())))
        );
        install(&mut packs, "sh-en")?;
        assert_eq!(packs.view().packs[1].error, None);
        Ok(())
    }

    #[test]
    fn a_cancelled_download_is_forgotten() -> TestResult {
        let mut packs = loaded(vec![], vec![offer("ru-en", "1")?]);
        let job = install(&mut packs, "ru-en")?;
        assert!(packs.cancel("ru-en"));
        assert!(job.cancel.load(Ordering::Relaxed));
        assert_eq!(state(&packs, "ru-en"), Some(PackState::Available));
        assert!(!packs.progress("ru-en", job.generation, 100));
        assert!(!packs.install_ended("ru-en", job.generation, Err("cancelled".to_owned())));
        assert!(!packs.cancel("ru-en"));
        Ok(())
    }

    #[test]
    fn only_an_installed_pack_is_removed() -> TestResult {
        let unreadable = Installed::Unreadable {
            id: "old".to_owned(),
            reason: "format 2".to_owned(),
        };
        let mut packs = loaded(vec![unreadable], vec![offer("ru-en", "1")?]);
        assert!(!packs.remove("ru-en"));
        assert!(packs.remove("old"));
        packs.removed("old", Ok(()));
        assert_eq!(packs.view().packs.len(), 1);
        Ok(())
    }
}
