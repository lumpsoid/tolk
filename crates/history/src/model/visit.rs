/// An opened entry, as the history keeps it: where it was, and what the list shows of it.
///
/// The entry id is only good for the pack build it came from; a rebuilt pack numbers its entries
/// anew, so the headword and part of speech are what find the entry again after an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visit {
    pub pack: String,
    pub entry: i64,
    /// As written for reading (`соба́ка`).
    pub headword: String,
    pub part_of_speech: Option<String>,
    /// The first sense on one line, as it read when the entry was opened.
    pub summary: Option<String>,
    /// The pack's languages, as codes (`ru`, `en`): shown even once the pack is removed.
    pub headword_language: String,
    pub gloss_language: String,
}
