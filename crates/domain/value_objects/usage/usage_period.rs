use time::{Duration, OffsetDateTime};

/// How far back the usage goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsagePeriod {
    Week,
    Month,
    All,
}

impl UsagePeriod {
    /// When it starts; `None` goes back to the first call.
    pub fn since(self, now: OffsetDateTime) -> Option<OffsetDateTime> {
        match self {
            Self::Week => Some(now - Duration::days(7)),
            Self::Month => Some(now - Duration::days(30)),
            Self::All => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_ends_now() {
        let now = OffsetDateTime::UNIX_EPOCH + Duration::days(100);

        for (period, expected) in [
            (UsagePeriod::Week, Some(93)),
            (UsagePeriod::Month, Some(70)),
            (UsagePeriod::All, None),
        ] {
            let since = expected.map(|days| OffsetDateTime::UNIX_EPOCH + Duration::days(days));
            assert_eq!(period.since(now), since, "{period:?}");
        }
    }
}
