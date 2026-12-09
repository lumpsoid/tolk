use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use tolk_import::kaikki::{self, Imported};
use tolk_keys::key;
use tolk_pack::{Entry, KeyKind, Language, Pack, PackInfo, PackWriter};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/kaikki")
        .join(name)
}

/// The fixture for `code` imported into a fresh pack.
fn import(code: &str) -> (tempfile::TempDir, Pack, Imported) {
    let language = Language::parse(code).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    let info = PackInfo {
        id: format!("test-{code}-en"),
        title: "test".to_owned(),
        headword_language: language.clone(),
        gloss_language: Language::parse("en").unwrap(),
        source: "fixture".to_owned(),
        source_version: "2026-10-30".to_owned(),
        license: "CC BY-SA 4.0 and GFDL".to_owned(),
        attribution: "Wiktionary contributors".to_owned(),
    };
    let mut writer = PackWriter::create(&path, &info).unwrap();
    let input = BufReader::new(File::open(fixture(&format!("{code}.jsonl"))).unwrap());
    let imported = kaikki::import(input, &language, &mut writer).unwrap();
    writer.finish().unwrap();
    let pack = Pack::open(&path).unwrap();
    (dir, pack, imported)
}

/// The entries `text` finds, keyed as the lookup would, with how each was found.
fn find(pack: &Pack, text: &str) -> Vec<(Entry, KeyKind)> {
    pack.entries_for(&key(text, &pack.info().headword_language))
        .unwrap()
        .into_iter()
        .map(|(id, kind)| (pack.entry(id).unwrap().unwrap(), kind))
        .collect()
}

#[test]
fn russian_entries_are_found_by_their_forms() {
    let (_dir, pack, imported) = import("ru");
    assert_eq!(
        imported,
        Imported {
            entries: 3,
            skipped: 0
        }
    );

    let found = find(&pack, "зонт");
    assert_eq!(found.len(), 1);
    let (zont, kind) = &found[0];
    assert_eq!(*kind, KeyKind::Headword);
    assert_eq!(zont.part_of_speech.as_deref(), Some("noun"));
    assert_eq!(zont.summary(), Some("umbrella"));
    assert!(
        zont.forms.iter().all(|form| form.text != "zont"),
        "romanization is no form"
    );

    // A stressed inflection, typed without the stress.
    let found = find(&pack, "зонта");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1, KeyKind::Form);
    assert_eq!(found[0].0.headword, "зонт");
}

#[test]
fn a_canonical_form_with_more_than_marks_is_not_the_headword() {
    let (_dir, pack, _) = import("ru");
    let found = find(&pack, "к");
    assert_eq!(found[0].0.headword, "к");
}

#[test]
fn a_sub_sense_keeps_its_parent_gloss() {
    let (_dir, pack, _) = import("ru");
    let (o, _) = &find(&pack, "о")[0];
    assert!(
        o.senses
            .iter()
            .any(|sense| sense.gloss == "[with prepositional]: about, of, on")
    );
}

#[test]
fn serbo_croatian_entries_are_found_in_either_script() {
    let (_dir, pack, imported) = import("sh");
    assert_eq!(imported.entries, 4);

    let latin = find(&pack, "abdest");
    let cyrillic = find(&pack, "абдест");
    assert_eq!(latin, cyrillic);
    let (abdest, kind) = &latin[0];
    assert_eq!(*kind, KeyKind::Headword);
    assert_eq!(abdest.headword, "àbdest");
    // A declined form.
    assert_eq!(find(&pack, "abdestom")[0].0.headword, "àbdest");
}

#[test]
fn a_form_of_sense_points_to_its_lemma() {
    let (_dir, pack, _) = import("sh");
    let (te, _) = &find(&pack, "te")[0];
    let those = te
        .senses
        .iter()
        .find(|sense| sense.gloss.contains("of taj"))
        .unwrap();
    assert_eq!(those.see.as_deref(), Some("taj"));
    assert!(!those.labels.iter().any(|label| label == "form-of"));
}

#[test]
fn english_homographs_are_separate_entries() {
    let (_dir, pack, imported) = import("en");
    assert_eq!(imported.entries, 5);

    let tired = find(&pack, "Tired");
    let parts: Vec<Option<&str>> = tired
        .iter()
        .map(|(entry, _)| entry.part_of_speech.as_deref())
        .collect();
    assert_eq!(parts, [Some("verb"), Some("adjective")]);
    assert_eq!(tired[0].0.senses[0].see.as_deref(), Some("tire"));
}

#[test]
fn records_of_another_language_are_skipped() {
    let language = Language::parse("en").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let info = PackInfo {
        id: "test".to_owned(),
        title: "test".to_owned(),
        headword_language: language.clone(),
        gloss_language: language.clone(),
        source: "fixture".to_owned(),
        source_version: "-".to_owned(),
        license: "-".to_owned(),
        attribution: "-".to_owned(),
    };
    let mut writer = PackWriter::create(&dir.path().join("test.pack"), &info).unwrap();
    let input = BufReader::new(File::open(fixture("ru.jsonl")).unwrap());
    let imported = kaikki::import(input, &language, &mut writer).unwrap();
    assert_eq!(
        imported,
        Imported {
            entries: 0,
            skipped: 3
        }
    );
}
