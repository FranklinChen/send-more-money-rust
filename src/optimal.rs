//! Optimal runtime-search solver: column-wise backtracking with carry propagation.
//!
//! This is the fastest solver that *actually searches* (see [`analytic`]
//! for the zero-search version). Instead of guessing eight letters and
//! then checking arithmetic, it walks the addition **column by column**
//! (units → ten-thousands), propagating carries `c1..c4 ∈ {0, 1}` and
//! assigning letters only as each column's equation forces them. This
//! prunes the search space enormously — pruning that a naive permutation
//! search cannot express.
//!
//! The column equations being enforced:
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
//! [`analytic`]: crate::analytic

use crate::types::{Digit, MoneyValue, Solution, AlphameticSolver};
use crate::utils::DigitSet;

/// High-performance solver using column-wise backtracking and pruning.
pub struct OptimalSolver;

impl AlphameticSolver for OptimalSolver {
    fn solve(&self, _digits: &[Digit]) -> Vec<Solution> {
        let mut results = vec![];
        let used = DigitSet::empty();

        // m must be 1 because c4 = m and m != 0
        let m = Digit(1);
        let used = used.insert(m);

        // c4 = m = 1
        // s + m + c3 = o + 10*c4  => s + 1 + c3 = o + 10 => s + c3 = o + 9
        // o must be 0 or 1. But m is 1, so o must be 0.
        let o = Digit(0);
        if !used.contains(o) {
            let used = used.insert(o);

            // s + c3 = 9.
            // c3 can be 0 or 1.
            for c3 in 0..=1 {
                let s = Digit(9 - c3);
                if !used.contains(s) && s.0 != 0 {
                    let used = used.insert(s);

                    for e_val in 0..=9 {
                        let e = Digit(e_val);
                        if !used.contains(e) {
                            let used = used.insert(e);
                            for n_val in 0..=9 {
                                let n = Digit(n_val);
                                if !used.contains(n) {
                                    let used = used.insert(n);
                                    for c2 in 0..=1 {
                                        if e.0 as i32 + c2 == n.0 as i32 + 10 * c3 as i32 {
                                            for r_val in 0..=9 {
                                                let r = Digit(r_val);
                                                if !used.contains(r) {
                                                    let used = used.insert(r);
                                                    for c1 in 0..=1 {
                                                        if n.0 as i32 + r.0 as i32 + c1 == e.0 as i32 + 10 * c2 {
                                                            for d_val in 0..=9 {
                                                                let d = Digit(d_val);
                                                                if !used.contains(d) {
                                                                    let used = used.insert(d);
                                                                    for y_val in 0..=9 {
                                                                        let y = Digit(y_val);
                                                                        if !used.contains(y) && d.0 as i32 + e.0 as i32 == y.0 as i32 + 10 * c1 {
                                                                            let send = MoneyValue((s.0 as usize) * 1000 + (e.0 as usize) * 100 + (n.0 as usize) * 10 + (d.0 as usize));
                                                                            let more = MoneyValue((m.0 as usize) * 1000 + (o.0 as usize) * 100 + (r.0 as usize) * 10 + (e.0 as usize));
                                                                            let money = MoneyValue((m.0 as usize) * 10000 + (o.0 as usize) * 1000 + (n.0 as usize) * 100 + (e.0 as usize) * 10 + (y.0 as usize));
                                                                            results.push(Solution { send, more, money });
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

        results
    }

    fn name(&self) -> &'static str {
        "Optimal"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    OptimalSolver.solve(digits)
}
