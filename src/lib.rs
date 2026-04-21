//! Solve SEND+MORE=MONEY across many programming paradigms.
//!
//! Inspired by mjd's [blog post](http://blog.plover.com/prog/monad-search-2.html).
//!
//! Every solver implements [`types::AlphameticSolver`]. The modules are
//! ordered roughly from slowest / most-naive to fastest / most-derived,
//! so reading them top-to-bottom traces a progression from "textbook
//! nested loops" to "constraint derivation with zero runtime search":
//!
//! 1. [`naive`] — baseline: nested loops, `slice.contains` membership.
//! 2. [`imperative`] — same shape as `naive` but with an O(1) [`utils::DigitSet`] bitmask.
//! 3. [`monadic`] — `Iterator::flat_map` expressed as explicit monadic bind.
//! 4. [`monadic_syntax`] — same search, cleaned up with the [`mdo!`] macro.
//! 5. [`generator`] — imperative-looking code, lazy output via `genawaiter` coroutines.
//! 6. [`parallel`] — `rayon` parallelization of the bitmasked search.
//! 7. [`z3_solver`] — encode the puzzle as SMT constraints and let Z3 solve.
//! 8. [`optimal`] — column-wise backtracking with carry propagation; fastest runtime search.
//! 9. [`analytic`] — O(1): the derivation is done at author-time, not run-time.
//! 10. [`fp_library`] — *(scaffold)* higher-kinded abstraction over the monad via `rust-fp-library`.
//!
//! The macro [`mdo!`] is defined in [`monad_macro`].

pub mod analytic;
pub mod constants;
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
pub mod types;
pub mod utils;
pub mod z3_solver;
