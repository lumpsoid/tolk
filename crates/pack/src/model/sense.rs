use serde::{Deserialize, Serialize};

use super::Example;

/// One meaning of an entry, in the pack's gloss language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sense {
    pub gloss: String,
    /// Usage and grammar labels, as display text (`colloquial`, `figurative`, `transitive`).
    pub labels: Vec<String>,
    pub examples: Vec<Example>,
    /// The headword this sense points to, when the sense is a form or spelling of another word
    /// (`собаки` -> `собака`). The app looks it up when tapped.
    pub see: Option<String>,
}
