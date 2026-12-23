//! Analytic solver: the search was done by hand, so none happens at runtime.
//!
//! The puzzle has one solution, and column arithmetic on paper is enough to
//! find it. The derivation is below; the code only checks that the caller made
//! the solution's digits available, then returns it. A smaller set of digits
//! can never add a solution, only rule this one out.
//!
//! This is the lower bound for the comparison. The gap between it and
//! [`OptimalSolver`](crate::optimal::OptimalSolver) is what running even a
//! well-pruned search costs.
//!
//! The derivation is also machine-checked, step by step, by Verus: see
//! `proofs/uniqueness.rs`.
//!
//! # What to notice
//!
//! - **It is a constant, but not a trick.** The program is short because the
//!   thinking happened elsewhere. The risk moves too: a mistake in the
//!   derivation would be a wrong answer that no code here could detect.
//! - **It still reads its input.** The answer needs eight particular digits. If
//!   one is missing there is no solution, and returning the constant regardless
//!   would be a bug.
//! - **It does not generalize.** [`Z3Solver`](crate::z3_solver::Z3Solver) can be
//!   given another puzzle by changing its rules. This would have to be worked
//!   out again.
//!
//! # Derivation
//!
//! Try each step yourself before you read its explanation. The bold text is what
//! to prove.
//!
//! ```text
//!           S E N D
//!         + M O R E
//!         ---------
//!         M O N E Y
//! ```
//!
//! Let `c1..c4 ∈ {0, 1}` be the carries out of the units, tens, hundreds and
//! thousands columns. The column equations are:
//!
//! ```text
//!   units:         D + E         = Y + 10·c1
//!   tens:          N + R + c1    = E + 10·c2
//!   hundreds:      E + O + c2    = N + 10·c3
//!   thousands:     S + M + c3    = O + 10·c4
//!   ten-thousands:                 c4 = M
//! ```
//!
//! 1. **`M = 1`.** From the ten-thousands column `c4 = M`. Since `M` is a
//!    leading digit (`M ≠ 0`) and `c4 ∈ {0, 1}`, we get `M = 1`.
//!
//! 2. **`O = 0`.** Thousands: `S + 1 + c3 = O + 10`, so `S + c3 = O + 9`.
//!    With `S ≤ 9` and `c3 ≤ 1`, the left side is at most `10`, forcing
//!    `O ∈ {0, 1}`. But `M = 1` is taken, so `O = 0`.
//!
//! 3. **`c3 = 0`, `S = 9`, `c2 = 1`, `N = E + 1`.** Hundreds now reads
//!    `E + c2 = N + 10·c3`. If `c3 = 1` then `N = E + c2 - 10`, which
//!    requires `E = 9` and `N = 0`, but `O = 0` is taken. So `c3 = 0`,
//!    and from step 2 `S = 9`. Hundreds becomes `E + c2 = N`; distinctness
//!    (`N ≠ E`) forces `c2 = 1` and `N = E + 1`.
//!
//! 4. **`R = 8`, `c1 = 1`.** Tens: `N + R + c1 = E + 10·c2 = E + 10`.
//!    Substituting `N = E + 1` gives `R + c1 = 9`. Either `(R = 9, c1 = 0)`,
//!    which is impossible because `S = 9` is taken, or `(R = 8, c1 = 1)`.
//!
//! 5. **Enumerate `(E, N, D, Y)` from the units column.** Units:
//!    `D + E = Y + 10`, so `Y = D + E - 10` with `D + E ≥ 10`. Taken
//!    digits are `{0, 1, 8, 9}`. Remaining pool for `{E, N, D, Y}` is
//!    `{2, 3, 4, 5, 6, 7}`, with `N = E + 1`:
//!
//!    | `E` | `N` | required `D ≥ 10 - E` | valid `(D, Y)` from `{2..7}` |
//!    | :-: | :-: | :-: | :-- |
//!    | 2 | 3 | 8 | none: the pool stops at 7 |
//!    | 3 | 4 | 7 | `D = 7 → Y = 0` (taken) |
//!    | 4 | 5 | 6 | `D = 6 → Y = 0`, `D = 7 → Y = 1` (both taken) |
//!    | **5** | **6** | **5** | **`D = 7 → Y = 2`** ✓ |
//!    | 6 | 7 | 4 | `D = 4 → Y = 0`, `D = 5 → Y = 1` (both taken; 6 and 7 are used by `E` and `N`) |
//!    | 7 | 8 | 3 | none: `N = 8` is taken |
//!
//!    Unique solution: `E = 5, N = 6, D = 7, Y = 2`.
//!
//! Final assignment: `S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2`
//!   →  `9567 + 1085 = 10652`.

use std::convert::Infallible;

use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::DigitSet;

/// The unique solution, as derived above.
const SOLUTION: Solution = Solution::new(9567, 1085, 10652);

/// The digits [`SOLUTION`] assigns to its letters.
const SOLUTION_DIGITS: DigitSet = DigitSet::empty()
    .insert(Digit::Nine) // S
    .insert(Digit::Five) // E
    .insert(Digit::Six) // N
    .insert(Digit::Seven) // D
    .insert(Digit::One) // M
    .insert(Digit::Zero) // O
    .insert(Digit::Eight) // R
    .insert(Digit::Two); // Y

/// Solver that returns the pre-derived unique solution without searching.
pub struct AnalyticSolver;

impl AlphameticSolver for AnalyticSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let available: DigitSet = digits.as_slice().iter().copied().collect();
        Ok(if available.is_superset(SOLUTION_DIGITS) {
            vec![SOLUTION]
        } else {
            vec![]
        })
    }

    fn name(&self) -> &'static str {
        "Analytic"
    }
}
