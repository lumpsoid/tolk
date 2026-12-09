use std::path::Path;

use rusqlite::{Connection, params};

use crate::schema::{CREATE, FORMAT_VERSION};
use crate::{Entry, EntryId, Key, PackError, PackInfo};

/// Writes a new pack. Everything happens in one transaction that [`PackWriter::finish`]
/// commits; a writer dropped before that leaves a file [`crate::Pack::open`] refuses.
pub struct PackWriter {
    conn: Connection,
}

impl PackWriter {
    /// Starts the pack at `path`, which must not exist yet.
    pub fn create(path: &Path, info: &PackInfo) -> Result<PackWriter, PackError> {
        if path.exists() {
            return Err(PackError::Exists(path.to_owned()));
        }
        let conn = Connection::open(path)?;
        // No journal: a pack is written once, start to end. A writer that stops leaves pages
        // behind, but never `user_version`, which only `finish` sets.
        conn.execute_batch("PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF; BEGIN;")?;
        conn.execute_batch(CREATE)?;
        conn.execute(
            "INSERT INTO info VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                info.id,
                info.title,
                info.headword_language.code(),
                info.gloss_language.code(),
                info.source,
                info.source_version,
                info.license,
                info.attribution,
            ],
        )?;
        Ok(PackWriter { conn })
    }

    /// Adds `entry`, found by `keys`. A key given twice for one entry is kept once.
    pub fn add(&mut self, entry: &Entry, keys: &[Key]) -> Result<EntryId, PackError> {
        let body = postcard::to_allocvec(entry)
            .map_err(|error| PackError::Corrupt(format!("cannot encode an entry: {error}")))?;
        self.conn
            .prepare_cached(
                "INSERT INTO entries (headword, part_of_speech, summary, body) VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![entry.headword, entry.part_of_speech, entry.summary(), body])?;
        let id = self.conn.last_insert_rowid();
        let mut insert_key = self
            .conn
            .prepare_cached("INSERT OR IGNORE INTO keys VALUES (?1, ?2, ?3)")?;
        for key in keys {
            insert_key.execute(params![key.text, id, key.kind.to_column()])?;
        }
        Ok(EntryId(id))
    }

    /// Commits the pack and marks it finished.
    pub fn finish(self) -> Result<(), PackError> {
        self.conn.execute_batch(&format!(
            "PRAGMA user_version = {FORMAT_VERSION}; COMMIT; ANALYZE; VACUUM;"
        ))?;
        Ok(())
    }
}
