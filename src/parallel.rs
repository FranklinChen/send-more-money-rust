//! Parallel solver: `rayon` over the two outermost letters.
//!
//! Each choice of `S` and `E` becomes an independent task, 81 in all when every
//! digit is available. A task runs the rest of the [`ImperativeSolver`] search
//! sequentially and returns its own `Vec`, so the workers share no mutable
//! state. Splitting on two letters gives `rayon` enough tasks to balance across
//! cores while keeping each one large relative to the cost of dispatching it.
//!
//! [`ImperativeSolver`]: crate::imperative::ImperativeSolver

use std::convert::Infallible;

use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::{DigitSet, to_money_value};
use rayon::prelude::*;

/// Parallel solver using `rayon`.
pub struct ParallelSolver;

impl AlphameticSolver for ParallelSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        Ok(digits
            .par_iter()
            .filter(|&&s| s != Digit::Zero)
            .flat_map(|&s| {
                let s_set = DigitSet::empty().insert(s);
                digits
                    .par_iter()
                    .filter(move |&&e| !s_set.contains(e))
                    .flat_map(move |&e| {
                        let e_set = s_set.insert(e);
                        let mut local_results = vec![];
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
                                                                            local_results.push(
                                                                                Solution {
                                                                                    send,
                                                                                    more,
                                                                                    money,
                                                                                },
                                                                            );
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
                        local_results
                    })
            })
            .collect())
    }

    fn name(&self) -> &'static str {
        "Parallel"
    }
}
