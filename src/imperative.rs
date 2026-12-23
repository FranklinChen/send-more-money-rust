//! Nested loops again, with a [`DigitSet`] bitmask for membership.
//!
//! The loops match [`NaiveSolver`]; only the membership test differs, a single
//! bit test in place of an array scan. Comparing the two isolates the cost of
//! the data structure from the cost of the paradigm.
//!
//! # What to notice
//!
//! **Backtracking without an undo step.** A common way to track used digits is
//! one shared, mutable set:
//!
//! ```text
//! for &e in digits {
//!     if !used.contains(e) {
//!         used.insert(e);
//!         // ... search deeper ...
//!         used.remove(e);   // Forget this line and the search goes wrong.
//!     }
//! }
//! ```
//!
//! Here each level makes a new set instead, as in `let e_set = s_set.insert(e)`.
//! The outer set is unchanged, so when the inner loop ends there is nothing to
//! put back. That is affordable because a [`DigitSet`] is only two bytes.
//!
//! **The names record the search.** `n_set` is "everything used once `N` is
//! chosen". Using the wrong set would be a bug, and the names make it visible.
//!
//! # What to compare it with
//!
//! - [`NaiveSolver`] is the same search with an array scan.
//! - [`GeneratorSolver`] and [`ParallelSolver`] run this bitmask search under a
//!   different execution model, so this is the control for both.
//!
//! [`GeneratorSolver`]: crate::generator::GeneratorSolver
//! [`NaiveSolver`]: crate::naive::NaiveSolver
//! [`ParallelSolver`]: crate::parallel::ParallelSolver

use std::convert::Infallible;

use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::{DigitSet, to_money_value};

/// Brute-force solver using nested loops and a [`DigitSet`].
pub struct ImperativeSolver;

impl AlphameticSolver for ImperativeSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        let mut result = vec![];

        for &s in digits {
            if s != Digit::Zero {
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
                                            if m != Digit::Zero && !d_set.contains(m) {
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
                                                                        if send + more == money {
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

        Ok(result)
    }

    fn name(&self) -> &'static str {
        "Imperative"
    }
}
