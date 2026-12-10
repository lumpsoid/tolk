use tolk_pack::{EntryId, EntryPreview, Language};

use crate::MatchKind;

/// One result: an entry, what a result list shows of it and how it matched the query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The id of the pack the entry is in ([`tolk_pack::PackInfo::id`]).
    pub pack: String,
    /// The pack's headword and gloss languages, so a list over several packs can tell its
    /// results apart (`dog` in English-Russian and in English-Serbo-Croatian).
    pub headword_language: Language,
    pub gloss_language: Language,
    pub entry: EntryId,
    pub preview: EntryPreview,
    pub kind: MatchKind,
}
