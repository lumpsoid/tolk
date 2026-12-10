use std::io;

use tolk_pack::PackError;

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    /// A pack id becomes a file name, so it is held to lower-case letters, digits and dashes.
    #[error("not a pack id: {0:?}")]
    InvalidId(String),
    #[error("cancelled")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] io::Error),
    /// The download is not the file the catalog describes: cut short, too long or altered.
    #[error("the download does not match the catalog")]
    Mismatch,
    #[error("the download is not a pack this app reads: {0}")]
    Pack(#[from] PackError),
    #[error("the download holds pack {found:?}, not {expected:?}")]
    WrongPack { expected: String, found: String },
}
