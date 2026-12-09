//! Importers: each reads one source's dump and writes its entries into a pack, mapped into
//! Tolk's model. The model does not bend to a source; an importer drops what the model cannot
//! show.

pub mod kaikki;
pub mod publish;
