use std::path::Path;

use fst::SetBuilder;
use rusqlite::{Connection, params};
use zstd::bulk::Compressor;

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

    /// Compresses the bodies, builds the key set, commits the pack and marks it finished.
    pub fn finish(self) -> Result<(), PackError> {
        let dictionary = self.train_dictionary()?;
        self.compress_bodies(&dictionary)?;
        let key_set = self.key_set()?;
        self.conn.execute(
            "INSERT INTO derived VALUES (?1, ?2)",
            params![dictionary, key_set],
        )?;
        self.conn.execute_batch(&format!(
            "PRAGMA user_version = {FORMAT_VERSION}; COMMIT; ANALYZE; VACUUM;"
        ))?;
        Ok(())
    }

    /// A zstd dictionary trained on bodies spread evenly over the pack, or an empty one when
    /// there are too few to train on. Entry bodies are short and repeat the same labels and
    /// glosses, which compressing each one alone cannot see.
    fn train_dictionary(&self) -> Result<Vec<u8>, PackError> {
        let count: i64 = self
            .conn
            .query_row("SELECT count(*) FROM entries", [], |row| row.get(0))?;
        let step = (count / DICTIONARY_SAMPLES).max(1);
        let samples: Vec<Vec<u8>> = self
            .conn
            .prepare("SELECT body FROM entries WHERE id % ?1 = 0")?
            .query_map(params![step], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        // Training refuses a sample set too small to learn from; such a pack is small anyway.
        Ok(zstd::dict::from_samples(&samples, DICTIONARY_SIZE).unwrap_or_default())
    }

    /// Replaces every body with its zstd frame, a batch of rows at a time.
    fn compress_bodies(&self, dictionary: &[u8]) -> Result<(), PackError> {
        let mut compressor =
            Compressor::with_dictionary(COMPRESSION_LEVEL, dictionary).map_err(PackError::Zstd)?;
        let mut select = self
            .conn
            .prepare("SELECT id, body FROM entries WHERE id > ?1 ORDER BY id LIMIT 1024")?;
        let mut update = self
            .conn
            .prepare("UPDATE entries SET body = ?2 WHERE id = ?1")?;
        let mut last = 0;
        loop {
            let batch: Vec<(i64, Vec<u8>)> = select
                .query_map(params![last], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()?;
            let Some(&(id, _)) = batch.last() else {
                return Ok(());
            };
            last = id;
            for (id, body) in batch {
                let frame = compressor.compress(&body).map_err(PackError::Zstd)?;
                update.execute(params![id, frame])?;
            }
        }
    }

    /// Every distinct key as an fst set. SQLite orders text by its UTF-8 bytes, as fst needs.
    fn key_set(&self) -> Result<Vec<u8>, PackError> {
        let mut builder = SetBuilder::memory();
        let mut statement = self
            .conn
            .prepare("SELECT DISTINCT key FROM keys ORDER BY key")?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            builder.insert(row.get::<_, String>(0)?)?;
        }
        Ok(builder.into_inner()?)
    }
}

/// How many bodies the dictionary is trained on, at most.
const DICTIONARY_SAMPLES: i64 = 20_000;
/// zstd's own default dictionary size.
const DICTIONARY_SIZE: usize = 112_640;
/// Packs are compressed once, at import, and read many times: spend the time.
const COMPRESSION_LEVEL: i32 = 19;
