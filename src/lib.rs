//! Solve `SEND + MORE = MONEY` in many programming paradigms, to compare them.
//!
//! Inspired by mjd's blog post
//! [The list monad in Perl and Python](https://blog.plover.com/prog/monad-search-2.html).
//!
//! **New here?** Start with the guided tour in `docs/guide.md`. It introduces each
//! idea on a puzzle with three letters. The module documentation here goes
//! deeper into the full solvers.
//!
//! Every solver implements [`types::AlphameticSolver`]. Read them in this order,
//! which runs from plain brute force to no search at all. It is a teaching
//! order, not a speed ranking; for timings see `PERFORMANCE.md`.
//!
//! 1. [`naive`]: the baseline. Nested loops, membership by array scan.
//! 2. [`imperative`]: the same loops with a [`utils::DigitSet`] bitmask.
//! 3. [`monadic`]: `Iterator::flat_map` as the list monad's bind.
//! 4. [`monadic_syntax`]: the same search written with the [`mdo!`] macro.
//! 5. [`generator`]: loops that yield solutions lazily, via `genawaiter`.
//! 6. [`parallel`]: the bitmask search spread across cores with `rayon`.
//! 7. [`z3_solver`]: constraints handed to the Z3 SMT solver.
//! 8. [`optimal`]: column-by-column backtracking with carries.
//! 9. [`analytic`]: solved by hand, so nothing is searched at runtime.
//! 10. `fp_library`: an unimplemented scaffold for abstracting over the monad
//!     itself, behind the `fp_library` cargo feature.
//!
//! # Examples
//!
//! ```
//! use send_more_money::optimal::OptimalSolver;
//! use send_more_money::types::{AlphameticSolver, DistinctDigits, Solution};
//!
//! // This solver's error type is `Infallible`, so `Ok` is the only case.
//! let Ok(solutions) = OptimalSolver.solve(DistinctDigits::ALL);
//! assert_eq!(solutions, [Solution::new(9567, 1085, 10652)]);
//! ```

/// Compiles and runs the example in the README, so that it stays correct.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// Compiles and runs the examples in the guided tour.
#[cfg(doctest)]
#[doc = include_str!("../docs/guide.md")]
struct GuideDoctests;

pub mod analytic;
#[cfg(feature = "fp_library")]
pub mod fp_library;
pub mod generator;
pub mod imperative;
pub mod iter_monad;
pub mod monad_macro;
pub mod monadic;
pub mod monadic_syntax;
pub mod naive;
pub mod optimal;
pub mod parallel;
#[cfg(kani)]
mod proofs;
pub mod types;
pub mod utils;
pub mod z3_solver;
