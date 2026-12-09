use serde::{Deserialize, Serialize};

use super::Example;

/// One meaning of an entry, in the pack's gloss language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sense {
    /// What the gloss is under, shown above it: a sub-sense's broader meaning
    /// (`[with prepositional]` over `about, of, on`), or, in a translation pack, the meaning
    /// being translated (`an attempt to find something` over `по́иск, о́быск`).
    pub context: Option<String>,
    pub gloss: String,
    /// Usage and grammar labels, as display text (`colloquial`, `figurative`, `transitive`).
    pub labels: Vec<String>,
    pub examples: Vec<Example>,
    /// The headword this sense points to, when the sense is a form or spelling of another word
    /// (`собаки` -> `собака`). The app looks it up when tapped.
    pub see: Option<String>,
}

impl Sense {
    /// The sense on one line, context first (`inflection of соба́ка: nominative plural`).
    pub fn line(&self) -> String {
        match &self.context {
            Some(context) => format!("{context}: {}", self.gloss),
            None => self.gloss.clone(),
        }
    }
}
