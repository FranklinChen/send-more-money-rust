//! Scaffold for a solver built on the [`fp-library`] typeclass hierarchy.
//!
//! **Unimplemented on purpose:** the body is left as an exercise. `solve`
//! returns [`Unimplemented`], and this solver is not in the tests or benchmarks.
//!
//! ## What it is meant to show
//!
//! [`MonadicSolver`] and [`MonadicSyntaxSolver`] are both tied to one concrete
//! monad, `Iterator`. `fp-library` abstracts over the monad *itself*, using the
//! Brand pattern (type-level defunctionalization) to imitate higher-kinded
//! types on stable Rust.
//!
//! ## The exercise
//!
//! Choose how to model the search:
//!
//! - Nested `Monad::bind` calls on `VecBrand`. This mirrors `monadic.rs` and is
//!   the more faithful translation of the Haskell idiom.
//! - A `Foldable::fold` that threads the remaining digits through as state,
//!   which avoids the nesting.
//!
//! When it works, replace [`Unimplemented`] with `Infallible`. Then follow "Adding a solver" in `AGENTS.md`, putting
//! `#[cfg(feature = "fp_library")]` on each new test case and benchmark.
//!
//! The module sits behind the `fp_library` cargo feature so that default builds
//! do not compile the `fp-library` crate. Enable it with
//! `cargo build --features fp_library`.
//!
//! [`fp-library`]: https://crates.io/crates/fp-library
//! [`MonadicSolver`]: crate::monadic::MonadicSolver
//! [`MonadicSyntaxSolver`]: crate::monadic_syntax::MonadicSyntaxSolver

use crate::types::{AlphameticSolver, DistinctDigits, Solution};
// Nothing uses the crate yet. Importing it anyway keeps the feature honest: the
// scaffold stops building if the dependency does. Drop this once it is used.
use ::fp_library as _;
use thiserror::Error;

/// The error [`FpLibrarySolver`] returns until someone completes the exercise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("the fp-library solver is an exercise that has not been implemented")]
pub struct Unimplemented;

/// Solver built on `fp-library`'s typeclass traits.
///
/// **Unimplemented:** see the module documentation.
pub struct FpLibrarySolver;

impl AlphameticSolver for FpLibrarySolver {
    type Error = Unimplemented;

    fn solve(&self, _digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Unimplemented> {
        // TODO: implement with `fp_library`, as described above.
        Err(Unimplemented)
    }

    fn name(&self) -> &'static str {
        "FpLibrary (unimplemented)"
    }
}
