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

fn info(headword: &Language, gloss: &Language) -> PackInfo {
    PackInfo {
        id: format!("test-{headword}-{gloss}"),
        title: "test".to_owned(),
        headword_language: headword.clone(),
        gloss_language: gloss.clone(),
        source: "fixture".to_owned(),
        source_version: "2026-10-30".to_owned(),
        license: "CC BY-SA 4.0 and GFDL".to_owned(),
        attribution: "Wiktionary contributors".to_owned(),
    }
}

/// A fresh pack written by `import` from the fixture `file`.
fn pack(
    file: &str,
    info: &PackInfo,
    import: impl FnOnce(BufReader<File>, &mut PackWriter) -> Imported,
) -> (tempfile::TempDir, Pack, Imported) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.pack");
    let mut writer = PackWriter::create(&path, info).unwrap();
    let imported = import(
        BufReader::new(File::open(fixture(file)).unwrap()),
        &mut writer,
    );
    writer.finish().unwrap();
    let pack = Pack::open(&path).unwrap();
    (dir, pack, imported)
}

/// The fixture for `code` imported into a fresh pack glossed in English.
fn import(code: &str) -> (tempfile::TempDir, Pack, Imported) {
    let language = Language::parse(code).unwrap();
    let info = info(&language, &Language::parse("en").unwrap());
    pack(&format!("{code}.jsonl"), &info, |input, writer| {
        kaikki::import(input, &language, writer).unwrap()
    })
}

/// The English translations fixture imported into a fresh pack from English into `target`.
fn import_translations(target: &str) -> (tempfile::TempDir, Pack, Imported) {
    let target = Language::parse(target).unwrap();
    let info = info(&Language::parse("en").unwrap(), &target);
    pack("en-translations.jsonl", &info, |input, writer| {
        kaikki::import_translations(input, &target, writer).unwrap()
    })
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
    assert_eq!(zont.summary().as_deref(), Some("umbrella"));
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
fn a_sub_sense_carries_its_parent_as_context() {
    let (_dir, pack, _) = import("ru");
    let (o, _) = &find(&pack, "о")[0];
    let about = o
        .senses
        .iter()
        .find(|sense| sense.gloss == "about, of, on")
        .unwrap();
    assert_eq!(about.context.as_deref(), Some("[with prepositional]"));
    // The parent is no sense of its own.
    assert!(
        !o.senses
            .iter()
            .any(|sense| sense.gloss == "[with prepositional]")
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
    let english = Language::parse("en").unwrap();
    let (_dir, _pack, imported) = pack("ru.jsonl", &info(&english, &english), |input, writer| {
        kaikki::import(input, &english, writer).unwrap()
    });
    assert_eq!(
        imported,
        Imported {
            entries: 0,
            skipped: 3
        }
    );
}

#[test]
fn a_translation_pack_glosses_english_in_the_target_language() {
    let (_dir, pack, imported) = import_translations("ru");
    assert_eq!(
        imported,
        Imported {
            entries: 2,
            skipped: 0
        }
    );

    let (search, _) = &find(&pack, "search")[0];
    assert_eq!(search.headword, "search");
    assert_eq!(search.senses.len(), 1);
    assert_eq!(
        search.senses[0].context.as_deref(),
        Some("an attempt to find something")
    );
    assert_eq!(
        search.senses[0].gloss,
        "по́иск, о́быск, ро́зыск (of a wanted criminal or a missing person)"
    );
    // An English form finds it too.
    assert_eq!(find(&pack, "searches")[0].0.headword, "search");

    let (famine, _) = &find(&pack, "famine")[0];
    let meanings: Vec<String> = famine.senses.iter().map(|sense| sense.line()).collect();
    assert_eq!(
        meanings,
        [
            "extreme shortage of food in a region: го́лод",
            "a period of extreme shortage of food in a region: го́лод",
        ]
    );
}

#[test]
fn a_translation_pack_keeps_both_serbo_croatian_scripts() {
    let (_dir, pack, _) = import_translations("sh");
    let (search, _) = &find(&pack, "search")[0];
    assert_eq!(search.senses[0].gloss, "по̏трага, pȍtraga");
}
