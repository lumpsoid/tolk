//! The entry screen's controller: one entry of one pack, as the search screen found it. The pack
//! is opened, the entry read and its links resolved once, when the screen opens; the view never
//! changes after.

use flutter_rust_bridge::frb;

use crate::api::packs::{PacksInner, library};
use crate::entry::show;

/// What the entry screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryContent {
    Shown {
        entry: Box<EntryView>,
    },
    /// The pack or the entry is not there any more: removed or replaced since it was found.
    Missing,
    Failed {
        message: String,
    },
}

/// One entry, as the screen lays it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryView {
    /// As written for reading, stress marks and all (`соба́ка`).
    pub headword: String,
    pub part_of_speech: Option<String>,
    pub pronunciations: Vec<EntryPronunciation>,
    pub senses: Vec<EntrySense>,
    /// Inflected and alternative forms, in the source's order.
    pub forms: Vec<EntryForm>,
    /// Related headwords, one group per relation, in the order the relations first appear.
    pub related: Vec<RelatedGroup>,
    pub etymology: Option<String>,
    /// Where the entry comes from: shown with it, as its license requires.
    pub source: EntrySource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryPronunciation {
    /// IPA, with the source's brackets (`[sɐˈbakə]`).
    pub ipa: String,
    /// Where it is said so (`UK`, `US`).
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntrySense {
    /// What the gloss is under, shown above it.
    pub context: Option<String>,
    pub gloss: String,
    /// Usage and grammar labels (`colloquial`, `transitive`).
    pub labels: Vec<String>,
    pub examples: Vec<EntryExample>,
    /// The headword this sense is a form or spelling of.
    pub see: Option<EntryLink>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryExample {
    pub text: String,
    pub translation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryForm {
    /// As written for reading (`соба́ки`).
    pub text: String,
    /// What makes it this form (`genitive`, `singular`).
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedGroup {
    pub relation: EntryRelation,
    pub links: Vec<EntryLink>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryRelation {
    Synonym,
    Antonym,
    Derived,
    /// Related in a way the source does not name more closely.
    Other,
}

/// Another headword the entry points to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryLink {
    pub headword: String,
    /// The entry it opens, in the same pack, or `None` when the pack has no such headword.
    pub entry: Option<i64>,
}

/// The pack an entry comes from, and the attribution its data's license asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntrySource {
    /// The pack's title (`Russian-English`).
    pub title: String,
    /// Where the data came from, and its version (`kaikki.org, English Wiktionary`, `2026-10-30`).
    pub source: String,
    pub source_version: String,
    pub license: String,
    pub attribution: String,
}

/// One entry screen. Created when the screen opens; holds only what it shows.
#[frb(opaque)]
pub struct EntryController {
    content: EntryContent,
}

impl EntryController {
    /// Reads `entry` of the pack `pack`, as a search hit gave them. Fails when the library is not
    /// open.
    #[frb(sync)]
    pub fn new(pack: String, entry: i64) -> Result<EntryController, String> {
        Ok(EntryController::over(&*library()?, &pack, entry))
    }

    #[frb(ignore)]
    fn over(library: &PacksInner, pack: &str, entry: i64) -> EntryController {
        let content = match library.open_pack(pack) {
            Ok(Some(pack)) => show(&pack, entry.into()),
            Ok(None) => EntryContent::Missing,
            Err(message) => EntryContent::Failed { message },
        };
        EntryController { content }
    }

    #[frb(sync)]
    pub fn view(&self) -> EntryContent {
        self.content.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use tempfile::TempDir;
    use tolk_library::Library;
    use tolk_pack::{
        Entry, Example, Form, Key, KeyKind, Language, PackInfo, PackWriter, Pronunciation, Related,
        Relation, Sense,
    };

    use super::{
        EntryContent, EntryController, EntryExample, EntryForm, EntryLink, EntryPronunciation,
        EntryRelation, EntrySense, EntrySource, EntryView, RelatedGroup,
    };
    use crate::api::packs::PacksInner;
    use crate::network::{Body, Network};

    /// Tests return `Result` rather than unwrap, which the crate's lints deny.
    type TestResult = Result<(), Box<dyn Error>>;

    /// The entry screen never downloads.
    struct NoNetwork;

    impl Network for NoNetwork {
        fn get(&self, url: &str) -> Result<Body, String> {
            Err(format!("offline: {url}"))
        }
    }

    fn sense(gloss: &str) -> Sense {
        Sense {
            context: None,
            gloss: gloss.to_owned(),
            labels: vec![],
            examples: vec![],
            see: None,
        }
    }

    fn entry(headword: &str, senses: Vec<Sense>) -> Entry {
        Entry {
            headword: headword.to_owned(),
            part_of_speech: Some("noun".to_owned()),
            pronunciations: vec![],
            senses,
            forms: vec![],
            related: vec![],
            etymology: None,
        }
    }

    fn related(relation: Relation, headword: &str) -> Related {
        Related {
            relation,
            headword: headword.to_owned(),
        }
    }

    /// Writes the pack `ru-en` into `dir`: собака in full, a form of it pointing back to it, and
    /// пёс. Returns the entry ids of собака and собаки.
    fn russian(dir: &Path) -> Result<(i64, i64), Box<dyn Error>> {
        let info = PackInfo {
            id: "ru-en".to_owned(),
            title: "Russian-English".to_owned(),
            headword_language: Language::parse("ru")?,
            gloss_language: Language::parse("en")?,
            source: "kaikki.org, English Wiktionary".to_owned(),
            source_version: "2026-12-01".to_owned(),
            license: "CC BY-SA 4.0".to_owned(),
            attribution: "Wiktionary contributors".to_owned(),
        };
        let sobaka = Entry {
            pronunciations: vec![Pronunciation {
                ipa: "[sɐˈbakə]".to_owned(),
                labels: vec![],
            }],
            senses: vec![
                Sense {
                    examples: vec![Example {
                        text: "Соба́ка ла́ет.".to_owned(),
                        translation: Some("The dog barks.".to_owned()),
                    }],
                    ..sense("dog")
                },
                Sense {
                    context: Some("figuratively".to_owned()),
                    labels: vec!["colloquial".to_owned()],
                    ..sense("cur")
                },
            ],
            forms: vec![Form {
                text: "соба́ки".to_owned(),
                labels: vec!["genitive".to_owned(), "singular".to_owned()],
            }],
            related: vec![
                related(Relation::Synonym, "пёс"),
                related(Relation::Derived, "соба́чка"),
                related(Relation::Synonym, "псина"),
            ],
            etymology: Some("From Old East Slavic.".to_owned()),
            ..entry("соба́ка", vec![])
        };
        let sobaki = entry(
            "соба́ки",
            vec![Sense {
                context: Some("inflection of соба́ка".to_owned()),
                see: Some("соба́ка".to_owned()),
                ..sense("genitive singular")
            }],
        );
        let mut writer = PackWriter::create(&dir.join("ru-en.pack"), &info)?;
        let mut add = |entry: &Entry| {
            let key = Key {
                text: tolk_keys::key(&entry.headword, &info.headword_language),
                kind: KeyKind::Headword,
            };
            writer.add(entry, &[key]).map(i64::from)
        };
        let ids = (add(&sobaka)?, add(&sobaki)?);
        add(&entry("пёс", vec![sense("dog")]))?;
        writer.finish()?;
        Ok(ids)
    }

    fn controller(dir: &Path, pack: &str, entry: i64) -> Result<EntryContent, Box<dyn Error>> {
        let library = PacksInner::new(Library::open(dir)?, Arc::new(NoNetwork))?;
        Ok(EntryController::over(&library, pack, entry).view())
    }

    fn link(headword: &str, entry: Option<i64>) -> EntryLink {
        EntryLink {
            headword: headword.to_owned(),
            entry,
        }
    }

    #[test]
    fn an_entry_shows_all_it_holds_and_where_it_comes_from() -> TestResult {
        let dir = TempDir::new()?;
        let (sobaka, _) = russian(dir.path())?;
        let EntryContent::Shown { entry } = controller(dir.path(), "ru-en", sobaka)? else {
            return Err("not shown".into());
        };
        let pes = match &entry.related[0].links[0].entry {
            Some(id) => *id,
            None => return Err("пёс not resolved".into()),
        };
        assert_eq!(
            *entry,
            EntryView {
                headword: "соба́ка".to_owned(),
                part_of_speech: Some("noun".to_owned()),
                pronunciations: vec![EntryPronunciation {
                    ipa: "[sɐˈbakə]".to_owned(),
                    labels: vec![],
                }],
                senses: vec![
                    EntrySense {
                        context: None,
                        gloss: "dog".to_owned(),
                        labels: vec![],
                        examples: vec![EntryExample {
                            text: "Соба́ка ла́ет.".to_owned(),
                            translation: Some("The dog barks.".to_owned()),
                        }],
                        see: None,
                    },
                    EntrySense {
                        context: Some("figuratively".to_owned()),
                        gloss: "cur".to_owned(),
                        labels: vec!["colloquial".to_owned()],
                        examples: vec![],
                        see: None,
                    },
                ],
                forms: vec![EntryForm {
                    text: "соба́ки".to_owned(),
                    labels: vec!["genitive".to_owned(), "singular".to_owned()],
                }],
                related: vec![
                    RelatedGroup {
                        relation: EntryRelation::Synonym,
                        links: vec![link("пёс", Some(pes)), link("псина", None)],
                    },
                    RelatedGroup {
                        relation: EntryRelation::Derived,
                        links: vec![link("соба́чка", None)],
                    },
                ],
                etymology: Some("From Old East Slavic.".to_owned()),
                source: EntrySource {
                    title: "Russian-English".to_owned(),
                    source: "kaikki.org, English Wiktionary".to_owned(),
                    source_version: "2026-12-01".to_owned(),
                    license: "CC BY-SA 4.0".to_owned(),
                    attribution: "Wiktionary contributors".to_owned(),
                },
            }
        );
        Ok(())
    }

    #[test]
    fn a_form_links_to_its_headword() -> TestResult {
        let dir = TempDir::new()?;
        let (sobaka, sobaki) = russian(dir.path())?;
        let EntryContent::Shown { entry } = controller(dir.path(), "ru-en", sobaki)? else {
            return Err("not shown".into());
        };
        assert_eq!(entry.senses[0].see, Some(link("соба́ка", Some(sobaka))));
        Ok(())
    }

    #[test]
    fn an_entry_or_pack_that_is_gone_is_missing() -> TestResult {
        let dir = TempDir::new()?;
        russian(dir.path())?;
        assert_eq!(
            controller(dir.path(), "ru-en", 1000)?,
            EntryContent::Missing
        );
        assert_eq!(controller(dir.path(), "sh-en", 1)?, EntryContent::Missing);
        Ok(())
    }

    #[test]
    fn a_pack_the_app_cannot_open_fails() -> TestResult {
        let dir = TempDir::new()?;
        fs::write(dir.path().join("ru-en.pack"), b"not a pack")?;
        assert!(matches!(
            controller(dir.path(), "ru-en", 1)?,
            EntryContent::Failed { .. }
        ));
        Ok(())
    }
}
