use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};
use tolk_pack::{CatalogPack, Pack, PackError, PackInfo};

use crate::{InstallError, Installed};

/// A pack's file is `<id>.pack`.
const EXTENSION: &str = "pack";

/// An install writes to a hidden `.<random>.part` file, renamed to the pack's once checked.
const PART_PREFIX: &str = ".";
const PART_SUFFIX: &str = ".part";

/// The packs on the device: one directory, one `<id>.pack` per pack. A pack is replaced whole,
/// by a rename, so a reader never sees half of one.
#[derive(Debug)]
pub struct Library {
    dir: PathBuf,
}

impl Library {
    /// The library in `dir`, made if missing. Deletes what installs cut short by the app's exit
    /// left behind, so open it before any install starts.
    pub fn open(dir: &Path) -> io::Result<Library> {
        fs::create_dir_all(dir)?;
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with(PART_PREFIX) && name.ends_with(PART_SUFFIX) {
                fs::remove_file(entry.path())?;
            }
        }
        Ok(Library {
            dir: dir.to_owned(),
        })
    }

    /// Every pack in the library, in id order.
    pub fn installed(&self) -> io::Result<Vec<Installed>> {
        Ok(self
            .files()?
            .into_iter()
            .map(|(id, path)| match Pack::read_info(&path) {
                Ok(info) => Installed::Readable(info),
                Err(error) => Installed::Unreadable {
                    id,
                    reason: error.to_string(),
                },
            })
            .collect())
    }

    /// Every pack in the library this app can open, opened for searching, in id order. The
    /// others are left out: [`Library::installed`] says why each cannot be opened.
    pub fn open_packs(&self) -> io::Result<Vec<Pack>> {
        Ok(self
            .files()?
            .into_iter()
            .filter_map(|(_, path)| Pack::open(&path).ok())
            .collect())
    }

    /// The pack `id`, opened for reading, or `None` when the library has no such pack.
    pub fn open_pack(&self, id: &str) -> Result<Option<Pack>, PackError> {
        let path = self.path(id);
        if !is_valid_id(id) || !path.exists() {
            return Ok(None);
        }
        Pack::open(&path).map(Some)
    }

    /// Installs `offer` from `download`, the compressed pack its catalog entry describes,
    /// replacing any pack with its id. The download must match the entry's size and SHA-256 and
    /// open as that pack before it takes the pack's place, so a failed or cancelled install leaves
    /// the library as it was. Calls `progress` with the bytes read so far, and stops once `cancel`
    /// is set.
    pub fn install(
        &self,
        offer: &CatalogPack,
        download: impl Read,
        cancel: &AtomicBool,
        progress: impl FnMut(u64),
    ) -> Result<PackInfo, InstallError> {
        let id = &offer.info.id;
        if !is_valid_id(id) {
            return Err(InstallError::InvalidId(id.clone()));
        }
        let mut part = tempfile::Builder::new()
            .prefix(PART_PREFIX)
            .suffix(PART_SUFFIX)
            .tempfile_in(&self.dir)?;
        let mut source = Checked {
            download,
            expected: offer.size,
            read: 0,
            hasher: Sha256::new(),
            failed: false,
            cancel,
            progress,
        };
        let unpacked = unpack(&mut source, part.as_file_mut(), offer.unpacked_size);
        if cancel.load(Ordering::Relaxed) {
            return Err(InstallError::Cancelled);
        }
        let unpacked = match unpacked {
            Err(error) if source.failed => return Err(error.into()),
            unpacked => unpacked,
        };
        // The decoder stops at the end of the frame: read the rest, so the check covers all of it.
        io::copy(&mut source, &mut io::sink())?;
        if source.read != offer.size || hex(source.hasher.finalize().as_slice()) != offer.sha256 {
            return Err(InstallError::Mismatch);
        }
        if unpacked? != offer.unpacked_size {
            return Err(InstallError::Mismatch);
        }
        part.as_file().sync_all()?;
        let info = Pack::open(part.path())?.info().clone();
        if info.id != *id {
            return Err(InstallError::WrongPack {
                expected: id.clone(),
                found: info.id,
            });
        }
        part.persist(self.path(id)).map_err(|error| error.error)?;
        Ok(info)
    }

    /// Removes the pack `id`. Removing a pack that is not there does nothing.
    pub fn remove(&self, id: &str) -> io::Result<()> {
        if !is_valid_id(id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("not a pack id: {id:?}"),
            ));
        }
        match fs::remove_file(self.path(id)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            removed => removed,
        }
    }

    /// The id and path of every pack file in the library, in id order.
    fn files(&self) -> io::Result<Vec<(String, PathBuf)>> {
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let path = entry?.path();
            if path
                .extension()
                .is_none_or(|extension| extension != EXTENSION)
            {
                continue;
            }
            let Some(id) = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .filter(|id| is_valid_id(id))
            else {
                continue;
            };
            files.push((id.to_owned(), path));
        }
        files.sort();
        Ok(files)
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.{EXTENSION}"))
    }
}

/// Lower-case ASCII letters, digits and dashes: safe as a file name everywhere.
fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Decompresses `source` into `to`, writing at most one byte more than `expected`: enough to
/// tell a pack that is too large without filling the disk. Returns the bytes written.
fn unpack(source: impl Read, to: &mut File, expected: u64) -> io::Result<u64> {
    let decoder = zstd::stream::read::Decoder::new(source)?;
    io::copy(&mut decoder.take(expected.saturating_add(1)), to)
}

/// Reads a download, hashing and counting it as it goes. Reads at most one byte more than
/// expected, and fails once cancelled.
struct Checked<'a, R, P> {
    download: R,
    expected: u64,
    read: u64,
    hasher: Sha256,
    /// The download itself failed, as opposed to what was read from it.
    failed: bool,
    cancel: &'a AtomicBool,
    progress: P,
}

impl<R: Read, P: FnMut(u64)> Read for Checked<'_, R, P> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(io::Error::other("cancelled"));
        }
        let left = self.expected.saturating_add(1) - self.read;
        let room = buf.len().min(usize::try_from(left).unwrap_or(usize::MAX));
        let n = match self.download.read(&mut buf[..room]) {
            Ok(n) => n,
            Err(error) => {
                self.failed = error.kind() != io::ErrorKind::Interrupted;
                return Err(error);
            }
        };
        self.hasher.update(&buf[..n]);
        self.read += n as u64;
        (self.progress)(self.read);
        Ok(n)
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
