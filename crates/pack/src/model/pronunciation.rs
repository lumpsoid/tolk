use serde::{Deserialize, Serialize};

/// How the headword sounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pronunciation {
    /// IPA, with the source's brackets (`[sɐˈbakə]`, `/dɒɡ/`).
    pub ipa: String,
    /// Where it is said so (`UK`, `US`), as display text.
    pub labels: Vec<String>,
}
