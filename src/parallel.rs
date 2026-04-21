//! Parallel solver: `rayon` over the outermost two letters.
//!
//! The speedup comes from parallelizing the `S` and `E` choices only —
//! the inner loops run sequentially per worker and collect into thread-local
//! `Vec`s that `rayon` stitches together. Going deeper with `par_iter`
//! hurt throughput in benchmarks because each inner iteration is cheap
//! relative to task-dispatch overhead.

use crate::types::{AlphameticSolver, Digit, Solution};
use crate::utils::{DigitSet, to_money_value};
use rayon::prelude::*;

/// Parallel solver using `rayon`.
pub struct ParallelSolver;

impl AlphameticSolver for ParallelSolver {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution> {
        digits
            .par_iter()
            .filter(|&&s| s.0 != 0)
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
            .collect()
    }

    fn name(&self) -> &'static str {
        "Parallel"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    ParallelSolver.solve(digits)
}
