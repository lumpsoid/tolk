use serde::{Deserialize, Serialize};

use super::Language;

/// What a pack is: one dictionary in one direction, with where its data came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackInfo {
    /// Stable across rebuilds of the same dictionary (`kaikki-ru-en`).
    pub id: String,
    pub title: String,
    /// The language of the headwords, forms and examples.
    pub headword_language: Language,
    /// The language of the glosses and example translations.
    pub gloss_language: Language,
    /// Where the data came from, as display text (`kaikki.org, English Wiktionary`).
    pub source: String,
    /// The source's version or date, as display text (`2026-10-30`).
    pub source_version: String,
    /// The data's license (`CC BY-SA 4.0`) and the attribution it requires, shown by the app.
    pub license: String,
    pub attribution: String,
}
