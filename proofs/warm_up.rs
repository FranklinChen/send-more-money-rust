//! A first proof, on a puzzle small enough to hold in your head.
//!
//! ```text
//!       M E
//!   +   M E
//!   -------
//!     B E E
//! ```
//!
//! Read this before `proofs/uniqueness.rs`, which has the same structure. The
//! puzzle is the one used in `docs/guide.md`. Check this file with:
//!
//! ```text
//! verus --crate-type=lib proofs/warm_up.rs
//! ```
//!
//! Three kinds of thing appear in a Verus file:
//!
//! - A `spec fn` is a definition. It says what we mean, and never runs.
//! - A `proof fn` is a theorem. `requires` lists its assumptions, `ensures` its
//!   conclusions, and the body is the argument.
//! - `assert` is a step in the argument. Verus must be able to prove it, and may
//!   use it from then on. It is not a runtime check.
//!
//! The type `int` is a mathematical integer. It has no size limit, so there is
//! no overflow to think about.

use vstd::prelude::*;

verus! {

/// The rules of the puzzle.
pub open spec fn solves(m: int, e: int, b: int) -> bool {
    // Each letter is a digit, and leading digits are not zero.
    &&& 1 <= m <= 9 && 0 <= e <= 9 && 1 <= b <= 9
    // No two letters are equal.
    &&& m != e && m != b && e != b
    // ME + ME = BEE
    &&& (10 * m + e) + (10 * m + e) == 100 * b + 10 * e + e
}

/// 50 + 50 = 100 obeys the rules.
///
/// The body is empty because Verus can check this by calculation. The theorem
/// still matters: if no assignment obeyed the rules, the next theorem would be
/// true for a useless reason.
pub proof fn solution_exists()
    ensures
        solves(5, 0, 1),
{
}

/// Nothing else obeys the rules.
pub proof fn solution_is_unique(m: int, e: int, b: int)
    requires
        solves(m, e, b),
    ensures
        m == 5 && e == 0 && b == 1,
{
    // Units: E + E ends in the digit E, so E = 0.
    assert(e == 0);
    // Tens: M + M = 10·B, and B is a carry, so it is 1.
    assert(m == 5);
    // Hundreds: B is that carry.
    assert(b == 1);
}

} // verus!
