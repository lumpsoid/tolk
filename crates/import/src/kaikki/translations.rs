//! An English record's translation table into one language, as an entry of an English-to-that
//! language pack: the English headword, one sense per meaning translated.

use tolk_pack::{Entry, Key, Language, Sense};

use super::convert::{forms, headword, keys, part_of_speech, pronunciations};
use super::record::{Record, RecordTranslation};

/// The entry and its keys, or `None` when the record is not English or has no translation into
/// `target`.
pub(super) fn convert(record: Record, target: &Language) -> Option<(Entry, Vec<Key>)> {
    let english = Language::parse("en").ok()?;
    if record.lang_code != english.code() {
        return None;
    }
    let senses = senses(&record, target);
    if senses.is_empty() {
        return None;
    }
    let headword = headword(&record, &english);
    let forms = forms(&record.forms);
    let keys = keys(&record.word, &headword, &forms, &english);
    let entry = Entry {
        headword,
        part_of_speech: record.pos.as_deref().map(part_of_speech),
        pronunciations: pronunciations(&record),
        senses,
        forms,
        related: vec![],
        etymology: None,
    };
    Some((entry, keys))
}

/// One translation table's meaning, gathered across the record.
struct Meaning {
    /// The table's heading (`animal`).
    heading: Option<String>,
    /// Its rows in every language: how prominent the meaning is.
    rows: usize,
    /// Its words in the target language, each once.
    words: Vec<String>,
}

/// One sense per meaning with words in `target`: the meaning as context, the words as the gloss.
///
/// Main meaning first. kaikki attaches each table to the sense it guesses, and guesses wrong at
/// times (`dog`'s `animal` table under "someone who overeats"), or leaves it on the entry, so the
/// senses' order says little. The main meaning has the largest table across all languages: the
/// order is by table size, ties in the record's order. A table found on a sense with no heading
/// of its own takes the sense's gloss as its meaning.
fn senses(record: &Record, target: &Language) -> Vec<Sense> {
    let on_senses = record.senses.iter().flat_map(|sense| {
        let gloss = sense.glosses.last().cloned();
        sense
            .translations
            .iter()
            .map(move |translation| (translation, gloss.clone()))
    });
    let on_entry = record
        .translations
        .iter()
        .map(|translation| (translation, None));
    let mut meanings: Vec<Meaning> = Vec::new();
    for (translation, fallback) in on_senses.chain(on_entry) {
        let heading = translation.sense.clone().or(fallback);
        let index = match meanings
            .iter()
            .position(|meaning| meaning.heading == heading)
        {
            Some(index) => index,
            None => {
                meanings.push(Meaning {
                    heading,
                    rows: 0,
                    words: vec![],
                });
                meanings.len() - 1
            }
        };
        let meaning = &mut meanings[index];
        meaning.rows += 1;
        if let Some(word) = word(translation, target)
            && !meaning.words.contains(&word)
        {
            meaning.words.push(word);
        }
    }
    meanings.retain(|meaning| !meaning.words.is_empty());
    meanings.sort_by_key(|meaning| std::cmp::Reverse(meaning.rows));
    meanings
        .into_iter()
        .map(
            |Meaning {
                 heading: context,
                 words,
                 ..
             }| Sense {
                context,
                gloss: words.join(", "),
                labels: vec![],
                examples: vec![],
                see: None,
            },
        )
        .collect()
}

/// The translation's word, with its note, when it is into `target`.
fn word(translation: &RecordTranslation, target: &Language) -> Option<String> {
    let code = translation
        .lang_code
        .as_deref()
        .or(translation.code.as_deref())?;
    if code != target.code() {
        return None;
    }
    let word = translation.word.clone()?;
    Some(match &translation.note {
        Some(note) => format!("{word} ({note})"),
        None => word,
    })
}

#[cfg(test)]
mod tests {
    use super::convert;
    use crate::kaikki::record::Record;
    use tolk_pack::Language;

    #[test]
    fn older_entry_level_translations_are_read_too() {
        let record: Record = serde_json::from_value(serde_json::json!({
            "word": "dog",
            "lang_code": "en",
            "pos": "noun",
            "senses": [{ "glosses": ["A mammal."] }],
            "translations": [
                { "code": "ru", "sense": "animal", "word": "соба́ка" },
                { "code": "ru", "sense": "animal", "word": "пёс" },
                { "code": "de", "sense": "animal", "word": "Hund" },
            ],
        }))
        .unwrap();
        let (entry, _) = convert(record, &Language::parse("ru").unwrap()).unwrap();
        assert_eq!(entry.senses.len(), 1);
        assert_eq!(entry.senses[0].line(), "animal: соба́ка, пёс");
    }

    #[test]
    fn the_meaning_with_the_largest_table_comes_first() {
        let record: Record = serde_json::from_value(serde_json::json!({
            "word": "dog",
            "lang_code": "en",
            "senses": [
                { "glosses": ["A male dog."], "translations": [
                    { "lang_code": "ru", "sense": "male canine", "word": "кобе́ль" },
                ]},
                { "glosses": ["Someone who overeats."], "translations": [
                    { "lang_code": "ru", "sense": "animal", "word": "соба́ка" },
                    { "lang_code": "de", "sense": "animal", "word": "Hund" },
                    { "lang_code": "fr", "sense": "animal", "word": "chien" },
                ]},
                { "glosses": ["A dull woman."], "translations": [
                    { "lang_code": "ru", "sense": "dull woman", "word": "крокоди́л" },
                ]},
            ],
        }))
        .unwrap();
        let (entry, _) = convert(record, &Language::parse("ru").unwrap()).unwrap();
        let lines: Vec<String> = entry.senses.iter().map(|sense| sense.line()).collect();
        assert_eq!(
            lines,
            [
                "animal: соба́ка",
                "male canine: кобе́ль",
                "dull woman: крокоди́л"
            ]
        );
    }

    #[test]
    fn an_entry_without_translations_into_the_target_is_skipped() {
        let record: Record = serde_json::from_value(serde_json::json!({
            "word": "dog",
            "lang_code": "en",
            "senses": [{ "glosses": ["A mammal."] }],
        }))
        .unwrap();
        assert!(convert(record, &Language::parse("ru").unwrap()).is_none());
    }
}
