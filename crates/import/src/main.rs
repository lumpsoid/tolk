use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use tolk_import::kaikki::{self, ImportError, Imported};
use tolk_import::publish;
use tolk_pack::{Language, PackInfo, PackWriter};

#[derive(Parser)]
#[command(about = "Turns a dictionary source's dump into a Tolk pack, and packs into a release")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// A kaikki.org extract of one language section of English Wiktionary: glosses in English.
    Kaikki {
        /// The extract, JSON lines.
        #[arg(long)]
        input: PathBuf,
        /// The pack to write; must not exist.
        #[arg(long)]
        output: PathBuf,
        /// The section's language code, as kaikki writes it (`en`, `ru`, `sh`).
        #[arg(long)]
        language: String,
        /// The pack's stable id (`kaikki-ru-en`).
        #[arg(long)]
        id: String,
        #[arg(long)]
        title: String,
        /// The extract's date (`2026-10-30`).
        #[arg(long)]
        source_version: String,
    },
    /// English Wiktionary's translation tables into one language, from kaikki.org's English
    /// extract: English headwords glossed in that language.
    KaikkiTranslations {
        /// The English extract, JSON lines.
        #[arg(long)]
        input: PathBuf,
        /// The pack to write; must not exist.
        #[arg(long)]
        output: PathBuf,
        /// The language translated into, as kaikki writes it (`ru`, `sh`).
        #[arg(long)]
        target: String,
        /// The pack's stable id (`kaikki-en-ru`).
        #[arg(long)]
        id: String,
        #[arg(long)]
        title: String,
        /// The extract's date (`2026-10-30`).
        #[arg(long)]
        source_version: String,
    },
    /// Compresses finished packs for download, each as `<id>.pack.zst`, and writes the
    /// `catalog.json` that lists them.
    Publish {
        /// The directory to write them into; created if missing, but none of its files may exist.
        #[arg(long)]
        output: PathBuf,
        /// Where the files will be downloaded from (a release's download URL).
        #[arg(long)]
        base_url: String,
        /// The packs, as `tolk-import kaikki` and `kaikki-translations` wrote them.
        #[arg(required = true)]
        packs: Vec<PathBuf>,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("tolk-import: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Command::Kaikki {
            input,
            output,
            language,
            id,
            title,
            source_version,
        } => {
            let language = Language::parse(&language)?;
            let info = kaikki_info(
                id,
                title,
                language.clone(),
                Language::parse("en")?,
                source_version,
            );
            report(write(&output, &info, |writer| {
                kaikki::import(open(&input)?, &language, writer)
            })?);
        }
        Command::KaikkiTranslations {
            input,
            output,
            target,
            id,
            title,
            source_version,
        } => {
            let target = Language::parse(&target)?;
            let info = kaikki_info(
                id,
                title,
                Language::parse("en")?,
                target.clone(),
                source_version,
            );
            report(write(&output, &info, |writer| {
                kaikki::import_translations(open(&input)?, &target, writer)
            })?);
        }
        Command::Publish {
            output,
            base_url,
            packs,
        } => {
            for pack in publish::publish(&packs, &base_url, &output)?.packs {
                eprintln!(
                    "{}: {} bytes, {} to download",
                    pack.info.id, pack.unpacked_size, pack.size
                );
            }
        }
    }
    Ok(())
}

fn report(imported: Imported) {
    eprintln!("{} entries, {} skipped", imported.entries, imported.skipped);
}

fn kaikki_info(
    id: String,
    title: String,
    headword_language: Language,
    gloss_language: Language,
    source_version: String,
) -> PackInfo {
    PackInfo {
        id,
        title,
        headword_language,
        gloss_language,
        source: "kaikki.org, English Wiktionary".to_owned(),
        source_version,
        license: "CC BY-SA 4.0 and GFDL".to_owned(),
        attribution: "Wiktionary contributors (https://en.wiktionary.org), extracted by \
                      Wiktextract (https://kaikki.org)"
            .to_owned(),
    }
}

fn open(path: &Path) -> Result<BufReader<File>, ImportError> {
    File::open(path)
        .map(BufReader::new)
        .map_err(|source| ImportError::Read { line: 0, source })
}

/// Writes the pack at `output` with `import`, and finishes it.
fn write(
    output: &Path,
    info: &PackInfo,
    import: impl FnOnce(&mut PackWriter) -> Result<Imported, ImportError>,
) -> Result<Imported, Box<dyn std::error::Error>> {
    let mut writer = PackWriter::create(output, info)?;
    let imported = import(&mut writer)?;
    writer.finish()?;
    Ok(imported)
}
