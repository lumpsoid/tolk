//! The search screen's state: the packs to search, what was typed and what it found. Searching
//! is quick enough to do as each letter is typed; opening the packs is not, so the controller
//! opens them on a thread and hands them in.

use tolk_lookup::{Hit, Lookup, MatchKind};
use tolk_pack::Pack;

use crate::api::search::{HitKind, SearchHit, SearchResults, SearchView};

/// How many results a search lists.
const LIMIT: usize = 50;

pub struct Search {
    packs: PackSet,
    query: String,
    results: SearchResults,
    /// Bumped by every reopening of the packs, so packs opened for an older one are dropped.
    generation: u64,
}

enum PackSet {
    /// Not opened yet.
    Opening,
    /// None installed: the screen points to the packs screen instead.
    None,
    Open(Lookup),
    Failed(String),
}

impl Search {
    pub fn new() -> Search {
        Search {
            packs: PackSet::Opening,
            query: String::new(),
            results: SearchResults::Opening,
            generation: 0,
        }
    }

    /// Starts reopening the packs, as one was installed or removed. Returns the generation to
    /// hand them in with. The packs open until then are still searched.
    pub fn reopen(&mut self) -> u64 {
        self.generation += 1;
        self.generation
    }

    /// Takes the packs opened for `generation` and searches them for the query. Returns whether
    /// the view changed.
    pub fn reopened(&mut self, generation: u64, packs: Result<Vec<Pack>, String>) -> bool {
        if generation != self.generation {
            return false;
        }
        self.packs = match packs {
            Ok(packs) if packs.is_empty() => PackSet::None,
            Ok(packs) => PackSet::Open(Lookup::new(packs)),
            Err(message) => PackSet::Failed(message),
        };
        self.results = self.search();
        true
    }

    /// Searches for `query`. Returns whether the view changed.
    pub fn submit(&mut self, query: String) -> bool {
        if query == self.query {
            return false;
        }
        self.query = query;
        self.results = self.search();
        true
    }

    pub fn view(&self) -> SearchView {
        SearchView {
            query: self.query.clone(),
            results: self.results.clone(),
        }
    }

    fn search(&self) -> SearchResults {
        let lookup = match &self.packs {
            PackSet::Opening => return SearchResults::Opening,
            PackSet::Failed(message) => {
                return SearchResults::Failed {
                    message: message.clone(),
                };
            }
            PackSet::None => return SearchResults::NoPacks,
            PackSet::Open(lookup) => lookup,
        };
        if self.query.trim().is_empty() {
            return SearchResults::Idle;
        }
        match lookup.search(&self.query, LIMIT) {
            Ok(hits) => SearchResults::Found {
                hits: hits.into_iter().map(item).collect(),
            },
            Err(error) => SearchResults::Failed {
                message: error.to_string(),
            },
        }
    }
}

/// A hit as the list shows it.
fn item(hit: Hit) -> SearchHit {
    SearchHit {
        entry: hit.entry.into(),
        pack: hit.pack,
        headword: hit.preview.headword,
        headword_language: hit.headword_language.into(),
        gloss_language: hit.gloss_language.into(),
        part_of_speech: hit.preview.part_of_speech,
        summary: hit.preview.summary,
        kind: match hit.kind {
            MatchKind::Exact => HitKind::Exact,
            MatchKind::Folded => HitKind::Folded,
            MatchKind::Form => HitKind::Form,
            MatchKind::Prefix => HitKind::Prefix,
            MatchKind::Fuzzy => HitKind::Fuzzy,
        },
    }
}
