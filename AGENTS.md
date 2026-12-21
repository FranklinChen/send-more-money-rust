# Contributor guide

For anyone changing this repository, human or coding agent. `README.md` introduces the project and `PERFORMANCE.md` holds the measurements.

## What this project is for

A Rust library that solves `SEND + MORE = MONEY` in many paradigms, to compare them. **It is a teaching comparison, so each solver is a control in an experiment.** A change that makes a solver faster but blurs what it demonstrates is a regression.

The comparisons that must keep differing in only one respect:

| Pair | The one difference |
| :--- | :--- |
| `naive`, `imperative` | Array scan or `DigitSet` bitmask |
| `naive`, `monadic` | Loops or `flat_map`; both scan arrays |
| `monadic`, `monadic_syntax` | Handwritten closures or the `mdo!` macro |
| `imperative`, `generator` | Plain loops or a coroutine |
| `imperative`, `parallel` | One thread or `rayon` |

So do not give `naive` or the monadic solvers a `DigitSet`, and do not add pruning to any solver in this table. `optimal` is the place for algorithmic improvements.

## Commands

The build needs Z3 4.13.3 or later: `brew install z3` on macOS, `apt install libz3-dev` on Ubuntu 26.04.

```bash
cargo test                                        # everything, including doctests
cargo test --test solutions optimal               # one solver
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo bench                                       # time every solver
cargo bench -- bench_optimal                      # time one solver
```

CI (`.github/workflows/rust.yml`) runs the tests and all three lint commands, and runs each benchmark once without timing it. All of it must pass.

## Architecture

Every solver is a unit struct implementing `AlphameticSolver` (`src/types.rs`):

```rust
pub trait AlphameticSolver: Send + Sync {
    type Error: Error + Send + Sync + 'static;
    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Self::Error>;
    fn name(&self) -> &'static str;
}
```

`solve` returns every solution that uses only the given digits. `digits` may be any subset, in any order, but `DistinctDigits` guarantees that none repeats. A solver that assumes all ten digits are present is wrong, and the tests will catch it.

`Error` says how a solver can fail. All the native solvers use `Infallible`, so the compiler guarantees that they always answer, and callers can write `let Ok(solutions) = ...` with no error case. `Z3Solver` uses `Z3Error`, because Z3 may give up. An incomplete list must be an error, never a short `Ok`.

| File | Contents |
| :--- | :--- |
| `src/lib.rs` | The solvers in reading order |
| `src/types.rs` | `Digit`, `DistinctDigits`, their errors, `MoneyValue`, `Solution`, `AlphameticSolver` |
| `src/utils.rs` | `to_money_value` and the `DigitSet` bitmask |
| `src/monad_macro.rs`, `src/iter_monad.rs` | The `mdo!` macro and the functions it relies on |
| `src/<solver>.rs` | One solver each; the module documentation says what it demonstrates |
| `tests/solutions.rs` | Every solver on the full puzzle and on all 1024 digit subsets |
| `tests/proptests.rs` | Random digit orderings, `Digit`, `DistinctDigits`, `DigitSet` and `to_money_value` |
| `tests/mdo.rs` | `mdo!` syntax beyond what `monadic_syntax` uses |
| `benches/bench.rs` | One benchmark per solver |

Things that are easy to get wrong:

- **`mdo!` arm order.** `macro_rules!` takes the first arm that matches, and `when (x)` also parses as a function call. The `when` arm must stay ahead of the bare-expression arm.
- **`fp_library` is meant to be unimplemented.** It is an exercise, behind a cargo feature of the same name. Do not fill it in unless asked. Until then `solve` returns an error.

## Changing a solver

1. Keep the module documentation true. It states what the solver demonstrates.
2. Run `cargo bench` on an otherwise idle machine, and compare with the numbers from before the change.
3. If the results moved, update `PERFORMANCE.md`: the table, the explanations and the machine description. Keep timings out of source comments and `README.md`, apart from the README's one-sentence summary, so that they cannot go stale.

## Adding a solver

1. Implement `AlphameticSolver` in a new module, and decide which existing solver is its control.
2. Declare it in `src/lib.rs` and add it to the reading order there.
3. Add a `#[case::name(...)]` row to **both** tests in `tests/solutions.rs`.
4. Add a `bench_name` function to `benches/bench.rs`.
5. Add a row to the tables in `README.md` and `PERFORMANCE.md`.

## Style

- Never panic, in tests either: return errors, and have fallible tests return `Result`. Clippy rejects `unwrap`, `expect` and `panic!`.
- Do not set `rust-version` in `Cargo.toml`. The project targets current stable Rust, and a minimum version makes Cargo hold back dependencies.
- Commit `Cargo.lock`, so that CI and benchmarks use known dependency versions.
- Use newtypes and enums in place of bare primitives and strings.
- Fix a bug by first writing a test that fails because of it.
- Write prose and comments without em dashes or en dashes.
- Use the latest major version of each GitHub Action, looked up when you edit the workflow.
