//! SQLite: the pool and how values are stored.

pub mod sqlite_client;
mod sqlite_value;

pub use sqlite_client::*;
pub(crate) use sqlite_value::SqliteValue;
