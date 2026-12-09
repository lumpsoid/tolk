//! kaikki.org's Wiktionary extracts: one JSON object per line, one line per word and part of
//! speech, for one language section of English Wiktionary.

mod convert;
mod record;

use std::io::BufRead;

use tolk_pack::{Language, PackError, PackWriter};

/// What an import did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Imported {
    pub entries: u64,
    /// Lines with nothing the model can show (no glossed sense), or of another language.
    pub skipped: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("reading line {line}: {source}")]
    Read { line: u64, source: std::io::Error },
    #[error("line {line} is not a kaikki record: {source}")]
    Parse {
        line: u64,
        source: serde_json::Error,
    },
    #[error(transparent)]
    Pack(#[from] PackError),
}

/// Writes every record of `language` in `input` to `writer`.
pub fn import(
    input: impl BufRead,
    language: &Language,
    writer: &mut PackWriter,
) -> Result<Imported, ImportError> {
    let mut imported = Imported::default();
    for (index, line) in input.lines().enumerate() {
        let line_number = index as u64 + 1;
        let line = line.map_err(|source| ImportError::Read {
            line: line_number,
            source,
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let record: record::Record =
            serde_json::from_str(&line).map_err(|source| ImportError::Parse {
                line: line_number,
                source,
            })?;
        match convert::convert(record, language) {
            Some((entry, keys)) => {
                writer.add(&entry, &keys)?;
                imported.entries += 1;
            }
            None => imported.skipped += 1,
        }
    }
    Ok(imported)
}
