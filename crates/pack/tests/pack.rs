use std::path::Path;

use rusqlite::Connection;
use tolk_pack::{
    Entry, EntryId, EntryPreview, Example, Form, Key, KeyKind, Language, Pack, PackError, PackInfo,
    PackWriter, Pronunciation, Related, Relation, Sense,
};

fn info() -> PackInfo {
    PackInfo {
        id: "test-ru-en".to_owned(),
        title: "Russian-English (test)".to_owned(),
        headword_language: Language::parse("ru").unwrap(),
        gloss_language: Language::parse("en").unwrap(),
        source: "hand-written".to_owned(),
        source_version: "2026-12-09".to_owned(),
        license: "CC BY-SA 4.0".to_owned(),
        attribution: "Wiktionary contributors".to_owned(),
    }
}

fn sobaka() -> Entry {
    Entry {
        headword: "соба́ка".to_owned(),
        part_of_speech: Some("noun".to_owned()),
        pronunciations: vec![Pronunciation {
            ipa: "[sɐˈbakə]".to_owned(),
            labels: vec![],
        }],
        senses: vec![
            Sense {
                context: None,
                gloss: "dog".to_owned(),
                labels: vec![],
                examples: vec![Example {
                    text: "Соба́ка ла́ет.".to_owned(),
                    translation: Some("The dog barks.".to_owned()),
                }],
                see: None,
            },
            Sense {
                context: None,
                gloss: "scoundrel".to_owned(),
                labels: vec!["colloquial".to_owned(), "derogatory".to_owned()],
                examples: vec![],
                see: None,
            },
        ],
        forms: vec![Form {
            text: "соба́ки".to_owned(),
            labels: vec!["genitive".to_owned(), "singular".to_owned()],
        }],
        related: vec![Related {
            relation: Relation::Synonym,
            headword: "пёс".to_owned(),
        }],
        etymology: Some("From Old East Slavic собака.".to_owned()),
    }
}

fn sobaki() -> Entry {
    Entry {
        headword: "соба́ки".to_owned(),
        part_of_speech: None,
        pronunciations: vec![],
        senses: vec![Sense {
            context: Some("inflection of соба́ка".to_owned()),
            gloss: "genitive singular".to_owned(),
            labels: vec![],
            examples: vec![],
            see: Some("собака".to_owned()),
        }],
        forms: vec![],
        related: vec![],
        etymology: None,
    }
}

fn key(text: &str, kind: KeyKind) -> Key {
    Key {
        text: text.to_owned(),
        kind,
    }
}

fn write(path: &Path) {
    let mut writer = PackWriter::create(path, &info()).unwrap();
    writer
        .add(
            &sobaka(),
            &[
                key("собака", KeyKind::Headword),
                key("собаки", KeyKind::Form),
            ],
        )
        .unwrap();
    // The same key twice for one entry is kept once.
    writer
        .add(
            &sobaki(),
            &[
                key("собаки", KeyKind::Headword),
                key("собаки", KeyKind::Headword),
            ],
        )
        .unwrap();
    writer.finish().unwrap();
}

#[test]
fn entries_and_info_read_back_as_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    let pack = Pack::open(&path).unwrap();
    assert_eq!(pack.info(), &info());
    assert_eq!(Pack::read_info(&path).unwrap(), info());
    let found = pack.entries_for("собака").unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(pack.entry(found[0].0).unwrap(), Some(sobaka()));
}

#[test]
fn an_entry_is_found_again_by_its_number() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    let pack = Pack::open(&path).unwrap();
    let number = i64::from(pack.entries_for("собака").unwrap()[0].0);
    assert_eq!(pack.entry(EntryId::from(number)).unwrap(), Some(sobaka()));
    assert_eq!(pack.entry(EntryId::from(-1)).unwrap(), None);
}

#[test]
fn a_key_leads_to_every_entry_headwords_first() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    let pack = Pack::open(&path).unwrap();
    let found = pack.entries_for("собаки").unwrap();
    let kinds: Vec<KeyKind> = found.iter().map(|(_, kind)| *kind).collect();
    assert_eq!(kinds, [KeyKind::Headword, KeyKind::Form]);
    assert_eq!(pack.entry(found[0].0).unwrap(), Some(sobaki()));
    assert_eq!(pack.entry(found[1].0).unwrap(), Some(sobaka()));
    assert!(pack.entries_for("кошка").unwrap().is_empty());
}

#[test]
fn a_prefix_leads_to_the_entries_of_every_key_it_starts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    let pack = Pack::open(&path).unwrap();
    let kinds = |prefix: &str, limit: usize| -> Vec<KeyKind> {
        let found = pack.entries_with_prefix(prefix, limit).unwrap();
        found.iter().map(|(_, kind)| *kind).collect()
    };
    // собака, then собаки's headword and form keys, in key order.
    assert_eq!(
        kinds("соба", 10),
        [KeyKind::Headword, KeyKind::Form, KeyKind::Headword]
    );
    assert_eq!(kinds("собаки", 10), [KeyKind::Form, KeyKind::Headword]);
    assert_eq!(kinds("соба", 1), [KeyKind::Headword]);
    assert!(kinds("собакa", 10).is_empty());
}

#[test]
fn a_preview_is_what_a_result_list_shows() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    let pack = Pack::open(&path).unwrap();
    let (id, _) = pack.entries_for("собака").unwrap()[0];
    assert_eq!(
        pack.preview(id).unwrap(),
        Some(EntryPreview {
            headword: "соба́ка".to_owned(),
            part_of_speech: Some("noun".to_owned()),
            summary: Some("dog".to_owned()),
        })
    );
}

#[test]
fn the_keys_an_automaton_matches_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    let pack = Pack::open(&path).unwrap();
    let subsequence = |text| fst::automaton::Subsequence::new(text);
    assert_eq!(
        pack.keys_matching(subsequence("сбк"), 10),
        ["собака", "собаки"]
    );
    assert_eq!(pack.keys_matching(subsequence("сбк"), 1), ["собака"]);
    assert_eq!(pack.keys_matching(subsequence("ки"), 10), ["собаки"]);
    assert!(pack.keys_matching(subsequence("кошка"), 10).is_empty());
}

#[test]
fn bodies_compressed_with_a_trained_dictionary_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    let entry = |n: usize| Entry {
        headword: format!("собака{n}"),
        senses: vec![Sense {
            gloss: format!("dog number {n}"),
            ..sobaka().senses[0].clone()
        }],
        ..sobaka()
    };
    let mut writer = PackWriter::create(&path, &info()).unwrap();
    for n in 0..2000 {
        let text = format!("собака{n}");
        writer
            .add(&entry(n), &[key(&text, KeyKind::Headword)])
            .unwrap();
    }
    writer.finish().unwrap();

    let dictionary: i64 = Connection::open(&path)
        .unwrap()
        .query_row("SELECT length(body_dictionary) FROM derived", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(dictionary > 0);
    let pack = Pack::open(&path).unwrap();
    for n in [0, 777, 1999] {
        let (id, _) = pack.entries_for(&format!("собака{n}")).unwrap()[0];
        assert_eq!(pack.entry(id).unwrap(), Some(entry(n)));
    }
}

#[test]
fn an_unfinished_pack_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    let mut writer = PackWriter::create(&path, &info()).unwrap();
    writer
        .add(&sobaka(), &[key("собака", KeyKind::Headword)])
        .unwrap();
    drop(writer);

    assert!(matches!(Pack::open(&path), Err(PackError::Unfinished)));
    assert!(matches!(Pack::read_info(&path), Err(PackError::Unfinished)));
}

#[test]
fn a_pack_of_another_format_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 99)
        .unwrap();

    assert!(matches!(
        Pack::open(&path),
        Err(PackError::UnsupportedFormat { found: 99 })
    ));
    assert!(matches!(
        Pack::read_info(&path),
        Err(PackError::UnsupportedFormat { found: 99 })
    ));
}

#[test]
fn an_existing_file_is_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    write(&path);

    assert!(matches!(
        PackWriter::create(&path, &info()),
        Err(PackError::Exists(_))
    ));
}

#[test]
fn the_summary_is_the_first_sense_with_its_context() {
    assert_eq!(sobaka().summary().as_deref(), Some("dog"));
    assert_eq!(
        sobaki().summary().as_deref(),
        Some("inflection of соба́ка: genitive singular")
    );
}
