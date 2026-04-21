//! Analytic (zero-search) solver.
//!
//! This solver performs no iteration or backtracking at runtime. The
//! `SEND + MORE = MONEY` puzzle has a **unique** solution that can be
//! derived with pencil-and-paper column arithmetic. That derivation lives
//! in the source comments below; the implementation simply returns it.
//!
//! Pedagogical purpose: demonstrate the **lower bound** of the cost
//! hierarchy. Once a problem is fully constrained at compile time,
//! runtime search collapses to `O(1)`. The jump from
//! [`OptimalSolver`](crate::optimal::OptimalSolver) (~600 ns of pruned
//! search) to this solver (a single `Vec` allocation) isolates the
//! residual cost of *running* a search loop at all.
//!
//! ## Derivation
//!
//! ```text
//!           S E N D
//!         + M O R E
//!         ---------
//!         M O N E Y
//! ```
//!
//! Let `c1..c4 ∈ {0, 1}` be the carries (units→tens→hundreds→thousands
//! →ten-thousands). The column equations are:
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
//!    With `S ≤ 9` and `c3 ≤ 1`, the LHS is at most `10`, forcing
//!    `O ∈ {0, 1}`. But `M = 1` is taken, so `O = 0`.
//!
//! 3. **`c3 = 0`, `S = 9`, `c2 = 1`, `N = E + 1`.** Hundreds now reads
//!    `E + c2 = N + 10·c3`. If `c3 = 1` then `N = E + c2 - 10`, which
//!    requires `E = 9` and `N = 0` — but `O = 0` is taken. So `c3 = 0`,
//!    and from step 2 `S = 9`. Hundreds becomes `E + c2 = N`; distinctness
//!    (`N ≠ E`) forces `c2 = 1` and `N = E + 1`.
//!
//! 4. **`R = 8`, `c1 = 1`.** Tens: `N + R + c1 = E + 10·c2 = E + 10`.
//!    Substituting `N = E + 1` gives `R + c1 = 9`. Either `(R = 9, c1 = 0)`
//!    — but `S = 9` is taken — or `(R = 8, c1 = 1)`.
//!
//! 5. **Enumerate `(E, N, D, Y)` from the units column.** Units:
//!    `D + E = Y + 10`, so `Y = D + E - 10` with `D + E ≥ 10`. Taken
//!    digits are `{0, 1, 8, 9}`. Remaining pool for `{E, N, D, Y}` is
//!    `{2, 3, 4, 5, 6, 7}`, with `N = E + 1`:
//!
//!    | `E` | `N` | required `D ≥ 10 - E` | valid `(D, Y)` from `{2..7}` |
//!    | :-: | :-: | :-: | :-- |
//!    | 2 | 3 | 8 | pool max is 7 — none |
//!    | 3 | 4 | 7 | `D = 7 → Y = 0` (taken) |
//!    | 4 | 5 | 6 | `D = 6 → Y = 0`, `D = 7 → Y = 1` (both taken) |
//!    | **5** | **6** | **5** | **`D = 7 → Y = 2`** ✓ |
//!    | 6 | 7 | 4 | `D ∈ {4, 5}` only (7 taken); `Y ∈ {0, 1}` — both taken |
//!    | 7 | 8 | — | `N = 8` taken |
//!
//!    Unique solution: `E = 5, N = 6, D = 7, Y = 2`.
//!
//! Final assignment: `S=9, E=5, N=6, D=7, M=1, O=0, R=8, Y=2`
//!   →  `9567 + 1085 = 10652`.

use crate::types::{AlphameticSolver, Digit, Solution};

/// Solver that returns the pre-derived unique solution with no runtime search.
pub struct AnalyticSolver;

impl AlphameticSolver for AnalyticSolver {
    fn solve(&self, _digits: &[Digit]) -> Vec<Solution> {
        vec![Solution::new(9567, 1085, 10652)]
    }

    fn name(&self) -> &'static str {
        "Analytic"
    }
}
