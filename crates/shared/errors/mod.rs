//! The root error, and what is done with one that must not stop the rest.

pub mod domain_error;
pub mod error_kind;
pub mod or_log;

pub use domain_error::*;
pub use error_kind::*;
pub use or_log::*;
