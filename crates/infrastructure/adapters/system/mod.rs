//! Time, ids and the events the UI hears.

pub mod system_clock_adapter;
pub mod tauri_events_adapter;
pub mod uuid_ids_adapter;

pub use system_clock_adapter::*;
pub use tauri_events_adapter::*;
pub use uuid_ids_adapter::*;
