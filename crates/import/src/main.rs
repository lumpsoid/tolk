use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use tolk_import::kaikki;
use tolk_pack::{Language, PackInfo, PackWriter};

#[derive(Parser)]
#[command(about = "Turns a dictionary source's dump into a Tolk pack")]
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
            let info = PackInfo {
                id,
                title,
                headword_language: language.clone(),
                gloss_language: Language::parse("en")?,
                source: "kaikki.org, English Wiktionary".to_owned(),
                source_version,
                license: "CC BY-SA 4.0 and GFDL".to_owned(),
                attribution: "Wiktionary contributors (https://en.wiktionary.org), extracted by \
                              Wiktextract (https://kaikki.org)"
                    .to_owned(),
            };
            let mut writer = PackWriter::create(&output, &info)?;
            let input = BufReader::new(File::open(&input)?);
            let imported = kaikki::import(input, &language, &mut writer)?;
            writer.finish()?;
            eprintln!("{} entries, {} skipped", imported.entries, imported.skipped);
            Ok(())
        }
    }
}
