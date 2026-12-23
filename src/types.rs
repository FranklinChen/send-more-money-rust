//! Domain types, and the [`AlphameticSolver`] trait that every solver implements.
//!
//! # Types as promises
//!
//! It would be possible to write this project with `u8` and `Vec<u8>` alone. The
//! types here exist so that the compiler enforces rules that would otherwise be
//! comments:
//!
//! | Type | What it promises |
//! | :--- | :--- |
//! | [`Digit`] | It is between 0 and 9. There is no way to write another value. |
//! | [`DistinctDigits`] | No digit repeats. |
//! | [`MoneyValue`] | It is the value of a word, not some other number. |
//! | [`AlphameticSolver::Error`] | How a solver can fail, or that it cannot. |
//!
//! The pattern is to check once, at the border, and keep the result in the type.
//! `Digit::try_from` and `DistinctDigits::try_from` are the borders. Code past
//! them has nothing to check and no error to handle. This is sometimes called
//! "parse, don't validate".
//!
//! [`Solution`] promises less than you might expect: [`Solution::new`] does not
//! check the sum. Whether a solver returns *correct* solutions is what the tests
//! and proofs are for.

use std::error::Error;
use std::fmt;
use std::ops::Add;

use thiserror::Error;

use crate::utils::DigitSet;

/// A single base 10 digit.
///
/// There is one variant per digit, so an invalid digit cannot be written down
/// at all. Use [`TryFrom<u8>`] for a value computed at runtime.
///
/// # Examples
///
/// ```
/// # use send_more_money::types::{Digit, NotADigit};
/// assert_eq!(Digit::try_from(7), Ok(Digit::Seven));
/// assert_eq!(Digit::try_from(10), Err(NotADigit(10)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
// Lets the proofs in `src/proofs.rs` ask for any digit.
#[cfg_attr(kani, derive(kani::Arbitrary))]
#[repr(u8)]
pub enum Digit {
    Zero = 0,
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
    Seven = 7,
    Eight = 8,
    Nine = 9,
}

impl Digit {
    /// The digit's numeric value, in `0..=9`.
    #[inline]
    pub const fn value(self) -> u8 {
        self as u8
    }
}

/// The error for a number outside `0..=9`, which it carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("{0} is not a base 10 digit")]
pub struct NotADigit(pub u8);

impl TryFrom<u8> for Digit {
    type Error = NotADigit;

    #[inline]
    fn try_from(value: u8) -> Result<Self, NotADigit> {
        match value {
            0 => Ok(Self::Zero),
            1 => Ok(Self::One),
            2 => Ok(Self::Two),
            3 => Ok(Self::Three),
            4 => Ok(Self::Four),
            5 => Ok(Self::Five),
            6 => Ok(Self::Six),
            7 => Ok(Self::Seven),
            8 => Ok(Self::Eight),
            9 => Ok(Self::Nine),
            10.. => Err(NotADigit(value)),
        }
    }
}

impl fmt::Display for Digit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

/// A list of digits in which none repeats, in the order given.
///
/// This is what solvers take as input. A repeated digit would make a
/// brute-force search reach the same solution twice, so the type rules it out:
/// apart from [`ALL`](Self::ALL), the only way to build one is the checked
/// conversion from a slice.
///
/// It borrows a slice, and is not a [`DigitSet`], because the solvers being
/// compared loop over a slice.
///
/// # Examples
///
/// ```
/// # use send_more_money::types::{Digit, DistinctDigits, DuplicateDigit};
/// let digits = [Digit::Two, Digit::One];
/// assert_eq!(
///     DistinctDigits::try_from(&digits[..]).map(DistinctDigits::as_slice),
///     Ok(&digits[..])
/// );
///
/// let repeated = [Digit::Two, Digit::One, Digit::Two];
/// assert_eq!(
///     DistinctDigits::try_from(&repeated[..]),
///     Err(DuplicateDigit(Digit::Two))
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DistinctDigits<'a>(&'a [Digit]);

impl<'a> DistinctDigits<'a> {
    /// All ten digits: the puzzle's full alphabet.
    pub const ALL: DistinctDigits<'static> = DistinctDigits(&[
        Digit::Zero,
        Digit::One,
        Digit::Two,
        Digit::Three,
        Digit::Four,
        Digit::Five,
        Digit::Six,
        Digit::Seven,
        Digit::Eight,
        Digit::Nine,
    ]);

    /// The digits, in their original order.
    #[inline]
    pub const fn as_slice(self) -> &'a [Digit] {
        self.0
    }
}

/// The error for a list that repeats a digit. It carries the first repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the digit {0} appears more than once")]
pub struct DuplicateDigit(pub Digit);

impl<'a> TryFrom<&'a [Digit]> for DistinctDigits<'a> {
    type Error = DuplicateDigit;

    fn try_from(digits: &'a [Digit]) -> Result<Self, DuplicateDigit> {
        digits.iter().try_fold(DigitSet::empty(), |seen, &digit| {
            if seen.contains(digit) {
                Err(DuplicateDigit(digit))
            } else {
                Ok(seen.insert(digit))
            }
        })?;
        Ok(Self(digits))
    }
}

/// The number spelled by a word such as `SEND`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MoneyValue(pub usize);

impl Add for MoneyValue {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl fmt::Display for MoneyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A solution to the puzzle: the values of `SEND`, `MORE` and `MONEY`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Solution {
    pub send: MoneyValue,
    pub more: MoneyValue,
    pub money: MoneyValue,
}

impl Solution {
    /// Build a solution from plain numbers. The arithmetic is not checked.
    pub const fn new(send: usize, more: usize, money: usize) -> Self {
        Self {
            send: MoneyValue(send),
            more: MoneyValue(more),
            money: MoneyValue(money),
        }
    }
}

/// A way of solving `SEND + MORE = MONEY`.
///
/// Tests and benchmarks reach every solver through this trait, so it is the
/// contract that makes their results comparable.
pub trait AlphameticSolver: Send + Sync {
    /// How this solver can fail.
    ///
    /// Solvers that cannot fail use [`Infallible`](std::convert::Infallible),
    /// which lets callers write `let Ok(solutions) = solver.solve(digits);`
    /// with no error case to handle. The compiler accepts that because
    /// `Infallible` has no values, so an `Err` holding one cannot exist.
    type Error: Error + Send + Sync + 'static;

    /// Find every solution that assigns the eight letters distinct members of
    /// `digits`, with `S` and `M` nonzero.
    ///
    /// `digits` may be any subset of the ten digits, in any order. With fewer
    /// than eight there is no solution.
    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Self::Error>;

    /// The solver's human-readable name.
    fn name(&self) -> &'static str;
}
