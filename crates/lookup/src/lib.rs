//! The lookup engine: what the user typed, ranked against every open pack. Fast enough to run
//! inline in a sync bridge call while the user types.

mod lookup;
pub mod model;
mod typos;

pub use lookup::Lookup;
pub use model::{Hit, MatchKind};
