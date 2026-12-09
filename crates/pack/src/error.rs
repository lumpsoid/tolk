use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("{0} already exists")]
    Exists(PathBuf),
    /// The writer never finished: the import failed or was stopped.
    #[error("the pack was not finished")]
    Unfinished,
    /// Made for another version of the format. Packs are rebuilt, not migrated: get it again.
    #[error("pack format {found}, this app reads {}", crate::FORMAT_VERSION)]
    UnsupportedFormat { found: i64 },
    #[error("zstd: {0}")]
    Zstd(std::io::Error),
    #[error("key set: {0}")]
    KeySet(#[from] fst::Error),
    #[error("the pack is corrupt: {0}")]
    Corrupt(String),
}
