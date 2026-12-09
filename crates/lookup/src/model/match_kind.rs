/// How an entry matched the query, best first: results are ranked in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MatchKind {
    /// The headword, written as typed; only stress marks may differ (`собака`: `соба́ка`).
    Exact,
    /// The headword, once case, diacritics and script are folded (`bill`: `Bill`).
    Folded,
    /// A form of the headword (`собаки`: `соба́ка`).
    Form,
    /// A headword or form that starts with the query.
    Prefix,
    /// A headword or form a typo or two away from the query.
    Fuzzy,
}
