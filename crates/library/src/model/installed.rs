use tolk_pack::PackInfo;

/// A pack file in the library.
#[derive(Debug, Clone, PartialEq)]
pub enum Installed {
    Readable(PackInfo),
    /// There, but this app cannot open it: made for another format, or damaged. Installing it
    /// again replaces it.
    Unreadable {
        id: String,
        reason: String,
    },
}

impl Installed {
    pub fn id(&self) -> &str {
        match self {
            Installed::Readable(info) => &info.id,
            Installed::Unreadable { id, .. } => id,
        }
    }
}
