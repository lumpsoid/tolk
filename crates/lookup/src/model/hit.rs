use tolk_pack::{EntryId, EntryPreview};

use crate::MatchKind;

/// One result: an entry, what a result list shows of it and how it matched the query.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The id of the pack the entry is in ([`tolk_pack::PackInfo::id`]).
    pub pack: String,
    pub entry: EntryId,
    pub preview: EntryPreview,
    pub kind: MatchKind,
}
