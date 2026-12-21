//! `Iterator` as a list monad, with every bind written out as `flat_map`.
//!
//! This is close to a line-by-line translation of the Python solution in mjd's
//! [blog post](https://blog.plover.com/prog/monad-search-2.html). Its `bind` is
//! `flat_map` here, its `guard` is [`when`], and its `unit` is [`ret`]. One
//! difference: the Python version is strict, while iterators are lazy, so
//! nothing runs until the final `collect`.
//!
//! Membership is an array scan, as in [`NaiveSolver`], so comparing those two
//! isolates the cost of the paradigm.
//!
//! [`NaiveSolver`]: crate::naive::NaiveSolver

use std::convert::Infallible;

use crate::iter_monad::{ret, when};
use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::to_money_value;

/// Monadic solver using the `Iterator` monad.
pub struct MonadicSolver;

impl AlphameticSolver for MonadicSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        let iter = digits
            .iter()
            .copied()
            .filter(move |&z| ![Digit::Zero].contains(&z))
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
                                            .filter(move |&z| {
                                                ![Digit::Zero, s, e, n, d].contains(&z)
                                            })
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
                                                                            send + more == money,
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

        Ok(iter.collect())
    }

    fn name(&self) -> &'static str {
        "Monadic"
    }
}
