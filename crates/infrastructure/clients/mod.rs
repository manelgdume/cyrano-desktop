//! What talks to each technology (SQLite, git, HTTP…). A client knows nothing about ports: it
//! runs what it is told and turns failures into the errors of the domain, in one place.

pub mod git;
pub mod github;
pub mod llm;
pub mod mcp;
pub mod mcp_registry;
pub mod models_dev;
pub mod process;
pub mod sqlite;
#[cfg(test)]
mod test_server;

#[cfg(test)]
pub(crate) use test_server::TestServer;
