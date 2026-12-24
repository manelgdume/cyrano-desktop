//! JSON somebody else writes (provider APIs, MCP servers, CLIs), read into types without ever
//! failing.

pub mod lenient;
pub mod lenient_list;

pub use lenient::*;
pub use lenient_list::*;
