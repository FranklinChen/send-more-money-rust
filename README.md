# Solve `SEND+MORE=MONEY` puzzle in Rust

![CI](https://github.com/FranklinChen/send-more-money-rust/actions/workflows/rust.yml/badge.svg)

A comprehensive exploration of different programming paradigms in Rust, using the classic "SEND + MORE = MONEY" alphametic puzzle as a benchmark. Inspired by mjd's [blog post](http://blog.plover.com/prog/monad-search-2.html).

## Project Overview

This project implements the solution in ten distinct ways, from textbook-naive nested loops, through monadic / generator / SMT / parallel variants, up to an analytic derivation that performs no runtime search at all.

### Key Modernizations
- **Rust 2024 Edition:** Leveraging the latest stable language features.
- **Type Safety (Anti-Primitive Obsession):** Replaced raw primitives with `Digit`, `MoneyValue`, and `DigitSet` newtypes to ensure domain correctness at compile time.
- **Unified Interface:** All solvers implement the `AlphameticSolver` trait for consistent usage, testing, and benchmarking.
- **Generator-based Lazy Iteration:** Using `genawaiter` to provide a modern, efficient, and readable alternative to manual monadic chaining.
- **Higher-Kinded Abstraction (Scaffold):** A `FpLibrarySolver` module is wired in using [`fp-library`](https://crates.io/crates/fp-library)'s Brand-pattern HKT encoding — the actual monadic body is left as a learning exercise.
- **Performance Optimization:**
    - **Bitmasks:** O(1) set operations using a `u16` bitmask for digit tracking.
    - **Parallelism:** Multi-core solving using `rayon`.
    - **Analytic Derivation:** Constraint-derived closed-form solver with zero runtime search.
- **Modern Infrastructure:** Statistical analysis with `divan`, property-based testing with `proptest`, and automated CI via GitHub Actions.

## The Solvers

Reading `src/lib.rs` top-to-bottom traces a progression from textbook brute force to zero-runtime-search:

| Solver | Strategy | Lesson |
| :--- | :--- | :--- |
| **Naive** | Nested loops + `slice.contains` | Baseline: the literal translation of the blog post. |
| **Imperative** | Same shape, `DigitSet` bitmask | Isolates the cost of `O(n)` vs. `O(1)` membership. |
| **Monadic** | `Iterator::flat_map` as list monad | Cost of closure nesting + functional style. |
| **Monadic Syntax** | `mdo!` macro over the same monad | Syntax sugar only — zero-cost ergonomic wrapper. |
| **Generator** | `genawaiter` coroutines | Imperative ergonomics, lazy semantics. |
| **Parallel** | `rayon` over outer letters | What thread-level parallelism buys. |
| **Z3 Solver** | SMT / constraint solving | Describe, don't search. |
| **Optimal** | Column-wise backtracking + carries | Fastest solver that actually *searches*. |
| **Analytic** | Pencil-and-paper derivation, hardcoded | The lower bound: no runtime search at all. |
| **FpLibrary** *(scaffold)* | HKT via Brand pattern (`fp-library`) | Abstract over the monad itself — deliberately left as a TODO. |

## Performance Comparison

See [PERFORMANCE.md](./PERFORMANCE.md) for the full table and what each gap teaches. Rerun `cargo bench` for fresh numbers on your hardware.

## Getting Started

### Prerequisites
- **Rust Stable:** (Edition 2024 requires Rust 1.85+)
- **Z3:** Required for the Z3 solver implementation (`brew install z3` on macOS).

### Build & Test
```bash
cargo build
cargo test
```

### Run Benchmarks
```bash
cargo bench
```

## License
MIT
