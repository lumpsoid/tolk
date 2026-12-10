//! The history of opened entries, in one SQLite file on the device.

mod error;
mod history;
pub mod model;
mod schema;

pub use error::HistoryError;
pub use history::History;
pub use model::{Visit, Visited};
