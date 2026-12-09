//! The part of a kaikki record the importer reads; serde skips the rest. Field names are
//! kaikki's.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct Record {
    pub word: String,
    pub lang_code: String,
    pub pos: Option<String>,
    #[serde(default)]
    pub senses: Vec<RecordSense>,
    #[serde(default)]
    pub forms: Vec<RecordForm>,
    #[serde(default)]
    pub sounds: Vec<RecordSound>,
    pub etymology_text: Option<String>,
    #[serde(default)]
    pub synonyms: Vec<RecordLink>,
    #[serde(default)]
    pub antonyms: Vec<RecordLink>,
    #[serde(default)]
    pub derived: Vec<RecordLink>,
    #[serde(default)]
    pub related: Vec<RecordLink>,
    /// Where older dumps keep translations; current ones keep them on the senses.
    #[serde(default)]
    pub translations: Vec<RecordTranslation>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RecordSense {
    /// From the broadest to the most specific, for a sub-sense.
    #[serde(default)]
    pub glosses: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub examples: Vec<RecordExample>,
    #[serde(default)]
    pub form_of: Vec<RecordLink>,
    #[serde(default)]
    pub alt_of: Vec<RecordLink>,
    #[serde(default)]
    pub synonyms: Vec<RecordLink>,
    #[serde(default)]
    pub antonyms: Vec<RecordLink>,
    #[serde(default)]
    pub translations: Vec<RecordTranslation>,
}

/// One word of a translation table, in one language, for one meaning.
#[derive(Debug, Deserialize)]
pub(super) struct RecordTranslation {
    pub lang_code: Option<String>,
    /// What older dumps call `lang_code`.
    pub code: Option<String>,
    pub word: Option<String>,
    /// The meaning being translated (`an attempt to find something`).
    pub sense: Option<String>,
    /// When the word fits (`of a wanted criminal or a missing person`).
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RecordExample {
    pub text: Option<String>,
    pub translation: Option<String>,
    /// What older dumps call `translation`; current ones still write both.
    pub english: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RecordForm {
    pub form: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RecordSound {
    pub ipa: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RecordLink {
    pub word: Option<String>,
}
