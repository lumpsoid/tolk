use crate::Visit;

/// A [`Visit`] in the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visited {
    /// Its row: what the history screen hands the entry screen to open it again.
    pub id: i64,
    pub visit: Visit,
    /// When it was last opened, in seconds since the Unix epoch.
    pub at: i64,
}
