/// An entry's place in its pack. Only meaningful with the pack it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId(pub(crate) i64);

impl From<EntryId> for i64 {
    fn from(id: EntryId) -> i64 {
        id.0
    }
}
