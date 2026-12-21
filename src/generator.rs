//! Generator-based solver using `genawaiter` coroutines.
//!
//! It reads like [`ImperativeSolver`], but `co.yield_(..).await` suspends the
//! coroutine and hands each solution to the consumer as it is found. That
//! combines the look of nested loops with the laziness of an iterator, much
//! like Python's `yield`. Stable Rust has no built-in generators, so `genawaiter` builds them
//! from `async` blocks.
//!
//! The search is the same bitmask search as [`ImperativeSolver`], so comparing
//! the two isolates the cost of the coroutine. Note that `solve` collects every
//! solution, so the trait's callers do not benefit from the laziness.
//!
//! [`ImperativeSolver`]: crate::imperative::ImperativeSolver

use std::convert::Infallible;

use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::{DigitSet, to_money_value};
use genawaiter::rc::Gen;

/// Solver using a stackless coroutine that yields solutions lazily.
pub struct GeneratorSolver;

impl AlphameticSolver for GeneratorSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        // `co` is the coroutine's handle for passing values to its consumer.
        let generator = Gen::new(|co| async move {
            for &s in digits {
                if s == Digit::Zero {
                    continue;
                }
                let s_set = DigitSet::empty().insert(s);
                for &e in digits {
                    if s_set.contains(e) {
                        continue;
                    }
                    let e_set = s_set.insert(e);
                    for &n in digits {
                        if e_set.contains(n) {
                            continue;
                        }
                        let n_set = e_set.insert(n);
                        for &d in digits {
                            if n_set.contains(d) {
                                continue;
                            }
                            let d_set = n_set.insert(d);
                            let send = to_money_value(&[s, e, n, d]);

                            for &m in digits {
                                if m == Digit::Zero || d_set.contains(m) {
                                    continue;
                                }
                                let m_set = d_set.insert(m);
                                for &o in digits {
                                    if m_set.contains(o) {
                                        continue;
                                    }
                                    let o_set = m_set.insert(o);
                                    for &r in digits {
                                        if o_set.contains(r) {
                                            continue;
                                        }
                                        let r_set = o_set.insert(r);
                                        let more = to_money_value(&[m, o, r, e]);

                                        for &y in digits {
                                            if r_set.contains(y) {
                                                continue;
                                            }
                                            let money = to_money_value(&[m, o, n, e, y]);

                                            if send + more == money {
                                                co.yield_(Solution { send, more, money }).await;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        Ok(generator.into_iter().collect())
    }

    fn name(&self) -> &'static str {
        "Generator"
    }
}
