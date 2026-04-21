use divan::Bencher;
use send_more_money::analytic::AnalyticSolver;
use send_more_money::constants::DIGITS;
use send_more_money::generator::GeneratorSolver;
use send_more_money::imperative::ImperativeSolver;
use send_more_money::monadic::MonadicSolver;
use send_more_money::monadic_syntax::MonadicSyntaxSolver;
use send_more_money::naive::NaiveSolver;
use send_more_money::optimal::OptimalSolver;
use send_more_money::parallel::ParallelSolver;
use send_more_money::types::AlphameticSolver;
use send_more_money::z3_solver::Z3Solver;

fn main() {
    divan::main();
}

#[divan::bench]
fn bench_naive(bencher: Bencher) {
    bencher.bench(|| NaiveSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_imperative(bencher: Bencher) {
    bencher.bench(|| ImperativeSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_analytic(bencher: Bencher) {
    bencher.bench(|| AnalyticSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_monadic(bencher: Bencher) {
    bencher.bench(|| MonadicSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_monadic_syntax(bencher: Bencher) {
    bencher.bench(|| MonadicSyntaxSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_parallel(bencher: Bencher) {
    bencher.bench(|| ParallelSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_optimal(bencher: Bencher) {
    bencher.bench(|| OptimalSolver.solve(&DIGITS))
}

#[divan::bench]
fn bench_z3(bencher: Bencher) {
    bencher.bench(|| Z3Solver.solve(&DIGITS))
}

#[divan::bench]
fn bench_generator(bencher: Bencher) {
    bencher.bench(|| GeneratorSolver.solve(&DIGITS))
}
