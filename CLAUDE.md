# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Rust library that solves the `SEND + MORE = MONEY` alphametic puzzle in many paradigms to compare them. Edition 2024, MSRV 1.85. Inspired by mjd's [monad-search](http://blog.plover.com/prog/monad-search-2.html) post.

The ten solvers are ordered in `src/lib.rs` as a pedagogical progression from most-naive to lowest-cost: `naive` → `imperative` → `monadic` → `monadic_syntax` → `generator` → `parallel` → `z3_solver` → `optimal` → `analytic` → `fp_library` (scaffold). Each gap isolates a single variable (data structure, paradigm, parallelism, pruning) — preserving that separation matters more than shaving cycles.

## Commands

- Build: `cargo build`
- Tests (unit + integration + doctests): `cargo test`
- Single integration case: `cargo test --test solutions -- test_solvers::case_6_optimal` (`rstest` numbers cases `case_1_naive`, `case_2_imperative`, `case_3_monadic`, `case_4_monadic_syntax`, `case_5_parallel`, `case_6_optimal`, `case_7_z3`, `case_8_generator`, `case_9_analytic`)
- Proptest suite only: `cargo test --test proptests`
- Benchmarks (divan, stable toolchain): `cargo bench` — individual: `cargo bench -- bench_optimal`

Z3 is a runtime dependency of the `z3` crate and of `Z3Solver`; on macOS install via `brew install z3` before building.

## Architecture

Every solver implements `AlphameticSolver` (`src/types.rs`):

```rust
pub trait AlphameticSolver: Send + Sync {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution>;
    fn name(&self) -> &'static str;
}
```

This trait is the single integration point — `tests/solutions.rs` and `benches/bench.rs` iterate solvers polymorphically through it. Any new solver must be a unit struct implementing this trait and be wired into both files.

Domain types (`src/types.rs`, `src/utils.rs`) deliberately avoid primitive obsession: `Digit(u8)`, `MoneyValue(usize)`, `Solution { send, more, money }`, and `DigitSet(u16)` — a bitmask with O(1) `contains`/`insert` used by the faster solvers. The `naive.rs` and `monadic*` solvers deliberately **don't** use `DigitSet` — they check membership with `slice.contains` so the benchmark table can isolate the data-structure cost from the paradigm cost.

Solver modules (all under `src/`, re-exported by `lib.rs`). Each module-level `//!` doc explains which lesson it's meant to teach — preserve that framing when editing:

- `naive.rs` — textbook: nested loops + `slice.contains`. Matches mjd's blog post.
- `imperative.rs` — same shape as `naive`, `DigitSet` bitmask for membership.
- `monadic.rs` — `Iterator::flat_map` as an explicit list monad.
- `monadic_syntax.rs` + `monad_macro.rs` + `iter_monad.rs` — `mdo!` macro emulating Haskell `do`-notation; rewrites `x =<< iter; when cond; ret expr` into `flat_map`/`mzero`/`ret` calls. Modified from `rust-mdo`.
- `generator.rs` — `genawaiter` coroutines yielding solutions lazily with imperative-looking code.
- `parallel.rs` — `rayon` parallelization across the outer two letters.
- `z3_solver.rs` — encodes the puzzle as SMT constraints via the `z3` crate.
- `optimal.rs` — column-wise arithmetic backtracking with carries `c1..c4`; fastest *searching* solver.
- `analytic.rs` — O(1): the unique solution is derived in the source comments and returned directly.
- `fp_library.rs` — *scaffold*, gated behind the `fp_library` cargo feature (off by default, so the `fp-library` dep is not compiled). Depends on the `fp-library` crate (Brand-pattern HKT). `solve()` returns `vec![]` with a TODO; **not** yet wired into `tests/solutions.rs` or `benches/bench.rs`. When implementing, enable with `cargo build --features fp_library`, then add a `case_N_fp_library` to the rstest and a `bench_fp_library` to the bench file (both guarded with `#[cfg(feature = "fp_library")]`).

Shared constants are in `src/constants.rs` (`DIGITS: [Digit; 10]`).

Property tests (`tests/proptests.rs`) cross-check solvers by running them against random digit subsets and asserting they agree — so correctness regressions in any one solver surface as a divergence from the others.

## Conventions

- Keep solvers paradigm-pure: each solver is a **control** for a single variable. Rewriting `naive.rs` to use `DigitSet`, or `monadic.rs` to use bitmasks, destroys the comparison. Optimize `optimal.rs` / `parallel.rs` / `analytic.rs` instead.
- When touching a solver, re-run `cargo bench` — the benchmark gap between paradigms is a deliberate artifact of the project, not a bug to paper over. Update `PERFORMANCE.md` (not `README.md`) with fresh numbers.
- Adding a new solver: implement `AlphameticSolver`, add a `case_N_name` row to `tests/solutions.rs`, a `bench_name` function to `benches/bench.rs`, a `pub mod` entry in `lib.rs` (in progression order), and a row in both the README table and `PERFORMANCE.md`.
- Doctests live in `src/utils.rs` (and may be added elsewhere); `cargo test` runs them.
