//! Types used in the project.

use std::fmt;

/// Represent a single base-10 digit (0-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digit(pub u8);

impl fmt::Display for Digit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Represent the integer value of a word like `SEND`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MoneyValue(pub usize);

impl fmt::Display for MoneyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Represent a solution to the puzzle: (SEND, MORE, MONEY).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Solution {
    pub send: MoneyValue,
    pub more: MoneyValue,
    pub money: MoneyValue,
}

impl Solution {
    pub fn new(send: usize, more: usize, money: usize) -> Self {
        Self {
            send: MoneyValue(send),
            more: MoneyValue(more),
            money: MoneyValue(money),
        }
    }
}

/// A unified interface for different alphametic puzzle solvers.
pub trait AlphameticSolver: Send + Sync {
    /// Solve the puzzle using the provided digits.
    fn solve(&self, digits: &[Digit]) -> Vec<Solution>;

    /// Returns the name of the solver implementation.
    fn name(&self) -> &'static str;
}
