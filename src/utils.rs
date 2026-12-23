//! Digit arithmetic and the [`DigitSet`] bitmask shared by the solvers.

use crate::types::{Digit, MoneyValue};

/// Read a slice of base 10 digits, most significant first, as a number.
///
/// Each step shifts what it has one place to the left and adds the next digit:
/// for `[1, 2, 3]` the values are 0, 1, 12 and 123. This is Horner's method,
/// and it needs no powers of ten.
///
/// # Examples
///
/// ```
/// # use send_more_money::utils::to_money_value;
/// # use send_more_money::types::Digit;
/// assert_eq!(to_money_value(&[Digit::One, Digit::Two, Digit::Three]).0, 123);
/// ```
#[inline]
pub fn to_money_value(digits: &[Digit]) -> MoneyValue {
    MoneyValue(
        digits
            .iter()
            .fold(0, |n, digit| 10 * n + usize::from(digit.value())),
    )
}

/// A set of digits, stored as a bitmask: bit `i` is set when the digit with
/// value `i` is a member.
///
/// For example, `{0, 5}` is the number with bits 0 and 5 set:
///
/// ```text
/// digit:  9 8 7 6 5 4 3 2 1 0
/// bit:    0 0 0 0 1 0 0 0 0 1
/// ```
///
/// Each set operation is then an operation on whole numbers:
///
/// | Set operation | Bits |
/// | :--- | :--- |
/// | Is `d` a member? | `set & (1 << d) != 0` |
/// | Add `d` | `set \| (1 << d)` |
/// | Remove `d` | `set & !(1 << d)` |
/// | Does it contain all of `other`? | `set & other == other` |
///
/// The set is a small `Copy` value, and [`insert`](Self::insert) and
/// [`remove`](Self::remove) return a new set instead of mutating. That suits
/// backtracking: each search level keeps its own set, and going back up a level
/// needs no undo step.
///
/// # Examples
///
/// ```
/// # use send_more_money::types::Digit;
/// # use send_more_money::utils::DigitSet;
/// let set: DigitSet = [Digit::One, Digit::Five].into_iter().collect();
/// assert!(set.contains(Digit::Five));
/// assert!(!set.remove(Digit::Five).contains(Digit::Five));
/// assert!(set.is_superset(DigitSet::empty().insert(Digit::One)));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DigitSet(u16);

impl DigitSet {
    /// Create an empty set.
    #[inline]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Check if a digit is in the set.
    #[inline]
    pub const fn contains(&self, digit: Digit) -> bool {
        (self.0 & (1 << digit.value())) != 0
    }

    /// Return this set with a digit added.
    #[inline]
    pub const fn insert(&self, digit: Digit) -> Self {
        Self(self.0 | (1 << digit.value()))
    }

    /// Return this set with a digit taken out.
    #[inline]
    pub const fn remove(&self, digit: Digit) -> Self {
        Self(self.0 & !(1 << digit.value()))
    }

    /// Check if every member of `other` is also in this set.
    #[inline]
    pub const fn is_superset(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl FromIterator<Digit> for DigitSet {
    fn from_iter<Iter: IntoIterator<Item = Digit>>(iter: Iter) -> Self {
        iter.into_iter()
            .fold(Self::empty(), |set, digit| set.insert(digit))
    }
}
