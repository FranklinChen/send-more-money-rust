//! Generator-based solver via `genawaiter` coroutines.
//!
//! Syntactically imperative — nested `for` loops with `continue` — but
//! semantically a lazy iterator: each `yield_!` suspends the coroutine
//! and hands control back to the consumer. This is the closest
//! stable-Rust analogue to Python's `yield` or Haskell's lazy lists, and
//! it's the cleanest way to get the **ergonomics of imperative code**
//! with the **laziness of monadic iteration**.

use crate::types::{AlphameticSolver, Digit, Solution};
use crate::utils::{DigitSet, to_money_value};
use genawaiter::rc::r#gen;
use genawaiter::yield_;

/// Solver using stackless generators for lazy iteration.
pub struct GeneratorSolver;

impl AlphameticSolver for GeneratorSolver {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution> {
        let digits = digits.to_vec();
        let generator = r#gen!({
            for &s in &digits {
                if s.0 == 0 {
                    continue;
                }
                let s_set = DigitSet::empty().insert(s);
                for &e in &digits {
                    if s_set.contains(e) {
                        continue;
                    }
                    let e_set = s_set.insert(e);
                    for &n in &digits {
                        if e_set.contains(n) {
                            continue;
                        }
                        let n_set = e_set.insert(n);
                        for &d in &digits {
                            if n_set.contains(d) {
                                continue;
                            }
                            let d_set = n_set.insert(d);
                            let send = to_money_value(&[s, e, n, d]);

                            for &m in &digits {
                                if m.0 == 0 || d_set.contains(m) {
                                    continue;
                                }
                                let m_set = d_set.insert(m);
                                for &o in &digits {
                                    if m_set.contains(o) {
                                        continue;
                                    }
                                    let o_set = m_set.insert(o);
                                    for &r in &digits {
                                        if o_set.contains(r) {
                                            continue;
                                        }
                                        let r_set = o_set.insert(r);
                                        let more = to_money_value(&[m, o, r, e]);

                                        for &y in &digits {
                                            if r_set.contains(y) {
                                                continue;
                                            }
                                            let money = to_money_value(&[m, o, n, e, y]);

                                            if send.0 + more.0 == money.0 {
                                                yield_!(Solution { send, more, money });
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

        generator.into_iter().collect()
    }

    fn name(&self) -> &'static str {
        "Generator"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    GeneratorSolver.solve(digits)
}
