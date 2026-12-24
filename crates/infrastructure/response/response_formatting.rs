//! Formatting every response needs: times are RFC 3339 strings, numbers fit in a JS number.

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

pub fn rfc3339(time: OffsetDateTime) -> String {
    time.format(&Rfc3339).unwrap_or_default()
}

pub fn n32(number: u64) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}
