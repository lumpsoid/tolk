use serde::{Deserialize, Serialize};

use super::{Form, Pronunciation, Related, Sense};

/// One headword with one part of speech, as the entry screen shows it. A word that is both a
/// noun and a verb is two entries. The languages are the pack's: an entry does not repeat them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// As it is written for reading, with stress marks and diacritics (`соба́ка`).
    pub headword: String,
    /// Display label (`noun`, `verb`), absent when the source gives none.
    pub part_of_speech: Option<String>,
    pub pronunciations: Vec<Pronunciation>,
    pub senses: Vec<Sense>,
    /// Inflected and alternative forms (`соба́ки`: genitive singular).
    pub forms: Vec<Form>,
    pub related: Vec<Related>,
    pub etymology: Option<String>,
}

impl Entry {
    /// The one line a result list shows under the headword: the first sense's gloss.
    pub fn summary(&self) -> Option<&str> {
        self.senses.first().map(|sense| sense.gloss.as_str())
    }
}
