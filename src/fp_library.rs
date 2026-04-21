//! Solver expressed via the [`fp-library`] typeclass hierarchy
//! (upstream repo: [`nothingnesses/rust-fp-library`]).
//!
//! **Pedagogical purpose.** The existing [`MonadicSolver`] uses
//! `Iterator::flat_map` directly, and [`MonadicSyntaxSolver`] wraps
//! that in a custom `mdo!` macro — but both bake in the concrete
//! `Iterator` monad. `rust-fp-library` demonstrates how to abstract
//! over the monad *itself* in Rust, using the **Brand pattern**
//! (type-level defunctionalization) to fake higher-kinded types on
//! stable.
//!
//! Once the body below is filled in with `Monad::bind` / `Foldable`
//! calls on `VecBrand`, the same structure could in principle be
//! retargeted at `OptionBrand`, `ResultErrAppliedBrand`, etc., by
//! changing a single type parameter.
//!
//! [`fp-library`]: https://crates.io/crates/fp-library
//! [`nothingnesses/rust-fp-library`]: https://github.com/nothingnesses/rust-fp-library
//! [`MonadicSolver`]: crate::monadic::MonadicSolver
//! [`MonadicSyntaxSolver`]: crate::monadic_syntax::MonadicSyntaxSolver
//!
//! ---
//!
//! ## TODO (learning-mode slot, ~5–10 lines of real code)
//!
//! This file is deliberately left **unimplemented**. The interesting
//! design choice is:
//!
//! > Should the permutation search be modelled as **nested `Monad::bind`**
//! > calls on `VecBrand` (mirroring `monadic.rs` but routed through the
//! > library's `Monad` trait), or as a single **`Foldable::fold`**
//! > traversal that threads the remaining-digits state?
//!
//! The `bind`-style version is the more faithful translation of the
//! Haskell list-comprehension idiom; the `fold`-style version avoids
//! nesting and makes the "state thread" explicit.
//!
//! Once implemented, wire the solver into:
//!
//! - `src/lib.rs` — already declared below via `pub mod fp_library;`.
//! - `tests/solutions.rs` — add an `#[case::fp_library(Box::new(FpLibrarySolver))]` row.
//! - `benches/bench.rs` — add a `bench_fp_library` function.
//! - `README.md` / `PERFORMANCE.md` — add a row with the measured median.
//!
//! Until then `solve()` returns `vec![]` so `cargo test` still passes;
//! the solver is intentionally **not** yet wired into the integration
//! test or benchmark harness.
//!
//! This module is gated behind the `fp_library` cargo feature so the
//! `fp-library` crate isn't compiled into the default build. Enable it
//! with `cargo build --features fp_library` (or `cargo test --features
//! fp_library`) once you start filling in the TODO below.

use crate::types::{AlphameticSolver, Digit, Solution};

/// Solver built on `fp-library`'s `Monad` / `Foldable` traits.
///
/// **Unimplemented** — see the module-level TODO.
pub struct FpLibrarySolver;

impl AlphameticSolver for FpLibrarySolver {
    fn solve(&self, _digits: &[Digit]) -> Vec<Solution> {
        // TODO: implement using `fp_library` — pick `bind`-nesting
        //       on `VecBrand` or a `Foldable::fold` traversal. Return
        //       the matching `Solution`s.
        vec![]
    }

    fn name(&self) -> &'static str {
        "FpLibrary (unimplemented)"
    }
}
