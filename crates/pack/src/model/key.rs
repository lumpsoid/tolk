/// A search key leading to an entry: normalized text, as the importer made it and the lookup
/// makes it from what the user typed. The pack stores keys as given; it does not normalize.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Key {
    pub text: String,
    pub kind: KeyKind,
}

/// What the key was made from, so a lookup can rank the headword above a form of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyKind {
    Headword,
    Form,
}

impl KeyKind {
    pub(crate) fn to_column(self) -> i64 {
        match self {
            KeyKind::Headword => 0,
            KeyKind::Form => 1,
        }
    }

    pub(crate) fn from_column(value: i64) -> Option<KeyKind> {
        match value {
            0 => Some(KeyKind::Headword),
            1 => Some(KeyKind::Form),
            _ => None,
        }
    }
}
