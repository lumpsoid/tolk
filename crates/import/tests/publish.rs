use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use tolk_import::publish::{CATALOG_FILE, PublishError, publish};
use tolk_pack::{
    Catalog, Entry, FORMAT_VERSION, Key, KeyKind, Language, PackError, PackInfo, PackWriter, Sense,
};

const BASE_URL: &str = "https://example.org/releases/download/packs-2026-12-10/";

fn info(id: &str) -> PackInfo {
    PackInfo {
        id: id.to_owned(),
        title: "test".to_owned(),
        headword_language: Language::parse("ru").unwrap(),
        gloss_language: Language::parse("en").unwrap(),
        source: "hand-written".to_owned(),
        source_version: "2026-10-30".to_owned(),
        license: "CC BY-SA 4.0 and GFDL".to_owned(),
        attribution: "Wiktionary contributors".to_owned(),
    }
}

/// A pack at `dir/<file>` with one entry, finished unless `finish` is false.
fn pack(dir: &Path, file: &str, id: &str, finish: bool) -> PathBuf {
    let path = dir.join(file);
    let mut writer = PackWriter::create(&path, &info(id)).unwrap();
    let entry = Entry {
        headword: "соба́ка".to_owned(),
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
    if finish {
        writer.finish().unwrap();
    }
    path
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn writes_each_pack_compressed_and_the_catalog_that_lists_them() {
    let dir = tempfile::tempdir().unwrap();
    let packs = [
        pack(dir.path(), "ru.pack", "test-ru-en", true),
        pack(dir.path(), "sh.pack", "test-sh-en", true),
    ];
    let output = dir.path().join("dist");

    let catalog = publish(&packs, BASE_URL, &output).unwrap();

    assert_eq!(catalog.format_version, FORMAT_VERSION);
    assert_eq!(
        catalog
            .packs
            .iter()
            .map(|p| p.url.as_str())
            .collect::<Vec<_>>(),
        [
            "https://example.org/releases/download/packs-2026-12-10/test-ru-en.pack.zst",
            "https://example.org/releases/download/packs-2026-12-10/test-sh-en.pack.zst",
        ]
    );
    for (published, path) in catalog.packs.iter().zip(&packs) {
        assert_eq!(published.info, info(&published.info.id));
        let download = fs::read(output.join(format!("{}.pack.zst", published.info.id))).unwrap();
        let original = fs::read(path).unwrap();
        assert_eq!(published.size, download.len() as u64);
        assert_eq!(published.sha256, sha256(&download));
        assert_eq!(published.unpacked_size, original.len() as u64);
        assert_eq!(zstd::decode_all(download.as_slice()).unwrap(), original);
    }
    let written: Catalog =
        serde_json::from_slice(&fs::read(output.join(CATALOG_FILE)).unwrap()).unwrap();
    assert_eq!(written, catalog);
}

#[test]
fn refuses_two_packs_with_one_id() {
    let dir = tempfile::tempdir().unwrap();
    let packs = [
        pack(dir.path(), "a.pack", "test-ru-en", true),
        pack(dir.path(), "b.pack", "test-ru-en", true),
    ];

    let error = publish(&packs, BASE_URL, &dir.path().join("dist")).unwrap_err();

    assert!(matches!(error, PublishError::DuplicateId(id) if id == "test-ru-en"));
}

#[test]
fn refuses_an_unfinished_pack() {
    let dir = tempfile::tempdir().unwrap();
    let packs = [pack(dir.path(), "ru.pack", "test-ru-en", false)];

    let error = publish(&packs, BASE_URL, &dir.path().join("dist")).unwrap_err();

    assert!(matches!(
        error,
        PublishError::Pack {
            source: PackError::Unfinished,
            ..
        }
    ));
}

#[test]
fn overwrites_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let packs = [pack(dir.path(), "ru.pack", "test-ru-en", true)];
    let output = dir.path().join("dist");
    fs::create_dir(&output).unwrap();
    fs::write(output.join("test-ru-en.pack.zst"), b"older").unwrap();

    let error = publish(&packs, BASE_URL, &output).unwrap_err();

    assert!(matches!(error, PublishError::Io { .. }));
    assert_eq!(
        fs::read(output.join("test-ru-en.pack.zst")).unwrap(),
        b"older"
    );
}
