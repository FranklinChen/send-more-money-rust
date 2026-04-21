//! Utilities for the project.

use crate::types::{Digit, MoneyValue};

/// Convert iterator of base 10 digits into a money value.
#[inline]
pub fn iter_to_money_value<'a, Iter>(iter: Iter) -> MoneyValue
where
    Iter: Iterator<Item = &'a Digit>,
{
    MoneyValue(iter.fold(0, |n, d| 10 * n + (d.0 as usize)))
}

/// Convert slice of base 10 digits into a money value.
///
/// # Examples:
///
/// ```
/// # use send_more_money::utils::to_money_value;
/// # use send_more_money::types::Digit;
/// assert_eq!(to_money_value(&[Digit(1), Digit(2), Digit(3)]).0, 123);
/// ```
#[inline]
pub fn to_money_value(digits: &[Digit]) -> MoneyValue {
    iter_to_money_value(digits.iter())
}

/// A bitmask representing a set of digits (0-9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DigitSet(pub u16);

impl DigitSet {
    /// Create an empty set.
    #[inline]
    pub fn empty() -> Self {
        Self(0)
    }

    /// Check if a digit is in the set.
    #[inline]
    pub fn contains(&self, digit: Digit) -> bool {
        (self.0 & (1 << digit.0)) != 0
    }

    /// Add a digit to the set.
    #[inline]
    pub fn insert(&self, digit: Digit) -> Self {
        Self(self.0 | (1 << digit.0))
    }
}

