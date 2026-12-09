use serde::{Deserialize, Serialize};

use super::PackInfo;

/// The packs one release offers for download, as its `catalog.json`: what the app's pack manager
/// lists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    /// The [`crate::FORMAT_VERSION`] every pack in it was written with. An app made for another
    /// version can open none of them.
    pub format_version: i64,
    pub packs: Vec<CatalogPack>,
}

/// One pack in a [`Catalog`]: what it is, and where to download it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogPack {
    #[serde(flatten)]
    pub info: PackInfo,
    /// The pack, compressed as one zstd frame.
    pub url: String,
    /// The download's size in bytes.
    pub size: u64,
    /// The download's SHA-256, in lower-case hex.
    pub sha256: String,
    /// The pack's size once decompressed: the space it takes on the device.
    pub unpacked_size: u64,
}
