use serde::{Deserialize, Serialize};
use std::iter::Sum;
use std::ops::Add;

/// Money, in US dollars. Kept as whole picodollars, so that adding thousands of calls of a
/// fraction of a cent loses nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Cost {
    picodollars: u64,
}

impl Cost {
    pub const ZERO: Self = Self { picodollars: 0 };
    const PER_DOLLAR: f64 = 1e12;

    pub fn from_picodollars(picodollars: u64) -> Self {
        Self { picodollars }
    }

    /// `None` when it is not an amount that can be charged.
    pub fn from_dollars(dollars: f64) -> Option<Self> {
        (dollars.is_finite() && dollars >= 0.0).then(|| Self {
            picodollars: (dollars * Self::PER_DOLLAR).round() as u64,
        })
    }

    pub fn picodollars(self) -> u64 {
        self.picodollars
    }

    pub fn dollars(self) -> f64 {
        self.picodollars as f64 / Self::PER_DOLLAR
    }
}

impl Add for Cost {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            picodollars: self.picodollars.saturating_add(other.picodollars),
        }
    }
}

impl Sum for Cost {
    fn sum<I: Iterator<Item = Self>>(costs: I) -> Self {
        costs.fold(Self::ZERO, Add::add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_tiny_costs_add_up_exactly() {
        let tenth_of_a_cent = Cost::from_dollars(0.001).unwrap();

        let total: Cost = std::iter::repeat_n(tenth_of_a_cent, 3_000).sum();

        assert_eq!(total, Cost::from_dollars(3.0).unwrap());
        assert_eq!(total.dollars(), 3.0);
    }

    #[test]
    fn what_is_not_an_amount_is_refused() {
        for dollars in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(Cost::from_dollars(dollars), None, "{dollars}");
        }
    }
}
