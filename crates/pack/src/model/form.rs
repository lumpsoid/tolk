use serde::{Deserialize, Serialize};

/// Another form of the headword: an inflection, a spelling in another script, an alternative.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Form {
    /// As it is written for reading (`соба́ки`).
    pub text: String,
    /// What makes it this form, as display text (`genitive`, `singular`; `Cyrillic`).
    pub labels: Vec<String>,
}
