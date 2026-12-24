//! # Cyrano domain
//!
//! - [`entities`]: entities and the records the domain works with, one per file.
//! - [`value_objects`]: every other value, one per file with its `impl`: statuses, kinds,
//!   model refs, message blocks, domain events…
//! - [`repositories`]: persistence ports, one per entity.
//! - [`ports`]: one trait per external action (git, files, LLMs, run-time state…).
//! - [`services`]: pure core logic over entities. **Must not import `ports` or `repositories`**.
//! - [`request`] / [`response`]: what each `…Service` takes (`…ServiceRequest`) and gives back
//!   (`…ServiceResponse`), one file each, by domain; only when there is data.
//! - [`exceptions`]: domain exceptions, one enum per domain; each converts into the root
//!   `cyrano_shared::errors::DomainError`.
//!
//! Every folder is split by domain. This crate performs no IO and depends only on
//! `cyrano-shared`.

pub mod entities;
pub mod exceptions;
pub mod ports;
pub mod repositories;
pub mod request;
pub mod response;
pub mod services;
pub mod value_objects;
