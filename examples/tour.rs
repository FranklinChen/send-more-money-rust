//! Run every solver once and show what it finds.
//!
//! ```bash
//! cargo run --release --example tour
//! ```
//!
//! The times are a single run each, to give a first impression. They include
//! one-time costs such as starting threads. For real measurements use
//! `cargo bench`.

use std::time::Instant;

use send_more_money::analytic::AnalyticSolver;
use send_more_money::generator::GeneratorSolver;
use send_more_money::imperative::ImperativeSolver;
use send_more_money::monadic::MonadicSolver;
use send_more_money::monadic_syntax::MonadicSyntaxSolver;
use send_more_money::naive::NaiveSolver;
use send_more_money::optimal::OptimalSolver;
use send_more_money::parallel::ParallelSolver;
use send_more_money::types::{AlphameticSolver, DistinctDigits};
use send_more_money::z3_solver::{Z3Error, Z3Solver};

/// Run one solver and print a line for each solution.
///
/// This works for every solver because it asks only for the shared trait. Each
/// solver keeps its own error type.
fn show<S: AlphameticSolver>(solver: S) -> Result<(), S::Error> {
    let start = Instant::now();
    let solutions = solver.solve(DistinctDigits::ALL)?;
    let elapsed = start.elapsed();
    for solution in solutions {
        println!(
            "{:<15} {} + {} = {}   {elapsed:>10.1?}",
            solver.name(),
            solution.send,
            solution.more,
            solution.money
        );
    }
    Ok(())
}

fn main() -> Result<(), Z3Error> {
    // `Ok(())` is the only case for these: they cannot fail, and their error
    // type says so.
    let Ok(()) = show(NaiveSolver);
    let Ok(()) = show(ImperativeSolver);
    let Ok(()) = show(MonadicSolver);
    let Ok(()) = show(MonadicSyntaxSolver);
    let Ok(()) = show(GeneratorSolver);
    let Ok(()) = show(ParallelSolver);
    // Z3 may give up, so here the compiler insists that we deal with an error.
    show(Z3Solver)?;
    let Ok(()) = show(OptimalSolver);
    let Ok(()) = show(AnalyticSolver);
    Ok(())
}
