use fst::Automaton;
use levenshtein_automata::{DFA, Distance, LevenshteinAutomatonBuilder, SINK_STATE};

/// Which keys a typo away from a query to look for. A short query allows no typo, since one
/// edit to it reaches too many unrelated words; a longer one allows one, a long one two. The
/// first letter allows none: people rarely get it wrong, and a typo there would have the
/// search walk nearly every key in the pack (1.4 ms rather than tens of microseconds on the
/// Russian one, which is mostly noise like `абака` for `сабака`).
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

    /// The keys near `key`, or none when `key` is too short to allow a typo.
    pub(crate) fn near(&self, key: &str) -> Option<Near> {
        let first = key.chars().next()?;
        let length = key.chars().count();
        let builder = if length <= NO_TYPO_UP_TO {
            return None;
        } else if length <= ONE_TYPO_UP_TO {
            &self.one
        } else {
            &self.two
        };
        Some(Near {
            dfa: builder.build_dfa(key),
            first: first.to_string().into_bytes(),
        })
    }
}

/// An automaton for the keys a few typos from a query that start with its first letter.
pub(crate) struct Near {
    dfa: DFA,
    first: Vec<u8>,
}

impl Near {
    /// How many typos `key` is from the query, for a key this automaton matched.
    pub(crate) fn typos(&self, key: &str) -> u8 {
        self.dfa.eval(key).to_u8()
    }
}

impl Automaton for &Near {
    /// How many bytes were read, and the Levenshtein state.
    type State = (usize, u32);

    fn start(&self) -> (usize, u32) {
        (0, self.dfa.initial_state())
    }

    fn is_match(&self, &(read, state): &(usize, u32)) -> bool {
        read >= self.first.len() && matches!(self.dfa.distance(state), Distance::Exact(_))
    }

    fn can_match(&self, &(_, state): &(usize, u32)) -> bool {
        state != SINK_STATE
    }

    fn accept(&self, &(read, state): &(usize, u32), byte: u8) -> (usize, u32) {
        if self.first.get(read).is_some_and(|&first| first != byte) {
            return (read, SINK_STATE);
        }
        (read + 1, self.dfa.transition(state, byte))
    }
}
