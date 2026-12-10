use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::schema::{MIGRATIONS, VERSION};
use crate::{HistoryError, Visit, Visited};

/// The history of opened entries: one row per entry, the latest visit first.
pub struct History {
    conn: Connection,
}

impl History {
    /// Opens the history at `path`, making it if it is not there and bringing its tables up to
    /// date. Refuses one written by a newer app.
    pub fn open(path: &Path) -> Result<History, HistoryError> {
        let mut conn = Connection::open(path)?;
        let found: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if found > VERSION {
            return Err(HistoryError::Newer { found });
        }
        for (step, sql) in (1..)
            .zip(MIGRATIONS)
            .skip(usize::try_from(found).unwrap_or(0))
        {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", step)?;
            tx.commit()?;
        }
        Ok(History { conn })
    }

    /// Records that `visit` was opened at `at`, seconds since the Unix epoch. An entry opened
    /// before (same pack, headword and part of speech) moves to the top rather than repeating.
    pub fn record(&mut self, visit: &Visit, at: i64) -> Result<(), HistoryError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "DELETE FROM visits WHERE pack = ?1 AND headword = ?2 AND part_of_speech IS ?3",
            params![visit.pack, visit.headword, visit.part_of_speech],
        )?;
        tx.execute(
            "INSERT INTO visits (pack, entry, headword, part_of_speech, summary,
                headword_language, gloss_language, at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                visit.pack,
                visit.entry,
                visit.headword,
                visit.part_of_speech,
                visit.summary,
                visit.headword_language,
                visit.gloss_language,
                at,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Up to `limit` visits, the latest first.
    pub fn recent(&self, limit: usize) -> Result<Vec<Visited>, HistoryError> {
        let mut statement = self.conn.prepare_cached(&format!(
            "SELECT {COLUMNS} FROM visits ORDER BY at DESC, id DESC LIMIT ?1"
        ))?;
        let rows = statement.query_map([i64::try_from(limit).unwrap_or(i64::MAX)], read)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The visit `id`, or `None` when it is no longer in the history.
    pub fn visited(&self, id: i64) -> Result<Option<Visited>, HistoryError> {
        Ok(self
            .conn
            .prepare_cached(&format!("SELECT {COLUMNS} FROM visits WHERE id = ?1"))?
            .query_row([id], read)
            .optional()?)
    }

    /// Forgets every visit.
    pub fn clear(&self) -> Result<(), HistoryError> {
        self.conn.execute("DELETE FROM visits", [])?;
        Ok(())
    }
}

const COLUMNS: &str =
    "id, pack, entry, headword, part_of_speech, summary, headword_language, gloss_language, at";

fn read(row: &Row<'_>) -> rusqlite::Result<Visited> {
    Ok(Visited {
        id: row.get(0)?,
        visit: Visit {
            pack: row.get(1)?,
            entry: row.get(2)?,
            headword: row.get(3)?,
            part_of_speech: row.get(4)?,
            summary: row.get(5)?,
            headword_language: row.get(6)?,
            gloss_language: row.get(7)?,
        },
        at: row.get(8)?,
    })
}
