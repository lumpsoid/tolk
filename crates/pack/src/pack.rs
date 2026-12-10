use std::path::Path;

use fst::{Automaton, IntoStreamer, Set, Streamer};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use zstd::bulk::Decompressor;
use zstd::dict::DecoderDictionary;

use crate::schema::FORMAT_VERSION;
use crate::{Entry, EntryId, EntryPreview, KeyKind, Language, PackError, PackInfo};

/// A finished pack, open for reading.
pub struct Pack {
    conn: Connection,
    info: PackInfo,
    dictionary: DecoderDictionary<'static>,
    /// Every distinct key, held in memory: typo-tolerant search walks it rather than the table.
    key_set: Set<Vec<u8>>,
}

impl Pack {
    /// Opens the pack at `path`, refusing one that is unfinished or of another format version.
    pub fn open(path: &Path) -> Result<Pack, PackError> {
        let conn = connect(path)?;
        let info = conn.query_row("SELECT * FROM info", [], read_info)??;
        let (dictionary, key_set): (Vec<u8>, Vec<u8>) =
            conn.query_row("SELECT body_dictionary, key_set FROM derived", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?;
        Ok(Pack {
            conn,
            info,
            dictionary: DecoderDictionary::copy(&dictionary),
            key_set: Set::new(key_set)?,
        })
    }

    /// The [`PackInfo`] of the pack at `path`, refusing what [`Pack::open`] refuses, without
    /// loading what a search needs: for listing packs.
    pub fn read_info(path: &Path) -> Result<PackInfo, PackError> {
        connect(path)?.query_row("SELECT * FROM info", [], read_info)?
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
            let corrupt = |error: &dyn std::fmt::Display| {
                PackError::Corrupt(format!("entry {}: {error}", id.0))
            };
            let size = Decompressor::upper_bound(&body).ok_or_else(|| corrupt(&"no size"))?;
            let body = Decompressor::with_prepared_dictionary(&self.dictionary)
                .and_then(|mut decompressor| decompressor.decompress(&body, size))
                .map_err(|error| corrupt(&error))?;
            postcard::from_bytes(&body).map_err(|error| corrupt(&error))
        })
        .transpose()
    }

    /// What a result list shows of the entry, without decoding its body.
    pub fn preview(&self, id: EntryId) -> Result<Option<EntryPreview>, PackError> {
        Ok(self
            .conn
            .prepare_cached("SELECT headword, part_of_speech, summary FROM entries WHERE id = ?1")?
            .query_row(params![id.0], |row| {
                Ok(EntryPreview {
                    headword: row.get(0)?,
                    part_of_speech: row.get(1)?,
                    summary: row.get(2)?,
                })
            })
            .optional()?)
    }

    /// The entries `key` leads to exactly, each with what the key was made from.
    pub fn entries_for(&self, key: &str) -> Result<Vec<(EntryId, KeyKind)>, PackError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT entry_id, kind FROM keys WHERE key = ?1 ORDER BY kind, entry_id",
        )?;
        let rows = statement.query_map(params![key], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.map(|row| read_hit(row?)).collect()
    }

    /// The entries of up to `limit` keys that start with `prefix`, in key order.
    pub fn entries_with_prefix(
        &self,
        prefix: &str,
        limit: usize,
    ) -> Result<Vec<(EntryId, KeyKind)>, PackError> {
        // Keys compare by their UTF-8 bytes, and no key goes on past the last code point.
        let end = format!("{prefix}{}", char::MAX);
        let mut statement = self.conn.prepare_cached(
            "SELECT entry_id, kind FROM keys WHERE key >= ?1 AND key < ?2 \
             ORDER BY key, entry_id, kind LIMIT ?3",
        )?;
        let rows = statement.query_map(params![prefix, end, limit as i64], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;
        rows.map(|row| read_hit(row?)).collect()
    }

    /// Up to `limit` keys `automaton` matches, in key order: what is near enough to a query is
    /// the lookup's to decide.
    pub fn keys_matching(&self, automaton: impl Automaton, limit: usize) -> Vec<String> {
        let mut stream = self.key_set.search(automaton).into_stream();
        let mut keys = Vec::new();
        while keys.len() < limit
            && let Some(found) = stream.next()
        {
            // Every key went in as a `String`.
            keys.push(String::from_utf8_lossy(found).into_owned());
        }
        keys
    }
}

/// A `keys` row's entry and kind, or why the kind is not a valid one.
fn read_hit((id, kind): (i64, i64)) -> Result<(EntryId, KeyKind), PackError> {
    let kind =
        KeyKind::from_column(kind).ok_or_else(|| PackError::Corrupt(format!("key kind {kind}")))?;
    Ok((EntryId(id), kind))
}

/// The info row, or why it is not a valid one.
/// Opens the pack at `path` read-only, refusing one that is unfinished or of another format
/// version.
fn connect(path: &Path) -> Result<Connection, PackError> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    match conn.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))? {
        FORMAT_VERSION => Ok(conn),
        0 => Err(PackError::Unfinished),
        found => Err(PackError::UnsupportedFormat { found }),
    }
}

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
