# Solve `SEND + MORE = MONEY` in Rust, many ways

[![CI](https://github.com/FranklinChen/send-more-money-rust/actions/workflows/rust.yml/badge.svg)](https://github.com/FranklinChen/send-more-money-rust/actions/workflows/rust.yml)

```text
    S E N D
+   M O R E
-----------
  M O N E Y
```

Give each letter a different digit so that the sum is correct, with no leading zeros. There is exactly one answer: `9567 + 1085 = 10652`.

This project solves the puzzle in nine programming styles, from nested loops to a constraint solver, to compare how they read and what they cost. A tenth is left as an exercise. It was inspired by Mark Dominus's blog post [The list monad in Perl and Python](https://blog.plover.com/prog/monad-search-2.html).

## The solvers

This is the order to read them in. Each one is a module in `src/` whose documentation explains what it demonstrates.

| Solver | How it works | What it shows |
| :--- | :--- | :--- |
| [Naive](src/naive.rs) | Nested loops, membership by array scan | The baseline |
| [Imperative](src/imperative.rs) | The same loops with a bitmask set | The effect of the data structure alone |
| [Monadic](src/monadic.rs) | `Iterator::flat_map` as the list monad | The effect of the paradigm alone; the closest match to the blog post |
| [Monadic Syntax](src/monadic_syntax.rs) | The same, written with an `mdo!` macro | Haskell-style `do`-notation at no runtime cost |
| [Generator](src/generator.rs) | `genawaiter` coroutines | Code that looks like loops but yields lazily |
| [Parallel](src/parallel.rs) | `rayon` over the two outer letters | What more cores buy |
| [Z3](src/z3_solver.rs) | Constraints given to an SMT solver | Describing the problem instead of searching |
| [Optimal](src/optimal.rs) | Column-by-column backtracking with carries | What pruning buys |
| [Analytic](src/analytic.rs) | Solved by hand, answer returned directly | The lower bound: no search |
| [FpLibrary](src/fp_library.rs) | *Not implemented* | An exercise: abstract over the monad itself with [`fp-library`](https://crates.io/crates/fp-library) |

Pruning beats everything else by a wide margin: Optimal is tens of thousands of times faster than the baseline, while using every core gains about 8x. See [PERFORMANCE.md](PERFORMANCE.md) for the measurements.

## Usage

You need stable Rust and the [Z3](https://github.com/Z3Prover/z3) library, version 4.13.3 or later. Install Z3 with `brew install z3` on macOS or `apt install libz3-dev` on Ubuntu 26.04.

```bash
cargo test                # run all tests
cargo bench               # time every solver
cargo doc --open          # read the module documentation
```

All solvers share one trait:

```rust
use send_more_money::optimal::OptimalSolver;
use send_more_money::types::{AlphameticSolver, DistinctDigits};

let Ok(solutions) = OptimalSolver.solve(DistinctDigits::ALL);
for solution in solutions {
    println!("{} + {} = {}", solution.send, solution.more, solution.money);
}
```

There is no error case to handle because `OptimalSolver` cannot fail, and its error type says so. Only `Z3Solver` can fail: Z3 may give up without an answer.

If the build cannot find Z3, set `Z3_SYS_Z3_HEADER` to the path of `z3.h` and `Z3_LIBRARY_PATH_OVERRIDE` to the directory containing the library.

## Contributing

[AGENTS.md](AGENTS.md) describes the architecture and conventions, for people and coding agents alike.

## License

MIT
