# Performance

Measured with `cargo bench` (divan) on Apple M1 Max. Numbers are rough order-of-magnitude guides — rerun `cargo bench` for fresh figures on your hardware.

| Solver | Strategy | Median time | Speedup vs. naive baseline |
| :--- | :--- | ---: | ---: |
| `AnalyticSolver` | No runtime search — constraint derivation at author-time | **~3 ns** | ~1,800,000× |
| `OptimalSolver` | Column-wise backtracking with carry propagation | ~600 ns | ~9,000× |
| `ParallelSolver` | `rayon` over outer two letters | ~850 µs | ~6× |
| `ImperativeSolver` | Nested loops + `DigitSet` bitmask | ~5.5 ms | ~1× |
| `NaiveSolver` | Nested loops + `slice.contains` | *(baseline)* | 1× |
| `GeneratorSolver` | `genawaiter` coroutines, bitmask | ~6.4 ms | ~0.9× |
| `Z3Solver` | SMT constraint solving | ~10 ms | ~0.5× |
| `MonadicSyntaxSolver` | `mdo!` macro over `Iterator` monad | ~11 ms | ~0.5× |
| `MonadicSolver` | Explicit `Iterator::flat_map` chains | ~11 ms | ~0.5× |
| `FpLibrarySolver` | *(scaffold — not yet implemented; enable with `--features fp_library`)* | — | — |

## What the gaps teach

- **`Naive` → `Imperative`** (same paradigm, different data structure): isolates the `O(n)` vs. `O(1)` membership cost.
- **`Imperative` → `Monadic`** (same data-structure goal, different paradigm): isolates the cost of closure nesting and re-iterating digit slices.
- **`Monadic` → `MonadicSyntax`**: nearly identical numbers confirm that the `mdo!` macro is a zero-cost ergonomic wrapper.
- **`Imperative` → `Parallel`**: upper bound on what thread-level parallelism adds when the inner loop is already small.
- **`Imperative` → `Optimal`**: upper bound on what domain-specific pruning adds over brute force.
- **`Optimal` → `Analytic`**: residual cost of *running* a search loop at all.
