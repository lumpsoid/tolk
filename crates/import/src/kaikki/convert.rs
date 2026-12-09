//! A kaikki record mapped into Tolk's model, with the keys that find it.

use std::collections::HashSet;

use tolk_keys::key;
use tolk_pack::{
    Entry, Example, Form, Key, KeyKind, Language, Pronunciation, Related, Relation, Sense,
};

use super::record::{Record, RecordExample, RecordForm, RecordLink, RecordSense};

/// Tags kaikki uses for its own bookkeeping, not for the reader.
const SENSE_TAGS_HIDDEN: &[&str] = &["form-of", "alt-of", "no-gloss"];
/// Forms that are not words: table layout, template names, transliterations; and the
/// canonical form, which becomes the headword.
const FORM_TAGS_SKIPPED: &[&str] = &[
    "table-tags",
    "inflection-template",
    "class",
    "romanization",
    "canonical",
];

/// The entry and its keys, or `None` when the record is of another language or has no sense
/// with a gloss.
pub(super) fn convert(record: Record, language: &Language) -> Option<(Entry, Vec<Key>)> {
    if record.lang_code != language.code() {
        return None;
    }
    let senses: Vec<Sense> = record.senses.iter().filter_map(sense).collect();
    if senses.is_empty() {
        return None;
    }
    let headword = headword(&record, language);
    let forms = forms(&record.forms);
    let keys = keys(&record.word, &headword, &forms, language);
    let entry = Entry {
        headword,
        part_of_speech: record.pos.as_deref().map(part_of_speech),
        pronunciations: record
            .sounds
            .iter()
            .filter_map(|sound| {
                let ipa = sound.ipa.clone()?;
                Some(Pronunciation {
                    ipa,
                    labels: sound.tags.clone(),
                })
            })
            .collect(),
        senses,
        forms,
        related: related(&record),
        etymology: record.etymology_text.clone(),
    };
    Some((entry, keys))
}

/// The canonical form when it is the word written with its marks (`соба́ка` for `собака`);
/// otherwise the word: a canonical form can carry more (`к (k)`).
fn headword(record: &Record, language: &Language) -> String {
    let word_key = key(&record.word, language);
    record
        .forms
        .iter()
        .find(|form| {
            form.tags.iter().any(|tag| tag == "canonical") && key(&form.form, language) == word_key
        })
        .map_or_else(|| record.word.clone(), |form| form.form.clone())
}

fn sense(sense: &RecordSense) -> Option<Sense> {
    if sense.glosses.is_empty() {
        return None;
    }
    Some(Sense {
        gloss: gloss(&sense.glosses),
        labels: sense
            .tags
            .iter()
            .filter(|tag| !SENSE_TAGS_HIDDEN.contains(&tag.as_str()))
            .cloned()
            .collect(),
        examples: sense.examples.iter().filter_map(example).collect(),
        see: sense
            .form_of
            .iter()
            .chain(&sense.alt_of)
            .find_map(|link| link.word.clone()),
    })
}

/// A sub-sense's glosses, broadest first, as one line. A parent often ends in its own colon
/// (`inflection of соба́ка (sobáka):`), which the join must not double.
fn gloss(glosses: &[String]) -> String {
    glosses
        .iter()
        .map(|gloss| gloss.trim_end_matches(':').trim_end())
        .collect::<Vec<_>>()
        .join(": ")
}

fn example(example: &RecordExample) -> Option<Example> {
    Some(Example {
        text: example.text.clone()?,
        translation: example
            .translation
            .clone()
            .or_else(|| example.english.clone()),
    })
}

/// The forms a reader can use, each once.
fn forms(forms: &[RecordForm]) -> Vec<Form> {
    let mut seen = HashSet::new();
    forms
        .iter()
        .filter(|form| {
            !form.form.is_empty()
                && form.form != "-"
                && !form
                    .tags
                    .iter()
                    .any(|tag| FORM_TAGS_SKIPPED.contains(&tag.as_str()))
        })
        .map(|form| Form {
            text: form.form.clone(),
            labels: form.tags.clone(),
        })
        .filter(|form| seen.insert((form.text.clone(), form.labels.clone())))
        .collect()
}

/// Headword keys from the word and its canonical spelling; form keys from the forms, except
/// those that are a headword key already.
fn keys(word: &str, headword: &str, forms: &[Form], language: &Language) -> Vec<Key> {
    let headword_keys: HashSet<String> = [word, headword]
        .iter()
        .map(|text| key(text, language))
        .collect();
    let form_keys: HashSet<String> = forms
        .iter()
        .map(|form| key(&form.text, language))
        .filter(|text| !headword_keys.contains(text))
        .collect();
    let mut keys: Vec<Key> = headword_keys
        .into_iter()
        .map(|text| Key {
            text,
            kind: KeyKind::Headword,
        })
        .chain(form_keys.into_iter().map(|text| Key {
            text,
            kind: KeyKind::Form,
        }))
        .filter(|key| !key.text.is_empty())
        .collect();
    keys.sort_by(|a, b| (a.kind, &a.text).cmp(&(b.kind, &b.text)));
    keys
}

/// Synonyms and antonyms of the entry and of its senses, derived and related terms; each once.
fn related(record: &Record) -> Vec<Related> {
    let sense_links = |pick: fn(&RecordSense) -> &Vec<RecordLink>| {
        record
            .senses
            .iter()
            .flat_map(move |sense| pick(sense).iter())
    };
    let groups: [(Relation, Vec<&RecordLink>); 4] = [
        (
            Relation::Synonym,
            record
                .synonyms
                .iter()
                .chain(sense_links(|sense| &sense.synonyms))
                .collect(),
        ),
        (
            Relation::Antonym,
            record
                .antonyms
                .iter()
                .chain(sense_links(|sense| &sense.antonyms))
                .collect(),
        ),
        (Relation::Derived, record.derived.iter().collect()),
        (Relation::Other, record.related.iter().collect()),
    ];
    let mut seen = HashSet::new();
    groups
        .into_iter()
        .flat_map(|(relation, links)| {
            links.into_iter().filter_map(move |link| {
                Some(Related {
                    relation,
                    headword: link.word.clone()?,
                })
            })
        })
        .filter(|related| seen.insert((related.relation, related.headword.clone())))
        .collect()
}

/// kaikki's part-of-speech code as a reader would say it.
fn part_of_speech(pos: &str) -> String {
    match pos {
        "adj" => "adjective",
        "adv" => "adverb",
        "pron" => "pronoun",
        "prep" => "preposition",
        "postp" => "postposition",
        "conj" => "conjunction",
        "intj" => "interjection",
        "num" => "numeral",
        "det" => "determiner",
        "name" => "proper noun",
        "abbrev" => "abbreviation",
        "prep_phrase" => "prepositional phrase",
        other => other,
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::gloss;

    #[test]
    fn a_sub_sense_joins_its_glosses_with_one_colon() {
        let glosses = |all: &[&str]| all.iter().map(|g| (*g).to_owned()).collect::<Vec<_>>();
        assert_eq!(gloss(&glosses(&["dog"])), "dog");
        assert_eq!(
            gloss(&glosses(&["[with prepositional]", "about, of, on"])),
            "[with prepositional]: about, of, on"
        );
        assert_eq!(
            gloss(&glosses(&[
                "inflection of соба́ка (sobáka):",
                "nominative plural"
            ])),
            "inflection of соба́ка (sobáka): nominative plural"
        );
    }
}
