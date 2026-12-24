use crate::entities::ModelPrice;
use crate::value_objects::ModelRef;
use time::{Duration, OffsetDateTime};

/// What the models cost, and when the app last looked for newer prices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriceList {
    pub checked_at: OffsetDateTime,
    pub prices: Vec<ModelPrice>,
}

impl PriceList {
    const FRESH_FOR: Duration = Duration::days(1);

    /// A clock set back does not keep an old list for ever.
    pub fn is_fresh(&self, now: OffsetDateTime) -> bool {
        let age = now - self.checked_at;
        age >= Duration::ZERO && age < Self::FRESH_FOR
    }

    pub fn price_of(&self, model: &ModelRef) -> Option<&ModelPrice> {
        self.prices.iter().find(|price| price.model == *model)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_good_for_a_day() {
        let list = PriceList {
            checked_at: OffsetDateTime::UNIX_EPOCH,
            prices: Vec::new(),
        };

        for (hours, expected) in [(-1, false), (0, true), (23, true), (24, false)] {
            let now = OffsetDateTime::UNIX_EPOCH + Duration::hours(hours);
            assert_eq!(list.is_fresh(now), expected, "{hours} hours");
        }
    }
}
