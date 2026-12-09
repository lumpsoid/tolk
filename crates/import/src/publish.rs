//! Readies finished packs for download: each compressed under its id, and the catalog that
//! lists them.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use tolk_pack::{Catalog, CatalogPack, FORMAT_VERSION, Pack, PackError};

/// The catalog's file name in the output, and so in the release.
pub const CATALOG_FILE: &str = "catalog.json";

/// Packs are compressed once and downloaded many times: spend the time.
const COMPRESSION_LEVEL: i32 = 19;

#[derive(Debug, thiserror::Error)]
pub enum PublishError {
    #[error("{path}: {source}")]
    Pack { path: PathBuf, source: PackError },
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("more than one pack has the id {0:?}")]
    DuplicateId(String),
    #[error("writing the catalog: {0}")]
    Catalog(serde_json::Error),
}

/// Writes each of `packs` into `output` as `<id>.pack.zst`, to be downloaded from under
/// `base_url`, then the catalog that lists them. Overwrites nothing: every file it writes must
/// not exist yet.
pub fn publish(packs: &[PathBuf], base_url: &str, output: &Path) -> Result<Catalog, PublishError> {
    fs::create_dir_all(output).map_err(io_error(output))?;
    let mut ids = HashSet::new();
    let mut catalog = Catalog {
        format_version: FORMAT_VERSION,
        packs: Vec::with_capacity(packs.len()),
    };
    for path in packs {
        let info = Pack::open(path)
            .map_err(|source| PublishError::Pack {
                path: path.clone(),
                source,
            })?
            .info()
            .clone();
        if !ids.insert(info.id.clone()) {
            return Err(PublishError::DuplicateId(info.id));
        }
        let file = format!("{}.pack.zst", info.id);
        let download = compress(path, &output.join(&file))?;
        catalog.packs.push(CatalogPack {
            info,
            url: format!("{}/{file}", base_url.trim_end_matches('/')),
            size: download.size,
            sha256: download.sha256,
            unpacked_size: fs::metadata(path).map_err(io_error(path))?.len(),
        });
    }
    let path = output.join(CATALOG_FILE);
    let file = File::create_new(&path).map_err(io_error(&path))?;
    serde_json::to_writer_pretty(file, &catalog).map_err(PublishError::Catalog)?;
    Ok(catalog)
}

/// What a compressed file came to.
struct Download {
    size: u64,
    sha256: String,
}

/// Compresses the pack at `path` into a new file at `to`, hashing it as it is written.
fn compress(path: &Path, to: &Path) -> Result<Download, PublishError> {
    let source = File::open(path).map_err(io_error(path))?;
    let mut hashed = Hashed {
        file: File::create_new(to).map_err(io_error(to))?,
        hasher: Sha256::new(),
        size: 0,
    };
    zstd::stream::copy_encode(source, &mut hashed, COMPRESSION_LEVEL).map_err(io_error(to))?;
    hashed.file.sync_all().map_err(io_error(to))?;
    Ok(Download {
        size: hashed.size,
        sha256: hashed
            .hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    })
}

/// Writes through to a file, hashing and counting what it writes.
struct Hashed {
    file: File,
    hasher: Sha256,
    size: u64,
}

impl Write for Hashed {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.file.write(buf)?;
        self.hasher.update(&buf[..written]);
        self.size += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> PublishError + '_ {
    move |source| PublishError::Io {
        path: path.to_owned(),
        source,
    }
}
