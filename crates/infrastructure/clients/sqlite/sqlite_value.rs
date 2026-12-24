//! How values without a type in SQLite are stored: ids as text, times as unix milliseconds,
//! closed sets by name and everything with parts as JSON.

use cyrano_domain::exceptions::{StorageError, StorageResult};
use serde::de::DeserializeOwned;
use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

pub(crate) struct SqliteValue;

impl SqliteValue {
    pub(crate) fn from_time(time: OffsetDateTime) -> i64 {
        (time.unix_timestamp_nanos() / 1_000_000) as i64
    }

    pub(crate) fn to_time(millis: i64) -> StorageResult<OffsetDateTime> {
        OffsetDateTime::from_unix_timestamp_nanos(i128::from(millis) * 1_000_000)
            .map_err(StorageError::unavailable)
    }

    pub(crate) fn to_id(text: &str) -> StorageResult<Uuid> {
        Uuid::parse_str(text).map_err(StorageError::unavailable)
    }

    pub(crate) fn from_parts<T: Serialize>(value: &T) -> StorageResult<String> {
        serde_json::to_string(value).map_err(StorageError::unavailable)
    }

    pub(crate) fn to_parts<T: DeserializeOwned>(text: &str) -> StorageResult<T> {
        serde_json::from_str(text).map_err(StorageError::unavailable)
    }

    /// The value of a closed set (`what`: "session status"…) that has this name.
    pub(crate) fn to_named<T>(what: &str, name: &str, parse: fn(&str) -> Option<T>) -> StorageResult<T> {
        parse(name).ok_or_else(|| StorageError::unavailable(format!("unknown {what} `{name}`")))
    }
}
