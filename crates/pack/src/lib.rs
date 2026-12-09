//! Tolk's dictionary format. A pack is one SQLite file holding one dictionary in one direction:
//! its [`PackInfo`], its entries and the search keys that lead to them. [`PackWriter`] makes
//! one, [`Pack`] reads it.

mod error;
pub mod model;
mod pack;
mod schema;
mod writer;

pub use error::PackError;
pub use model::{
    Catalog, CatalogPack, Entry, EntryId, EntryPreview, Example, Form, InvalidLanguage, Key,
    KeyKind, Language, PackInfo, Pronunciation, Related, Relation, Sense,
};
pub use pack::Pack;
pub use schema::FORMAT_VERSION;
pub use writer::PackWriter;
