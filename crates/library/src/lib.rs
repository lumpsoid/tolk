//! The packs installed on the device, one file per pack in one directory. [`Library`] lists them,
//! installs a downloaded pack once it has checked it against its catalog entry, and removes them.

mod error;
mod library;
pub mod model;

pub use error::InstallError;
pub use library::Library;
pub use model::Installed;
