//! Baseline solver: nested loops that test membership with `slice.contains`.
//!
//! This is the brute-force search written as plainly as possible: one loop per
//! letter, and a check of the sum in the middle.
//!
//! # The search as a tree
//!
//! Each loop chooses a digit for one letter, so the loops walk a tree. This is
//! how many choices survive the "is it taken?" test at each level, given all ten
//! digits:
//!
//! | Letter | Choices so far |
//! | :----- | -------------: |
//! | `S`    |              9 |
//! | `E`    |             81 |
//! | `N`    |            648 |
//! | `D`    |          4,536 |
//! | `M`    |         24,192 |
//! | `O`    |        120,960 |
//! | `R`    |        483,840 |
//! | `Y`    |      1,451,520 |
//!
//! Most of the work is at the bottom. Making the innermost loop cheaper, or
//! removing it, matters far more than anything done near the top.
//!
//! # What to notice
//!
//! - **The sum is checked only at the bottom.** `D`, `E` and `Y` alone decide
//!   whether the units column works, yet the search picks five other letters
//!   too. [`OptimalSolver`] is what you get by fixing that.
//! - **Work is done as early as it can be.** `send` is computed once its four
//!   letters are known, not again for every `Y`. The solvers compared with this
//!   one do the same, so that the comparison stays fair.
//! - **The scan is not necessarily slow.** The arrays hold at most seven
//!   one-byte digits and their lengths are known at compile time. See
//!   `PERFORMANCE.md` for what it measures.
//!
//! # What to compare it with
//!
//! This is the control for two experiments, each of which changes one thing:
//!
//! - [`ImperativeSolver`] swaps the array scan for a [`DigitSet`] bitmask.
//! - [`MonadicSolver`] keeps the array scan but swaps the loops for `flat_map`.
//!
//! [`DigitSet`]: crate::utils::DigitSet
//! [`ImperativeSolver`]: crate::imperative::ImperativeSolver
//! [`MonadicSolver`]: crate::monadic::MonadicSolver
//! [`OptimalSolver`]: crate::optimal::OptimalSolver

use std::convert::Infallible;

use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::to_money_value;

/// Brute-force solver using nested loops and `slice.contains`.
pub struct NaiveSolver;

impl AlphameticSolver for NaiveSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        let mut result = vec![];

        for &s in digits {
            if [Digit::Zero].contains(&s) {
                continue;
            }
            for &e in digits {
                if [s].contains(&e) {
                    continue;
                }
                for &n in digits {
                    if [s, e].contains(&n) {
                        continue;
                    }
                    for &d in digits {
                        if [s, e, n].contains(&d) {
                            continue;
                        }
                        let send = to_money_value(&[s, e, n, d]);
                        for &m in digits {
                            if [Digit::Zero, s, e, n, d].contains(&m) {
                                continue;
                            }
                            for &o in digits {
                                if [s, e, n, d, m].contains(&o) {
                                    continue;
                                }
                                for &r in digits {
                                    if [s, e, n, d, m, o].contains(&r) {
                                        continue;
                                    }
                                    let more = to_money_value(&[m, o, r, e]);
                                    for &y in digits {
                                        if [s, e, n, d, m, o, r].contains(&y) {
                                            continue;
                                        }
                                        let money = to_money_value(&[m, o, n, e, y]);
                                        if send + more == money {
                                            result.push(Solution { send, more, money });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(result)
    }

    fn name(&self) -> &'static str {
        "Naive"
    }
}
