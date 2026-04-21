//! Imperative solver with the [`DigitSet`] bitmask optimization.
//!
//! Structurally identical to [`NaiveSolver`] — nested `for` loops over
//! the digit alphabet — but membership tests are `O(1)` bitmask lookups
//! instead of `O(n)` slice scans. Comparing the two in the bench table
//! isolates the cost of the data-structure choice from the paradigm
//! choice.
//!
//! [`NaiveSolver`]: crate::naive::NaiveSolver

use crate::types::{AlphameticSolver, Digit, Solution};
use crate::utils::{DigitSet, to_money_value};

/// The intuitive imperative solver using nested loops.
pub struct ImperativeSolver;

impl AlphameticSolver for ImperativeSolver {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution> {
        let mut result = vec![];

        for &s in digits {
            if s.0 != 0 {
                let s_set = DigitSet::empty().insert(s);
                for &e in digits {
                    if !s_set.contains(e) {
                        let e_set = s_set.insert(e);
                        for &n in digits {
                            if !e_set.contains(n) {
                                let n_set = e_set.insert(n);
                                for &d in digits {
                                    if !n_set.contains(d) {
                                        let d_set = n_set.insert(d);
                                        let send = to_money_value(&[s, e, n, d]);
                                        for &m in digits {
                                            if m.0 != 0 && !d_set.contains(m) {
                                                let m_set = d_set.insert(m);
                                                for &o in digits {
                                                    if !m_set.contains(o) {
                                                        let o_set = m_set.insert(o);
                                                        for &r in digits {
                                                            if !o_set.contains(r) {
                                                                let r_set = o_set.insert(r);
                                                                let more =
                                                                    to_money_value(&[m, o, r, e]);
                                                                for &y in digits {
                                                                    if !r_set.contains(y) {
                                                                        let money =
                                                                            to_money_value(&[
                                                                                m, o, n, e, y,
                                                                            ]);
                                                                        if send.0 + more.0
                                                                            == money.0
                                                                        {
                                                                            result.push(Solution {
                                                                                send,
                                                                                more,
                                                                                money,
                                                                            });
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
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
        "Imperative"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    ImperativeSolver.solve(digits)
}
