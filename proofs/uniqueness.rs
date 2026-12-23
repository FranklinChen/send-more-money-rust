//! Machine-checked proof that `SEND + MORE = MONEY` has exactly one solution.
//!
//! `src/analytic.rs` derives the solution by hand, in prose. This file states
//! the same derivation in [Verus](https://github.com/verus-lang/verus), which
//! checks every step. Nothing is searched or run: Verus proves the theorem for
//! all assignments of integers to letters.
//!
//! New to Verus? Read `proofs/warm_up.rs` first. It proves the same kind of
//! theorem about a smaller puzzle, and explains the notation.
//!
//! Verus would accept the main theorem with an empty body, because a puzzle this
//! small is within reach of its solver. The steps are written out for people.
//! Verus still checks each one, so the explanation cannot be wrong.
//!
//! This is not part of the crate, and `cargo build` ignores it. Check it with:
//!
//! ```text
//! verus --crate-type=lib proofs/uniqueness.rs
//! ```

use vstd::prelude::*;

verus! {

/// One value for each letter of the puzzle.
pub struct Letters {
    pub s: int,
    pub e: int,
    pub n: int,
    pub d: int,
    pub m: int,
    pub o: int,
    pub r: int,
    pub y: int,
}

pub open spec fn is_digit(x: int) -> bool {
    0 <= x <= 9
}

/// The rules of the puzzle. This is what the theorems below are about, so it is
/// the part to read with care: Verus checks proofs, not whether these are the
/// right rules.
pub open spec fn solves(l: Letters) -> bool {
    // Each letter is a digit.
    &&& is_digit(l.s) && is_digit(l.e) && is_digit(l.n) && is_digit(l.d)
    &&& is_digit(l.m) && is_digit(l.o) && is_digit(l.r) && is_digit(l.y)
    // No two letters are equal.
    &&& l.s != l.e && l.s != l.n && l.s != l.d && l.s != l.m && l.s != l.o && l.s != l.r && l.s != l.y
    &&& l.e != l.n && l.e != l.d && l.e != l.m && l.e != l.o && l.e != l.r && l.e != l.y
    &&& l.n != l.d && l.n != l.m && l.n != l.o && l.n != l.r && l.n != l.y
    &&& l.d != l.m && l.d != l.o && l.d != l.r && l.d != l.y
    &&& l.m != l.o && l.m != l.r && l.m != l.y
    &&& l.o != l.r && l.o != l.y
    &&& l.r != l.y
    // Leading digits are not zero.
    &&& l.s != 0 && l.m != 0
    // SEND + MORE = MONEY
    &&& (1000 * l.s + 100 * l.e + 10 * l.n + l.d) + (1000 * l.m + 100 * l.o + 10 * l.r + l.e)
        == 10000 * l.m + 1000 * l.o + 100 * l.n + 10 * l.e + l.y
}

/// 9567 + 1085 = 10652
pub open spec fn solution() -> Letters {
    Letters { s: 9, e: 5, n: 6, d: 7, m: 1, o: 0, r: 8, y: 2 }
}

/// The carry out of a column whose digits and incoming carry add up to `sum`.
pub open spec fn carry(sum: int) -> int {
    if sum >= 10 { 1 } else { 0 }
}

/// The solution obeys the rules. Without this, `solution_is_unique` could hold
/// merely because no assignment obeys them.
pub proof fn solution_exists()
    ensures
        solves(solution()),
{
}

/// Any assignment that obeys the rules is the solution.
///
/// The numbered steps are those of the derivation in `src/analytic.rs`.
pub proof fn solution_is_unique(l: Letters)
    requires
        solves(l),
    ensures
        l == solution(),
{
    let c1 = carry(l.d + l.e);
    let c2 = carry(l.n + l.r + c1);
    let c3 = carry(l.e + l.o + c2);
    let c4 = carry(l.s + l.m + c3);

    // The column equations, from the units up.
    assert(l.d + l.e == l.y + 10 * c1);
    assert(l.n + l.r + c1 == l.e + 10 * c2);
    assert(l.e + l.o + c2 == l.n + 10 * c3);
    assert(l.s + l.m + c3 == l.o + 10 * c4);
    assert(c4 == l.m);

    // Step 1: M is a carry, and it is not zero.
    assert(l.m == 1);
    // Step 2: O is at most 1, and 1 is taken.
    assert(l.o == 0);
    // Step 3: the hundreds column.
    assert(c3 == 0);
    assert(l.s == 9);
    assert(c2 == 1 && l.n == l.e + 1);
    // Step 4: the tens column, where 9 is taken.
    assert(l.r == 8 && c1 == 1);
    // Step 5: the units column leaves one choice.
    assert(l.e == 5 && l.d == 7 && l.y == 2);
}

} // verus!
