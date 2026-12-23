# Performance

Median time for one complete `solve` over all ten digits, fastest first.

| Solver | Median time | Compared with Naive |
| :--- | ---: | ---: |
| Analytic | 6 ns | about 570,000x faster |
| Optimal | 47 ns | about 70,000x faster |
| Parallel | 0.40 ms | 8x faster |
| Naive | 3.3 ms | baseline |
| Imperative | 3.4 ms | the same |
| Generator | 3.8 ms | 1.1x slower |
| Z3 | 5.1 ms | 1.5x slower |
| Monadic Syntax | 15.6 ms | 4.7x slower |
| Monadic | 15.8 ms | 4.7x slower |

Measured on 2026-12-21 with `cargo bench` on an Apple M4 Max (12 performance and 4 efficiency cores), macOS 27.3, Rust 1.100.1 and Z3 5.5.0. Each figure is the middle one of three runs. The machine was in ordinary desktop use, so treat small differences as noise: most medians agreed within about 4% between runs, but Optimal varied by 11% and Parallel by 26%. FpLibrary is not implemented, so it is not measured.

## Try to predict it

Before you read on, cover the table and rank the nine solvers. Which changes do you expect to matter: the data structure, the notation, laziness, 16 cores, or pruning? Most people are surprised at least once.

## Where the time goes

Two counts explain the largest differences in the table:

| | Naive | Optimal |
| :--- | ---: | ---: |
| Times the last check is reached | 1,451,520 | 20 |
| Time | 3.3 ms | 47 ns |
| Time per check | about 2.3 ns | about 2.4 ns |

Each check costs about the same. Optimal does not work faster. It does less, by a factor of about 70,000, and the running time follows. The close match is partly luck, because the two solvers also do different work on the way to each check. But the lesson is general: **count the work before you try to speed it up.**

## What the comparisons show

Each comparison changes one thing.

- **Naive and Imperative: the data structure.** Replacing the array scan with a bitmask makes no measurable difference here. The arrays hold at most seven bytes and their lengths are known at compile time, so the scan is already cheap. O(1) against O(n) says little when n is at most 7.
- **Naive and Monadic: the paradigm.** Both scan arrays, so the 4.7x gap is the cost of expressing the search as nested `flat_map` iterators. Do not compare Monadic with Imperative for this, because they also differ in data structure.
- **Monadic and Monadic Syntax: the notation.** The times are equal within the noise, as they should be: the macro expands to the same nesting.
- **Imperative and Generator: laziness.** Suspending and resuming a coroutine adds little, partly because the search yields only once.
- **Imperative and Parallel: cores.** Sixteen cores give about 8x.
- **Imperative and Optimal: pruning.** Checking each column as soon as its letters are known removes nearly all of the search. No other change comes close.
- **Optimal and Analytic: searching at all.** What remains for Analytic is checking which digits are available and allocating a one-element `Vec`.

Z3 has no single-variable partner. Its time includes building the constraints and proving that no second solution exists. Individual solves ranged from under 3 ms to over 10 ms.

## How it is measured

Run `cargo bench`, or `cargo bench -- bench_optimal` for one solver. Close other heavy programs first. The harness is [divan](https://github.com/nvzqz/divan), in `benches/bench.rs`. Three details matter if you change it:

- **One codegen unit.** `Cargo.toml` sets `codegen-units = 1` for benchmarks. With the default of 16, the compiler's choices about inlining depend on how the crate happens to be split. Monadic measured 8 ms or 19 ms with identical code, and Monadic and Monadic Syntax differed by more than 2x.
- **Large samples for the fast solvers.** The timer's resolution is about 41 ns. Timing one Analytic call at a time reports the timer and not the solver, so the harness times thousands of calls per sample.
- **`black_box` on the input.** The digits are a constant, and this stops the compiler from specializing a solver for them.
