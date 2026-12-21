//! One benchmark per solver, in the progression order of `src/lib.rs`.
//!
//! Each measures a complete `solve` over all ten digits, including allocating
//! the result. Results and what they mean are in `PERFORMANCE.md`.

use divan::{Bencher, black_box};
use send_more_money::analytic::AnalyticSolver;
use send_more_money::generator::GeneratorSolver;
use send_more_money::imperative::ImperativeSolver;
use send_more_money::monadic::MonadicSolver;
use send_more_money::monadic_syntax::MonadicSyntaxSolver;
use send_more_money::naive::NaiveSolver;
use send_more_money::optimal::OptimalSolver;
use send_more_money::parallel::ParallelSolver;
use send_more_money::types::{AlphameticSolver, DistinctDigits};
use send_more_money::z3_solver::Z3Solver;

fn main() {
    divan::main();
}

/// Time one solver.
///
/// `black_box` hides the digits from the optimizer. They are a constant, so
/// without it the compiler could specialize a solver for them, or even compute
/// part of the answer at compile time. Divan already does the same for the
/// returned value.
fn bench_solver(bencher: Bencher, solver: impl AlphameticSolver) {
    bencher.bench(|| solver.solve(black_box(DistinctDigits::ALL)));
}

#[divan::bench]
fn bench_naive(bencher: Bencher) {
    bench_solver(bencher, NaiveSolver);
}

#[divan::bench]
fn bench_imperative(bencher: Bencher) {
    bench_solver(bencher, ImperativeSolver);
}

#[divan::bench]
fn bench_monadic(bencher: Bencher) {
    bench_solver(bencher, MonadicSolver);
}

#[divan::bench]
fn bench_monadic_syntax(bencher: Bencher) {
    bench_solver(bencher, MonadicSyntaxSolver);
}

#[divan::bench]
fn bench_generator(bencher: Bencher) {
    bench_solver(bencher, GeneratorSolver);
}

#[divan::bench]
fn bench_parallel(bencher: Bencher) {
    // The first use of rayon starts its thread pool. Do that before timing.
    let Ok(_) = ParallelSolver.solve(DistinctDigits::ALL);
    bench_solver(bencher, ParallelSolver);
}

#[divan::bench]
fn bench_z3(bencher: Bencher) {
    bench_solver(bencher, Z3Solver);
}

// The last two finish in nanoseconds, close to the timer's own resolution
// (about 41 ns on Apple silicon). A fixed, large sample size times many calls
// at once so that the result measures the solver and not the clock.

#[divan::bench(sample_size = 1000)]
fn bench_optimal(bencher: Bencher) {
    bench_solver(bencher, OptimalSolver);
}

#[divan::bench(sample_size = 10_000)]
fn bench_analytic(bencher: Bencher) {
    bench_solver(bencher, AnalyticSolver);
}
