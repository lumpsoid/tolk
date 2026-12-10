/// An entry's place in its pack. Only meaningful with the pack it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(pub(crate) i64);

impl From<EntryId> for i64 {
    fn from(id: EntryId) -> i64 {
        id.0
    }
}

/// The way back from [`From<EntryId> for i64`], for an id that went through the app: a number
/// that is no entry of the pack finds nothing.
impl From<i64> for EntryId {
    fn from(id: i64) -> EntryId {
        EntryId(id)
    }
}
