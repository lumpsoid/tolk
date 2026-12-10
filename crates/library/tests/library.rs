use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use sha2::{Digest, Sha256};
use tempfile::TempDir;
use tolk_library::{InstallError, Installed, Library};
use tolk_pack::{CatalogPack, Entry, Key, KeyKind, Language, PackInfo, PackWriter, Sense};

fn info(id: &str, version: &str) -> PackInfo {
    PackInfo {
        id: id.to_owned(),
        title: "Russian-English".to_owned(),
        headword_language: Language::parse("ru").unwrap(),
        gloss_language: Language::parse("en").unwrap(),
        source: "hand-written".to_owned(),
        source_version: version.to_owned(),
        license: "CC BY-SA 4.0".to_owned(),
        attribution: "Wiktionary contributors".to_owned(),
    }
}

/// A finished one-entry pack as its download: compressed, and the catalog entry describing it.
fn download(info: PackInfo) -> (CatalogPack, Vec<u8>) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("pack");
    let mut writer = PackWriter::create(&path, &info).unwrap();
    let entry = Entry {
        headword: "собака".to_owned(),
        part_of_speech: Some("noun".to_owned()),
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
    writer.add(&entry, &[key]).unwrap();
    writer.finish().unwrap();
    let unpacked = fs::read(&path).unwrap();
    let bytes = zstd::encode_all(unpacked.as_slice(), 3).unwrap();
    let offer = CatalogPack {
        url: format!("https://example.org/{}.pack.zst", info.id),
        size: bytes.len() as u64,
        sha256: Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
        unpacked_size: unpacked.len() as u64,
        info,
    };
    (offer, bytes)
}

fn install(library: &Library, offer: &CatalogPack, bytes: &[u8]) -> Result<PackInfo, InstallError> {
    library.install(offer, bytes, &AtomicBool::new(false), |_| {})
}

/// The names of the files in `dir`, sorted.
fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn an_installed_pack_is_listed_under_its_id() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    let mut progress = Vec::new();
    let installed = library
        .install(&offer, bytes.as_slice(), &AtomicBool::new(false), |read| {
            progress.push(read)
        })
        .unwrap();
    assert_eq!(installed, offer.info);
    assert_eq!(progress.last(), Some(&offer.size));
    assert_eq!(
        library.installed().unwrap(),
        vec![Installed::Readable(offer.info.clone())]
    );
    assert_eq!(files(dir.path()), ["kaikki-ru-en.pack"]);
}

#[test]
fn installing_again_replaces_the_pack() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (old, old_bytes) = download(info("kaikki-ru-en", "2026-11-01"));
    let (new, new_bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    install(&library, &old, &old_bytes).unwrap();
    install(&library, &new, &new_bytes).unwrap();
    assert_eq!(
        library.installed().unwrap(),
        vec![Installed::Readable(new.info.clone())]
    );
}

#[test]
fn a_download_that_does_not_match_the_catalog_is_not_installed() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));

    let mut altered = bytes.clone();
    let last = altered.len() - 1;
    altered[last] ^= 1;
    let cut = &bytes[..bytes.len() / 2];
    let mut longer = bytes.clone();
    longer.push(0);
    let mut wrong_hash = offer.clone();
    wrong_hash.sha256 = "0".repeat(64);

    for (offer, bytes) in [
        (&offer, altered.as_slice()),
        (&offer, cut),
        (&offer, longer.as_slice()),
        (&wrong_hash, bytes.as_slice()),
    ] {
        assert!(matches!(
            install(&library, offer, bytes),
            Err(InstallError::Mismatch)
        ));
    }
    assert!(library.installed().unwrap().is_empty());
    assert!(files(dir.path()).is_empty());
}

#[test]
fn a_failed_install_keeps_the_pack_it_would_have_replaced() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (old, old_bytes) = download(info("kaikki-ru-en", "2026-11-01"));
    let (new, new_bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    install(&library, &old, &old_bytes).unwrap();
    assert!(install(&library, &new, &new_bytes[..10]).is_err());
    assert_eq!(
        library.installed().unwrap(),
        vec![Installed::Readable(old.info.clone())]
    );
}

#[test]
fn a_cancelled_install_stops_and_leaves_nothing() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    let result = library.install(&offer, bytes.as_slice(), &AtomicBool::new(true), |_| {});
    assert!(matches!(result, Err(InstallError::Cancelled)));
    assert!(files(dir.path()).is_empty());
}

#[test]
fn a_download_of_another_pack_is_not_installed() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (mut offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    offer.info.id = "kaikki-sh-en".to_owned();
    assert!(matches!(
        install(&library, &offer, &bytes),
        Err(InstallError::WrongPack { .. })
    ));
    assert!(files(dir.path()).is_empty());
}

#[test]
fn an_id_that_is_no_safe_file_name_is_refused() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (mut offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    offer.info.id = "../escape".to_owned();
    assert!(matches!(
        install(&library, &offer, &bytes),
        Err(InstallError::InvalidId(_))
    ));
    assert!(library.remove("../escape").is_err());
}

#[test]
fn remove_deletes_the_pack() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    install(&library, &offer, &bytes).unwrap();
    library.remove("kaikki-ru-en").unwrap();
    assert!(library.installed().unwrap().is_empty());
    library.remove("kaikki-ru-en").unwrap();
}

#[test]
fn a_pack_the_app_cannot_open_is_listed_as_unreadable() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("kaikki-ru-en.pack"), b"not a pack").unwrap();
    fs::write(dir.path().join("notes.txt"), b"not a pack either").unwrap();
    let library = Library::open(dir.path()).unwrap();
    let installed = library.installed().unwrap();
    assert_eq!(installed.len(), 1);
    assert!(matches!(
        &installed[0],
        Installed::Unreadable { id, .. } if id == "kaikki-ru-en"
    ));
}

#[test]
fn opening_deletes_installs_cut_short() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join(".abc123.part"), b"half a pack").unwrap();
    Library::open(dir.path()).unwrap();
    assert!(files(dir.path()).is_empty());
}

#[test]
fn the_packs_the_app_can_open_are_opened_in_id_order() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    for id in ["kaikki-sh-en", "kaikki-ru-en"] {
        let (offer, bytes) = download(info(id, "2026-12-01"));
        install(&library, &offer, &bytes).unwrap();
    }
    fs::write(dir.path().join("kaikki-en-ru.pack"), b"not a pack").unwrap();
    let ids: Vec<String> = library
        .open_packs()
        .unwrap()
        .iter()
        .map(|pack| pack.info().id.clone())
        .collect();
    assert_eq!(ids, ["kaikki-ru-en", "kaikki-sh-en"]);
}

#[test]
fn a_pack_is_opened_by_its_id() {
    let dir = TempDir::new().unwrap();
    let library = Library::open(dir.path()).unwrap();
    let (offer, bytes) = download(info("kaikki-ru-en", "2026-12-01"));
    install(&library, &offer, &bytes).unwrap();
    let pack = library.open_pack("kaikki-ru-en").unwrap().unwrap();
    assert_eq!(pack.info(), &offer.info);
    assert!(library.open_pack("kaikki-sh-en").unwrap().is_none());
    assert!(library.open_pack("../kaikki-ru-en").unwrap().is_none());
    fs::write(dir.path().join("kaikki-en-ru.pack"), b"not a pack").unwrap();
    assert!(library.open_pack("kaikki-en-ru").is_err());
}
