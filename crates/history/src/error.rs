#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    /// Written by a newer version of the app, whose tables this one does not know.
    #[error(
        "history version {found}, this app knows up to {}",
        crate::schema::VERSION
    )]
    Newer { found: i64 },
}
