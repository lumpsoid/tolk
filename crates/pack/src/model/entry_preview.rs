/// What a result list shows of an entry: read from its row, without decoding its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryPreview {
    /// As it is written for reading (`соба́ка`), like [`crate::Entry::headword`].
    pub headword: String,
    pub part_of_speech: Option<String>,
    /// [`crate::Entry::summary`].
    pub summary: Option<String>,
}
