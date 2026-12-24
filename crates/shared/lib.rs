//! # Cyrano shared
//!
//! The base layer every other layer depends on. It knows no domain.
//!
//! - [`errors`]: the root [`errors::DomainError`] every domain exception converts into, so
//!   errors fall through the layers with `?`; and [`errors::OrLog`], for a failure that must not
//!   stop the rest.
//! - [`ids`]: strongly typed identifiers.
//! - `json` (feature `json`): foreign JSON read into types without failing, for the adapters.
//! - `sse` (feature `sse`): a server-sent-events reader for the HTTP adapters.

pub mod errors;
pub mod ids;
#[cfg(feature = "json")]
pub mod json;
#[cfg(feature = "sse")]
pub mod sse;
