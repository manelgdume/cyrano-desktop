//! Git.

pub mod git_client;
mod git_output_log;
mod git_status_parser;
#[cfg(test)]
mod test_repository;
mod url_credentials;

pub use git_client::*;
#[cfg(test)]
pub(crate) use test_repository::TestRepository;
pub(crate) use url_credentials::UrlCredentials;
