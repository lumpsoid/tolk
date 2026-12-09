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
    let senses = senses(&record.senses);
    if senses.is_empty() {
        return None;
    }
    let headword = headword(&record, language);
    let forms = forms(&record.forms);
    let keys = keys(&record.word, &headword, &forms, language);
    let entry = Entry {
        headword,
        part_of_speech: record.pos.as_deref().map(part_of_speech),
        pronunciations: pronunciations(&record),
        senses,
        forms,
        related: related(&record),
        etymology: record.etymology_text.clone(),
    };
    Some((entry, keys))
}

/// The canonical form when it is the word written with its marks (`соба́ка` for `собака`);
/// otherwise the word: a canonical form can carry more (`к (k)`).
pub(super) fn headword(record: &Record, language: &Language) -> String {
    let word_key = key(&record.word, language);
    record
        .forms
        .iter()
        .find(|form| {
            form.tags.iter().any(|tag| tag == "canonical") && key(&form.form, language) == word_key
        })
        .map_or_else(|| record.word.clone(), |form| form.form.clone())
}

pub(super) fn pronunciations(record: &Record) -> Vec<Pronunciation> {
    record
        .sounds
        .iter()
        .filter_map(|sound| {
            let ipa = sound.ipa.clone()?;
            Some(Pronunciation {
                ipa,
                labels: sound.tags.clone(),
            })
        })
        .collect()
}

/// The senses with a gloss. A sense that only heads the sub-senses after it
/// (`[with prepositional]`) is dropped: they carry it as their context.
fn senses(senses: &[RecordSense]) -> Vec<Sense> {
    senses
        .iter()
        .enumerate()
        .filter(|(index, sense)| {
            let heads_next = senses.get(index + 1).is_some_and(|next| {
                next.glosses.len() > sense.glosses.len() && next.glosses.starts_with(&sense.glosses)
            });
            !(heads_next && sense.examples.is_empty())
        })
        .filter_map(|(_, sense)| self::sense(sense))
        .collect()
}

fn sense(sense: &RecordSense) -> Option<Sense> {
    let (gloss, parents) = sense.glosses.split_last()?;
    Some(Sense {
        context: (!parents.is_empty()).then(|| join_glosses(parents)),
        gloss: gloss.clone(),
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

/// A sub-sense's parent glosses, broadest first, as one line. A parent often ends in its own
/// colon (`inflection of соба́ка (sobáka):`), which neither the join nor the context keeps.
fn join_glosses(glosses: &[String]) -> String {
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
pub(super) fn forms(forms: &[RecordForm]) -> Vec<Form> {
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
pub(super) fn keys(word: &str, headword: &str, forms: &[Form], language: &Language) -> Vec<Key> {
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
pub(super) fn part_of_speech(pos: &str) -> String {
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
    use super::{join_glosses, senses};
    use crate::kaikki::record::RecordSense;

    fn strings(all: &[&str]) -> Vec<String> {
        all.iter().map(|text| (*text).to_owned()).collect()
    }

    fn record_sense(glosses: &[&str]) -> RecordSense {
        serde_json::from_value(serde_json::json!({ "glosses": glosses })).unwrap()
    }

    #[test]
    fn parent_glosses_join_with_one_colon_and_none_at_the_end() {
        assert_eq!(
            join_glosses(&strings(&["[with prepositional]"])),
            "[with prepositional]"
        );
        assert_eq!(
            join_glosses(&strings(&["inflection of соба́ка (sobáka):"])),
            "inflection of соба́ка (sobáka)"
        );
        assert_eq!(join_glosses(&strings(&["a:", "b"])), "a: b");
    }

    #[test]
    fn a_sub_sense_carries_its_parent_as_context() {
        let senses = senses(&[
            record_sense(&["[with prepositional]"]),
            record_sense(&["[with prepositional]", "about, of, on"]),
            record_sense(&["[with prepositional]", "on, in"]),
            record_sense(&["against"]),
        ]);
        let lines: Vec<(Option<&str>, &str)> = senses
            .iter()
            .map(|s| (s.context.as_deref(), s.gloss.as_str()))
            .collect();
        assert_eq!(
            lines,
            [
                (Some("[with prepositional]"), "about, of, on"),
                (Some("[with prepositional]"), "on, in"),
                (None, "against"),
            ]
        );
    }
}
