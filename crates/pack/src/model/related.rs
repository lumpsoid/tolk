use serde::{Deserialize, Serialize};

/// Another headword the entry relates to. The app looks it up when tapped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Related {
    pub relation: Relation,
    pub headword: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Relation {
    Synonym,
    Antonym,
    Derived,
    /// Related in a way the source does not name more closely.
    Other,
}
