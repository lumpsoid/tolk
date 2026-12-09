use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};

use crate::schema::FORMAT_VERSION;
use crate::{Entry, EntryId, KeyKind, Language, PackError, PackInfo};

/// A finished pack, open for reading.
pub struct Pack {
    conn: Connection,
    info: PackInfo,
}

impl Pack {
    /// Opens the pack at `path`, refusing one that is unfinished or of another format version.
    pub fn open(path: &Path) -> Result<Pack, PackError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        match conn.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))? {
            FORMAT_VERSION => {}
            0 => return Err(PackError::Unfinished),
            found => return Err(PackError::UnsupportedFormat { found }),
        }
        let info = conn.query_row("SELECT * FROM info", [], read_info)??;
        Ok(Pack { conn, info })
    }

    pub fn info(&self) -> &PackInfo {
        &self.info
    }

    pub fn entry(&self, id: EntryId) -> Result<Option<Entry>, PackError> {
        let body: Option<Vec<u8>> = self
            .conn
            .prepare_cached("SELECT body FROM entries WHERE id = ?1")?
            .query_row(params![id.0], |row| row.get(0))
            .optional()?;
        body.map(|body| {
            postcard::from_bytes(&body)
                .map_err(|error| PackError::Corrupt(format!("entry {}: {error}", id.0)))
        })
        .transpose()
    }

    /// The entries `key` leads to exactly, each with what the key was made from.
    pub fn entries_for(&self, key: &str) -> Result<Vec<(EntryId, KeyKind)>, PackError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT entry_id, kind FROM keys WHERE key = ?1 ORDER BY kind, entry_id",
        )?;
        let rows = statement.query_map(params![key], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.map(|row| {
            let (id, kind): (i64, i64) = row?;
            let kind = KeyKind::from_column(kind)
                .ok_or_else(|| PackError::Corrupt(format!("key kind {kind}")))?;
            Ok((EntryId(id), kind))
        })
        .collect()
    }
}

/// The info row, or why it is not a valid one.
fn read_info(row: &Row<'_>) -> rusqlite::Result<Result<PackInfo, PackError>> {
    let language = |index: usize| -> rusqlite::Result<Result<Language, PackError>> {
        let code: String = row.get(index)?;
        Ok(Language::parse(&code).map_err(|error| PackError::Corrupt(error.to_string())))
    };
    let (headword_language, gloss_language) = match (language(2)?, language(3)?) {
        (Ok(headword), Ok(gloss)) => (headword, gloss),
        (Err(error), _) | (_, Err(error)) => return Ok(Err(error)),
    };
    Ok(Ok(PackInfo {
        id: row.get(0)?,
        title: row.get(1)?,
        headword_language,
        gloss_language,
        source: row.get(4)?,
        source_version: row.get(5)?,
        license: row.get(6)?,
        attribution: row.get(7)?,
    }))
}
