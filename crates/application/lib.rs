//! # Cyrano application
//!
//! - [`use_cases`]: one use case per user action; the entry points of the app.
//! - [`services`]: logic shared by use cases. These **may** depend on domain ports.
//! - [`factories`]: pick the service for a value known only at run time (the tool a model calls).
//! - [`request`] / [`response`]: what each use case or service takes and gives back
//!   (`…UseCaseRequest`, `…ServiceResponse`), one file each, by domain. Only when there is data:
//!   no input means `execute()`, and nothing to give back means `()`.
//!
//! Errors are domain exceptions (`cyrano_domain::exceptions`) that fall through with `?` as
//! `cyrano_shared::errors::DomainError`.
//!
//! Every folder is split by domain. Use cases (`…UseCase`) and services (`…Service`) expose
//! `new` + `execute` only, and each takes its own `…Deps`.
//! State the app keeps at run time lives behind domain ports with in-memory adapters.
//! Depends only on `cyrano-domain` and `cyrano-shared`. Never on `infrastructure`.

pub mod factories;
pub mod request;
pub mod response;
pub mod services;
pub mod use_cases;
