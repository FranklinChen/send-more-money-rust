//! Scaffold for a solver built on the [`fp-library`] typeclass hierarchy.
//!
//! **Unimplemented on purpose:** the body is left as an exercise. `solve`
//! returns [`Unimplemented`], and this solver is not in the tests or benchmarks.
//!
//! # What it is meant to show
//!
//! [`MonadicSolver`] and [`MonadicSyntaxSolver`] are both tied to one concrete
//! monad, `Iterator`. Suppose you want to write the search once, and choose the
//! monad later: `Vec` for every solution, or `Option` for just one. You would
//! like to write a function that is generic over the container itself:
//!
//! ```text
//! fn search<M: Monad>(digits: M<Digit>) -> M<Solution>    // Not legal Rust
//! ```
//!
//! Here `M` stands for `Vec` or `Option`, not for `Vec<Digit>`. A type parameter
//! that itself takes a parameter is called *higher-kinded*, and Rust does not
//! have them.
//!
//! `fp-library` works around this with the *Brand* pattern, also called
//! type-level defunctionalization. An ordinary type, such as `VecBrand`, stands
//! for "`Vec`, still waiting for its item type". A trait then maps the brand and
//! an item type to the real `Vec<Item>`. A brand is an ordinary type, so it can
//! be an ordinary type parameter.
//!
//! # The exercise
//!
//! Choose how to model the search:
//!
//! - Nested `Monad::bind` calls on `VecBrand`. This mirrors `monadic.rs` and is
//!   the more faithful translation of the Haskell idiom.
//! - A `Foldable::fold` that threads the remaining digits through as state,
//!   which avoids the nesting.
//!
//! Start with the three-letter puzzle in `docs/guide.md` before trying eight
//! letters.
//!
//! When it works, replace [`Unimplemented`] with `Infallible`. Then follow
//! "Adding a solver" in `AGENTS.md`, putting `#[cfg(feature = "fp_library")]` on
//! each new test case and benchmark.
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
