use serde::{Deserialize, Serialize};

/// A usage example, in the headword's language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Example {
    pub text: String,
    /// In the pack's gloss language, when the source gives one.
    pub translation: Option<String>,
}
