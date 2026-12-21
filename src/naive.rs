//! Baseline solver: nested loops that test membership with `slice.contains`.
//!
//! This is the brute-force search written as plainly as possible. It is the
//! control for two comparisons, each of which changes one thing:
//!
//! - [`ImperativeSolver`] swaps the array scan for a [`DigitSet`] bitmask.
//! - [`MonadicSolver`] keeps the array scan but swaps the loops for `flat_map`.
//!
//! The arrays scanned here hold at most seven one-byte digits and their lengths
//! are known at compile time, so do not assume the scan is slow: see
//! `PERFORMANCE.md` for what it measures.
//!
//! [`DigitSet`]: crate::utils::DigitSet
//! [`ImperativeSolver`]: crate::imperative::ImperativeSolver
//! [`MonadicSolver`]: crate::monadic::MonadicSolver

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
