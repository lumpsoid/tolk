use std::path::Path;

use tolk_keys::key;
use tolk_lookup::{Lookup, MatchKind};
use tolk_pack::{Entry, Form, Key, KeyKind, Language, Pack, PackInfo, PackWriter, Sense};

/// A made-up entry: a headword, glossed as `gloss`, with `forms`.
struct Made {
    headword: &'static str,
    gloss: &'static str,
    forms: &'static [&'static str],
}

const fn made(headword: &'static str, gloss: &'static str, forms: &'static [&'static str]) -> Made {
    Made {
        headword,
        gloss,
        forms,
    }
}

/// A pack `id` with `entries`, keyed as the importer keys them.
fn pack(dir: &Path, id: &str, language: &str, entries: &[Made]) -> Pack {
    let language = Language::parse(language).unwrap();
    let path = dir.join(format!("{id}.pack"));
    let info = PackInfo {
        id: id.to_owned(),
        title: id.to_owned(),
        headword_language: language.clone(),
        gloss_language: Language::parse("en").unwrap(),
        source: "hand-written".to_owned(),
        source_version: "2026-12-10".to_owned(),
        license: "CC BY-SA 4.0".to_owned(),
        attribution: "Wiktionary contributors".to_owned(),
    };
    let mut writer = PackWriter::create(&path, &info).unwrap();
    for made in entries {
        let entry = Entry {
            headword: made.headword.to_owned(),
            part_of_speech: Some("noun".to_owned()),
            pronunciations: vec![],
            senses: vec![Sense {
                context: None,
                gloss: made.gloss.to_owned(),
                labels: vec![],
                examples: vec![],
                see: None,
            }],
            forms: made
                .forms
                .iter()
                .map(|form| Form {
                    text: (*form).to_owned(),
                    labels: vec![],
                })
                .collect(),
            related: vec![],
            etymology: None,
        };
        let mut keys = vec![Key {
            text: key(made.headword, &language),
            kind: KeyKind::Headword,
        }];
        keys.extend(made.forms.iter().map(|form| Key {
            text: key(form, &language),
            kind: KeyKind::Form,
        }));
        writer.add(&entry, &keys).unwrap();
    }
    writer.finish().unwrap();
    Pack::open(&path).unwrap()
}

/// Every match kind for `собака`, written in the reverse of the order they rank in.
const RUSSIAN: &[Made] = &[
    made("собачка", "doggy", &[]),
    made("собака-поводырь", "guide dog", &[]),
    made("пёс", "dog (a form here only for the test)", &["собака"]),
    made("Собака", "a film", &[]),
    made("соба́ка", "dog", &["соба́ки", "соба́кой"]),
    made("кот", "cat", &["кота́"]),
];

fn russian(dir: &Path) -> Lookup {
    Lookup::new(vec![pack(dir, "ru-en", "ru", RUSSIAN)])
}

/// What `query` finds, as (headword, kind).
fn found(lookup: &Lookup, query: &str, limit: usize) -> Vec<(String, MatchKind)> {
    lookup
        .search(query, limit)
        .unwrap()
        .into_iter()
        .map(|hit| (hit.preview.headword, hit.kind))
        .collect()
}

fn hits(expected: &[(&str, MatchKind)]) -> Vec<(String, MatchKind)> {
    expected
        .iter()
        .map(|(headword, kind)| ((*headword).to_owned(), *kind))
        .collect()
}

#[test]
fn every_kind_ranks_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = russian(dir.path());

    assert_eq!(
        found(&lookup, "собака", 50),
        hits(&[
            ("соба́ка", MatchKind::Exact),
            ("Собака", MatchKind::Folded),
            ("пёс", MatchKind::Form),
            ("собака-поводырь", MatchKind::Prefix),
            ("собачка", MatchKind::Fuzzy),
        ])
    );
}

#[test]
fn case_and_diacritics_fold() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = russian(dir.path());

    // ё is folded to е, so `пес` finds `пёс`, but not as written.
    assert_eq!(
        found(&lookup, "пес", 50),
        hits(&[("пёс", MatchKind::Folded)])
    );
    assert_eq!(
        found(&lookup, "  КОТ ", 50),
        hits(&[("кот", MatchKind::Folded)])
    );
    assert_eq!(
        found(&lookup, " кот", 50),
        hits(&[("кот", MatchKind::Exact)])
    );
}

#[test]
fn a_form_leads_to_its_headword() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = russian(dir.path());

    assert_eq!(
        found(&lookup, "собакой", 50),
        hits(&[("соба́ка", MatchKind::Form)])
    );
}

#[test]
fn a_prefix_finds_every_key_it_starts_once_per_entry() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = russian(dir.path());

    // In key order: `собака` leads to three entries, then соба́ка's forms add nothing new.
    assert_eq!(
        found(&lookup, "соба", 50),
        hits(&[
            ("пёс", MatchKind::Prefix),
            ("Собака", MatchKind::Prefix),
            ("соба́ка", MatchKind::Prefix),
            ("собака-поводырь", MatchKind::Prefix),
            ("собачка", MatchKind::Prefix),
        ])
    );
}

#[test]
fn a_typo_is_forgiven_in_a_long_enough_query() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = russian(dir.path());

    assert_eq!(
        found(&lookup, "сабака", 2),
        hits(&[("Собака", MatchKind::Fuzzy), ("соба́ка", MatchKind::Fuzzy),])
    );
    // Two neighbouring letters swapped is one typo, which is all six letters allow.
    assert_eq!(
        found(&lookup, "сбоака", 50),
        hits(&[
            ("Собака", MatchKind::Fuzzy),
            ("соба́ка", MatchKind::Fuzzy),
            ("пёс", MatchKind::Fuzzy),
        ])
    );
    // Never in the first letter.
    assert!(found(&lookup, "аобака", 50).is_empty());
    // Too short for one: `кит` is not `кот`.
    assert!(found(&lookup, "кит", 50).is_empty());
}

#[test]
fn packs_are_searched_together_best_first() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = Lookup::new(vec![
        pack(
            dir.path(),
            "en-en",
            "en",
            &[made("bill", "an invoice", &[])],
        ),
        pack(
            dir.path(),
            "sh-en",
            "sh",
            &[made("bilo", "was", &[]), made("Bil", "a name", &[])],
        ),
    ]);

    let with_pack: Vec<(String, String, MatchKind)> = lookup
        .search("bil", 50)
        .unwrap()
        .into_iter()
        .map(|hit| (hit.pack, hit.preview.headword, hit.kind))
        .collect();
    assert_eq!(
        with_pack,
        [
            ("sh-en".to_owned(), "Bil".to_owned(), MatchKind::Folded),
            ("en-en".to_owned(), "bill".to_owned(), MatchKind::Prefix),
            ("sh-en".to_owned(), "bilo".to_owned(), MatchKind::Prefix),
        ]
    );
    // Serbo-Croatian is keyed in Latin whatever the script; `bil` is a typo away.
    assert_eq!(
        found(&lookup, "било", 50),
        hits(&[("bilo", MatchKind::Folded), ("Bil", MatchKind::Fuzzy)])
    );
}

#[test]
fn the_limit_keeps_the_best() {
    let dir = tempfile::tempdir().unwrap();
    let lookup = russian(dir.path());

    assert_eq!(
        found(&lookup, "собака", 2),
        hits(&[("соба́ка", MatchKind::Exact), ("Собака", MatchKind::Folded)])
    );
    // The exact headword is kept over a folded one found first.
    assert_eq!(
        found(&lookup, "собака", 1),
        hits(&[("соба́ка", MatchKind::Exact)])
    );
    assert!(found(&lookup, "  ", 50).is_empty());
}
