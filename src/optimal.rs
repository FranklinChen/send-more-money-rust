//! Column-wise backtracking with carries: the fastest solver that searches.
//!
//! The brute-force solvers pick all eight letters and only then check the sum.
//! This one works through the addition column by column, so each column's
//! equation prunes the search as soon as its letters are known:
//!
//! ```text
//!           S E N D
//!         + M O R E
//!         ---------
//!         M O N E Y
//!
//!   units:         D + E         = Y + 10·c1
//!   tens:          N + R + c1    = E + 10·c2
//!   hundreds:      E + O + c2    = N + 10·c3
//!   thousands:     S + M + c3    = O + 10·c4
//!   ten-thousands: c4            = M
//! ```
//!
//! Each carry `c1..c4` is 0 or 1. The search runs from the most significant
//! column down, because the leading columns are the most constrained: `M` and
//! `O` are fixed outright, and `S` has two candidates. After that, only `E`,
//! `D` and the carries are guessed. Every other letter is *computed* from its
//! column's equation, not looped over.
//!
//! # The whole search
//!
//! The search is small enough to write down. With all ten digits available,
//! `M = 1` and `O = 0`. Then:
//!
//! | `c3` | `S` | `E` | `N` | `R` | `D` tried | `Y = D + E - 10` | |
//! | :-: | :-: | :-: | :-: | :-: | :-- | :-- | :-- |
//! | 0 | 9 | 2 | 3 | 8 | 4, 5, 6, 7 | all negative | |
//! | 0 | 9 | 3 | 4 | 8 | 2, 5, 6, 7 | negative, or 0 (taken) | |
//! | 0 | 9 | 4 | 5 | 8 | 2, 3, 6, 7 | negative, or 0 or 1 (taken) | |
//! | 0 | 9 | **5** | **6** | **8** | 2, 3, 4, **7** | **2** for `D = 7` | the solution |
//! | 0 | 9 | 6 | 7 | 8 | 2, 3, 4, 5 | negative, or 0 or 1 (taken) | |
//! | 0 | 9 | 7 | 8 | none | | | 9 and 8 are taken |
//! | 0 | 9 | 8 | none | | | | 9 is taken |
//! | 1 | 8 | any | none | | | | `N` would be negative, or 0 (taken) |
//!
//! The table leaves out guesses for `c2` and `c1` that fail at once. For
//! instance, when `c3 = 0`, guessing `c2 = 0` gives `N = E`. The units column is reached 20
//! times. Brute force checks 1,451,520 full assignments.
//!
//! # What to notice
//!
//! - **Look at where branches end.** The last three rows stop before `D` is ever
//!   tried. Failing early is what makes pruning pay.
//! - **Order is a design choice.** Starting from the units column would also
//!   work, but it has two free letters and settles nothing.
//! - **Available, not used.** The set holds the digits still *available*, the
//!   opposite of [`ImperativeSolver`]. `take` removes a digit from it and
//!   fails if the digit is absent, so testing and marking cannot come apart.
//! - **Shadowing keeps the levels apart.** Each `let Some((n, available)) = ..`
//!   makes a new `available` for the levels below. The outer one is unchanged,
//!   so the next loop iteration starts afresh.
//! - **Subtraction can go below zero.** The values are unsigned, so
//!   `checked_sub` turns "would be negative" into "no such digit".
//!
//! # What to compare it with
//!
//! [`ImperativeSolver`] has the same kind of set and no pruning.
//! [`analytic`](crate::analytic) carries the same reasoning to the end by hand,
//! leaving nothing to search.
//!
//! [`ImperativeSolver`]: crate::imperative::ImperativeSolver

use std::convert::Infallible;

use crate::types::{AlphameticSolver, Digit, DistinctDigits, NotADigit, Solution};
use crate::utils::{DigitSet, to_money_value};

/// The two values a column's carry can take.
const CARRIES: [u8; 2] = [0, 1];

/// Take a digit out of the available set, or return `None` if it is not there.
#[inline]
fn take(available: DigitSet, digit: Digit) -> Option<(Digit, DigitSet)> {
    available
        .contains(digit)
        .then(|| (digit, available.remove(digit)))
}

/// Take the digit that a column equation demands.
///
/// Returns `None` when the demanded value is not a digit, or is not available.
/// Either way this branch of the search is dead.
#[inline]
fn take_value(available: DigitSet, value: u8) -> Option<(Digit, DigitSet)> {
    match Digit::try_from(value) {
        Ok(digit) => take(available, digit),
        Err(NotADigit(_)) => None,
    }
}

/// Solver using column-wise backtracking and pruning.
pub struct OptimalSolver;

impl AlphameticSolver for OptimalSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        let mut results = vec![];
        let available: DigitSet = digits.iter().copied().collect();

        // Ten-thousands: M = c4, and M is a leading digit, so M = c4 = 1.
        let Some((m, available)) = take(available, Digit::One) else {
            return Ok(results);
        };
        // Thousands: S + 1 + c3 = O + 10, so O = S + c3 - 9. That is at most 1,
        // and 1 is taken by M, so O = 0.
        let Some((o, available)) = take(available, Digit::Zero) else {
            return Ok(results);
        };

        for c3 in CARRIES {
            // Thousands, with M and O known: S = 9 - c3.
            let Some((s, available)) = take_value(available, 9 - c3) else {
                continue;
            };
            for &e in digits {
                let Some((e, available)) = take(available, e) else {
                    continue;
                };
                for c2 in CARRIES {
                    // Hundreds, with O = 0: N = E + c2 - 10·c3.
                    let Some((n, available)) = (e.value() + c2)
                        .checked_sub(10 * c3)
                        .and_then(|value| take_value(available, value))
                    else {
                        continue;
                    };
                    for c1 in CARRIES {
                        // Tens: R = E + 10·c2 - N - c1.
                        let Some((r, available)) = (e.value() + 10 * c2)
                            .checked_sub(n.value() + c1)
                            .and_then(|value| take_value(available, value))
                        else {
                            continue;
                        };
                        for &d in digits {
                            let Some((d, available)) = take(available, d) else {
                                continue;
                            };
                            // Units: Y = D + E - 10·c1.
                            let Some((y, _)) = (d.value() + e.value())
                                .checked_sub(10 * c1)
                                .and_then(|value| take_value(available, value))
                            else {
                                continue;
                            };
                            results.push(Solution {
                                send: to_money_value(&[s, e, n, d]),
                                more: to_money_value(&[m, o, r, e]),
                                money: to_money_value(&[m, o, n, e, y]),
                            });
                        }
                    }
                }
            }
        }

        Ok(results)
    }

    fn name(&self) -> &'static str {
        "Optimal"
    }
}
