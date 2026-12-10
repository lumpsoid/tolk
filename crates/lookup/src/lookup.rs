use std::collections::HashSet;

use tolk_keys::key;
use tolk_pack::{EntryId, EntryPreview, KeyKind, Pack, PackError};
use unicode_normalization::UnicodeNormalization;

use crate::typos::Typos;
use crate::{Hit, MatchKind};

/// How many keys a typo away a search reads from one pack. More than a result list shows,
/// since they come in key order and are then ranked by distance.
const TYPO_KEYS: usize = 256;

/// How many prefix keys a search reads per result it wants. An entry is often reached by
/// several keys in a row (`собака`, `собаки`, `собакой`), and a result list cut short by them
/// would look like the pack had nothing more.
const PREFIX_KEYS_PER_ENTRY: usize = 4;

/// Every open pack, searched together.
pub struct Lookup {
    packs: Vec<Pack>,
    typos: Typos,
}

impl Lookup {
    pub fn new(packs: Vec<Pack>) -> Lookup {
        Lookup {
            packs,
            typos: Typos::new(),
        }
    }

    /// Up to `limit` entries matching `query` across every pack, best first: by [`MatchKind`],
    /// then in pack order, then in each pack's own order (key order for prefixes, the fewest
    /// typos first for typos). An entry shows once, with the best way it matched.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Hit>, PackError> {
        let mut hits = Vec::new();
        for pack in &self.packs {
            hits.extend(self.search_pack(pack, query, limit)?);
        }
        hits.sort_by_key(|hit| hit.kind);
        hits.truncate(limit);
        Ok(hits)
    }

    fn search_pack(&self, pack: &Pack, query: &str, limit: usize) -> Result<Vec<Hit>, PackError> {
        let key = key(query, &pack.info().headword_language);
        if key.is_empty() {
            return Ok(Vec::new());
        }
        let mut found = Found::default();
        for (id, kind) in pack.entries_for(&key)? {
            // A headword key is folded; whether it is also exact takes the headword itself.
            let kind = match kind {
                KeyKind::Headword if written_alike(query, &preview(pack, id)?.headword) => {
                    MatchKind::Exact
                }
                KeyKind::Headword => MatchKind::Folded,
                KeyKind::Form => MatchKind::Form,
            };
            found.add(id, kind);
        }
        // The key's own entries come headwords first, but an exact one goes before folded ones.
        found.entries.sort_by_key(|(_, kind)| *kind);
        // Later kinds rank below `limit` earlier ones and would be cut: skip reading them.
        if found.len() < limit {
            for (id, _) in pack.entries_with_prefix(&key, limit * PREFIX_KEYS_PER_ENTRY)? {
                found.add(id, MatchKind::Prefix);
            }
        }
        if found.len() < limit
            && let Some(near) = self.typos.near(&key)
        {
            let mut keys: Vec<(u8, String)> = pack
                .keys_matching(&near, TYPO_KEYS)
                .into_iter()
                .map(|typo| (near.typos(&typo), typo))
                .filter(|(distance, _)| *distance > 0)
                .collect();
            keys.sort();
            for (_, typo) in keys {
                for (id, _) in pack.entries_for(&typo)? {
                    found.add(id, MatchKind::Fuzzy);
                }
            }
        }

        let info = pack.info();
        found
            .entries
            .into_iter()
            .take(limit)
            .map(|(entry, kind)| {
                Ok(Hit {
                    pack: info.id.clone(),
                    headword_language: info.headword_language.clone(),
                    gloss_language: info.gloss_language.clone(),
                    entry,
                    preview: preview(pack, entry)?,
                    kind,
                })
            })
            .collect()
    }
}

/// The preview of an entry a key led to, which must be there.
fn preview(pack: &Pack, entry: EntryId) -> Result<EntryPreview, PackError> {
    pack.preview(entry)?
        .ok_or_else(|| PackError::Corrupt(format!("a key leads to no entry ({entry:?})")))
}

/// The entries one pack's search found, each once, in the order first found.
#[derive(Default)]
struct Found {
    entries: Vec<(EntryId, MatchKind)>,
    seen: HashSet<EntryId>,
}

impl Found {
    /// Adds `entry` unless it was found before, by a better way, as searches go best first.
    fn add(&mut self, entry: EntryId, kind: MatchKind) {
        if self.seen.insert(entry) {
            self.entries.push((entry, kind));
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Whether `query` is `headword` as written, but for the stress marks headwords carry and
/// nobody types (`собака`, `соба́ка`).
fn written_alike(query: &str, headword: &str) -> bool {
    const STRESS: [char; 2] = ['\u{301}', '\u{300}'];
    let unstressed = |text: &str| {
        text.nfd()
            .filter(|c| !STRESS.contains(c))
            .collect::<String>()
    };
    unstressed(query.trim()) == unstressed(headword)
}
