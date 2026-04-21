//! Textbook-naive imperative solver.
//!
//! This is the faithful translation of the puzzle-as-nested-loops baseline
//! that matches mjd's original blog post: membership is checked with
//! `slice.contains`, not a bitmask. It exists so the comparison table shows
//! the **cost of the data-structure choice** (`O(n)` linear scan vs. the
//! `O(1)` [`DigitSet`] bitmask used by [`ImperativeSolver`]) in isolation,
//! separate from the cost of the **paradigm** (imperative vs. monadic).
//!
//! Expect this to be the slowest non-monadic solver.
//!
//! [`ImperativeSolver`]: crate::imperative::ImperativeSolver

use crate::types::{AlphameticSolver, Digit, Solution};
use crate::utils::to_money_value;

/// The textbook-naive solver: nested loops + `slice.contains` for membership.
pub struct NaiveSolver;

impl AlphameticSolver for NaiveSolver {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution> {
        let mut result = vec![];

        for &s in digits {
            if [Digit(0)].contains(&s) {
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
                            if [Digit(0), s, e, n, d].contains(&m) {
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
                                        if send.0 + more.0 == money.0 {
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

        result
    }

    fn name(&self) -> &'static str {
        "Naive"
    }
}
