//! The pack file's tables. A change to them, or to how an entry is encoded, is a new
//! [`FORMAT_VERSION`]: packs are rebuilt from their source, never migrated.

/// Stored as `PRAGMA user_version`, set only when the writer finishes, so 0 means unfinished.
pub const FORMAT_VERSION: i64 = 2;

/// `entries.body` is the whole [`crate::Entry`] in postcard; `headword`, `part_of_speech` and
/// `summary` repeat what a result list shows, so listing results decodes no body.
pub(crate) const CREATE: &str = "
CREATE TABLE info (
    id TEXT NOT NULL,
    title TEXT NOT NULL,
    headword_language TEXT NOT NULL,
    gloss_language TEXT NOT NULL,
    source TEXT NOT NULL,
    source_version TEXT NOT NULL,
    license TEXT NOT NULL,
    attribution TEXT NOT NULL
);
CREATE TABLE entries (
    id INTEGER PRIMARY KEY,
    headword TEXT NOT NULL,
    part_of_speech TEXT,
    summary TEXT,
    body BLOB NOT NULL
);
CREATE TABLE keys (
    key TEXT NOT NULL,
    entry_id INTEGER NOT NULL,
    kind INTEGER NOT NULL,
    PRIMARY KEY (key, entry_id, kind)
) WITHOUT ROWID;
";
