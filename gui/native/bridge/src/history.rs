//! Remembering an opened entry, and finding it again from the history: by the id it had, while
//! the pack is the build it was opened in, else by its headword and part of speech.

use tolk_history::Visit;
use tolk_pack::{EntryId, EntryPreview, KeyKind, Pack, PackError};

/// The entry `id` of `pack` as the history keeps it, or `None` when the pack has no such entry.
pub fn visit(pack: &Pack, id: EntryId) -> Result<Option<Visit>, PackError> {
    let Some(preview) = pack.preview(id)? else {
        return Ok(None);
    };
    let info = pack.info();
    Ok(Some(Visit {
        pack: info.id.clone(),
        entry: id.into(),
        headword: preview.headword,
        part_of_speech: preview.part_of_speech,
        summary: preview.summary,
        headword_language: info.headword_language.code().to_owned(),
        gloss_language: info.gloss_language.code().to_owned(),
    }))
}

/// The entry of `pack` that `visit` opened: the one it names while that is still the same
/// headword and part of speech, else the first entry that is. `None` when the pack, rebuilt,
/// has it no more.
pub fn find(pack: &Pack, visit: &Visit) -> Result<Option<EntryId>, PackError> {
    let same = |preview: Option<EntryPreview>| {
        preview.is_some_and(|preview| {
            preview.headword == visit.headword && preview.part_of_speech == visit.part_of_speech
        })
    };
    if same(pack.preview(visit.entry.into())?) {
        return Ok(Some(visit.entry.into()));
    }
    let key = tolk_keys::key(&visit.headword, &pack.info().headword_language);
    for (id, kind) in pack.entries_for(&key)? {
        if kind == KeyKind::Headword && same(pack.preview(id)?) {
            return Ok(Some(id));
        }
    }
    Ok(None)
}
