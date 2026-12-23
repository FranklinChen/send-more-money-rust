//! `Iterator` as a list monad, with every bind written out as `flat_map`.
//!
//! This is close to a line-by-line translation of the Python solution in mjd's
//! [blog post](https://blog.plover.com/prog/monad-search-2.html). Its `bind` is
//! `flat_map` here, its `guard` is [`when`], and its `unit` is [`ret`]. One
//! difference: the Python version is strict, while iterators are lazy, so
//! nothing runs until the final `collect`.
//!
//! # How to read it
//!
//! The nesting looks alarming, but it is one pattern repeated eight times:
//!
//! ```text
//! digits.iter().copied()            // for each digit ...
//!     .filter(move |&z| /* .. */)   // ... that is not taken ...
//!     .flat_map(move |s| /* .. */)  // ... call it `s` and do the rest
//! ```
//!
//! The closure given to `flat_map` *is* the rest of the program. That is why
//! each letter is indented further than the last, and why `s` is visible
//! everywhere below. Start with a smaller case, where loops and `flat_map` can
//! be compared side by side:
//!
//! ```
//! let mut with_loops = vec![];
//! for x in 1..=3 {
//!     for y in x..=3 {
//!         if x + y == 4 {
//!             with_loops.push((x, y));
//!         }
//!     }
//! }
//!
//! let with_flat_map: Vec<(u32, u32)> = (1..=3)
//!     .flat_map(|x| (x..=3).filter(move |&y| x + y == 4).map(move |y| (x, y)))
//!     .collect();
//!
//! assert_eq!(with_loops, [(1, 3), (2, 2)]);
//! assert_eq!(with_flat_map, with_loops);
//! ```
//!
//! # What to notice
//!
//! - **Why `move`?** The inner iterator is returned from the closure that made
//!   it, and runs later. By then the closure's variables are gone, so it must
//!   own a copy of `s`. Digits are `Copy`, so taking one costs nothing.
//! - **There is no `mut`.** Nothing is pushed to a list. The search is a value,
//!   and `collect` turns it into a `Vec`.
//! - **Failure is an empty list.** [`when`] yields no items if the sum is wrong,
//!   and `flat_map` over no items gives no items. No `continue` is needed.
//!
//! # What to compare it with
//!
//! Membership is an array scan, as in [`NaiveSolver`], so comparing those two
//! isolates the cost of the paradigm. [`MonadicSyntaxSolver`] is this same code
//! with the nesting hidden.
//!
//! [`MonadicSyntaxSolver`]: crate::monadic_syntax::MonadicSyntaxSolver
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
