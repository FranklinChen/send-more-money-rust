//! Monadic solver: `Iterator` as a list monad.
//!
//! Each letter binding is a `flat_map` over the digit alphabet filtered
//! by the already-bound letters; the final `when` / `ret` pair plays the
//! role of Haskell's `guard` + `return`. The resulting shape is a direct
//! translation of the list-comprehension style, at the cost of deep
//! closure nesting and a slow `[x, y, ...].contains(&z)` membership test
//! (the contrast with the bitmask version lives in [`imperative`]).
//!
//! [`imperative`]: crate::imperative

use crate::iter_monad::{ret, when};
use crate::types::{AlphameticSolver, Digit, Solution};
use crate::utils::to_money_value;

/// Monadic solver using the `Iterator` monad.
pub struct MonadicSolver;

impl AlphameticSolver for MonadicSolver {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution> {
        let iter = digits
            .iter()
            .copied()
            .filter(move |&z| ![Digit(0)].contains(&z))
            .flat_map(move |s| {
                digits
                    .iter()
                    .copied()
                    .filter(move |&z| ![s].contains(&z))
                    .flat_map(move |e| {
                        digits
                            .iter()
                            .copied()
                            .filter(move |&z| ![s, e].contains(&z))
                            .flat_map(move |n| {
                                digits
                                    .iter()
                                    .copied()
                                    .filter(move |&z| ![s, e, n].contains(&z))
                                    .flat_map(move |d| {
                                        let send = to_money_value(&[s, e, n, d]);

                                        digits
                                            .iter()
                                            .copied()
                                            .filter(move |&z| ![Digit(0), s, e, n, d].contains(&z))
                                            .flat_map(move |m| {
                                                digits
                                                    .iter()
                                                    .copied()
                                                    .filter(move |&z| ![s, e, n, d, m].contains(&z))
                                                    .flat_map(move |o| {
                                                        digits
                                                            .iter()
                                                            .copied()
                                                            .filter(move |&z| {
                                                                ![s, e, n, d, m, o].contains(&z)
                                                            })
                                                            .flat_map(move |r| {
                                                                let more =
                                                                    to_money_value(&[m, o, r, e]);

                                                                digits
                                                                    .iter()
                                                                    .copied()
                                                                    .filter(move |&z| {
                                                                        ![s, e, n, d, m, o, r]
                                                                            .contains(&z)
                                                                    })
                                                                    .flat_map(move |y| {
                                                                        let money =
                                                                            to_money_value(&[
                                                                                m, o, n, e, y,
                                                                            ]);

                                                                        when(
                                                                            send.0 + more.0
                                                                                == money.0,
                                                                            || {
                                                                                ret(Solution {
                                                                                    send,
                                                                                    more,
                                                                                    money,
                                                                                })
                                                                            },
                                                                        )
                                                                    })
                                                            })
                                                    })
                                            })
                                    })
                            })
                    })
            });

        iter.collect()
    }

    fn name(&self) -> &'static str {
        "Monadic"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    MonadicSolver.solve(digits)
}
