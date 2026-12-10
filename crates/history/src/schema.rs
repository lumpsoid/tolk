//! The history's tables, built by migrations. User data is migrated, never rebuilt: a change
//! appends a migration and never edits one that shipped.

/// Each step's SQL, oldest first. `PRAGMA user_version` counts the steps applied.
pub(crate) const MIGRATIONS: &[&str] = &["
CREATE TABLE visits (
    id INTEGER PRIMARY KEY,
    pack TEXT NOT NULL,
    entry INTEGER NOT NULL,
    headword TEXT NOT NULL,
    part_of_speech TEXT,
    summary TEXT,
    headword_language TEXT NOT NULL,
    gloss_language TEXT NOT NULL,
    at INTEGER NOT NULL
);
CREATE INDEX visits_by_entry ON visits (pack, headword);
CREATE INDEX visits_by_time ON visits (at);
"];

/// The version a store has once every migration ran.
pub(crate) const VERSION: i64 = MIGRATIONS.len() as i64;
