//! An entry as the entry screen shows it: read from its pack, with each headword it points to
//! looked up in the same pack, so the screen knows which links lead somewhere.

use tolk_pack::{Entry, EntryId, KeyKind, Pack, PackError, Relation};

use crate::api::entry::{
    EntryContent, EntryExample, EntryForm, EntryLink, EntryPronunciation, EntryRelation,
    EntrySense, EntrySource, EntryView, RelatedGroup,
};

/// The entry `id` of `pack`, links resolved.
pub fn show(pack: &Pack, id: EntryId) -> EntryContent {
    match read(pack, id) {
        Ok(Some(entry)) => EntryContent::Shown {
            entry: Box::new(entry),
        },
        Ok(None) => EntryContent::Missing,
        Err(error) => EntryContent::Failed {
            message: error.to_string(),
        },
    }
}

fn read(pack: &Pack, id: EntryId) -> Result<Option<EntryView>, PackError> {
    let Some(entry) = pack.entry(id)? else {
        return Ok(None);
    };
    let Entry {
        headword,
        part_of_speech,
        pronunciations,
        senses,
        forms,
        related,
        etymology,
    } = entry;
    let link = |headword: String| -> Result<EntryLink, PackError> {
        let entry = target(pack, id, &headword)?;
        Ok(EntryLink { headword, entry })
    };

    let senses = senses
        .into_iter()
        .map(|sense| {
            Ok(EntrySense {
                context: sense.context,
                gloss: sense.gloss,
                labels: sense.labels,
                examples: sense
                    .examples
                    .into_iter()
                    .map(|example| EntryExample {
                        text: example.text,
                        translation: example.translation,
                    })
                    .collect(),
                see: sense.see.map(link).transpose()?,
            })
        })
        .collect::<Result<_, PackError>>()?;

    let mut groups: Vec<RelatedGroup> = Vec::new();
    for related in related {
        let relation = match related.relation {
            Relation::Synonym => EntryRelation::Synonym,
            Relation::Antonym => EntryRelation::Antonym,
            Relation::Derived => EntryRelation::Derived,
            Relation::Other => EntryRelation::Other,
        };
        let link = link(related.headword)?;
        match groups.iter_mut().find(|group| group.relation == relation) {
            Some(group) => group.links.push(link),
            None => groups.push(RelatedGroup {
                relation,
                links: vec![link],
            }),
        }
    }

    let info = pack.info();
    Ok(Some(EntryView {
        pack: info.id.clone(),
        headword,
        part_of_speech,
        pronunciations: pronunciations
            .into_iter()
            .map(|pronunciation| EntryPronunciation {
                ipa: pronunciation.ipa,
                labels: pronunciation.labels,
            })
            .collect(),
        senses,
        forms: forms
            .into_iter()
            .map(|form| EntryForm {
                text: form.text,
                labels: form.labels,
            })
            .collect(),
        related: groups,
        etymology,
        source: EntrySource {
            title: info.title.clone(),
            source: info.source.clone(),
            source_version: info.source_version.clone(),
            license: info.license.clone(),
            attribution: info.attribution.clone(),
        },
    }))
}

/// The entry `headword` opens in `pack`: the first whose headword it is, other than `from`, the
/// entry it is linked from. A word that is both a noun and a verb opens the first of the two.
fn target(pack: &Pack, from: EntryId, headword: &str) -> Result<Option<i64>, PackError> {
    let key = tolk_keys::key(headword, &pack.info().headword_language);
    Ok(pack
        .entries_for(&key)?
        .into_iter()
        .find(|(id, kind)| *kind == KeyKind::Headword && *id != from)
        .map(|(id, _)| id.into()))
}
