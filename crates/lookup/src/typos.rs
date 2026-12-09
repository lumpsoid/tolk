use levenshtein_automata::{DFA, LevenshteinAutomatonBuilder};

/// Which keys a typo away from a query to look for. A short query allows no typo, since one
/// edit to it reaches too many unrelated words; a longer one allows one, a long one two.
pub(crate) struct Typos {
    one: LevenshteinAutomatonBuilder,
    two: LevenshteinAutomatonBuilder,
}

/// Up to this many characters, a query allows no typo.
const NO_TYPO_UP_TO: usize = 3;
/// Up to this many characters, a query allows one typo; past it, two.
const ONE_TYPO_UP_TO: usize = 7;

impl Typos {
    /// Building the automaton builders is the slow part, so it happens once, not per query.
    pub(crate) fn new() -> Typos {
        // Swapping two neighbouring letters is one typo, as it is one slip of the fingers.
        Typos {
            one: LevenshteinAutomatonBuilder::new(1, true),
            two: LevenshteinAutomatonBuilder::new(2, true),
        }
    }

    /// The automaton for keys near `key`, or none when `key` is too short to allow a typo.
    pub(crate) fn near(&self, key: &str) -> Option<DFA> {
        let length = key.chars().count();
        if length <= NO_TYPO_UP_TO {
            None
        } else if length <= ONE_TYPO_UP_TO {
            Some(self.one.build_dfa(key))
        } else {
            Some(self.two.build_dfa(key))
        }
    }
}
