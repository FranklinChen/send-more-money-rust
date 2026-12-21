//! Behavioural tests that every solver must pass, driven through the shared
//! [`AlphameticSolver`] trait.
//!
//! Each `#[case]` list follows the progression order of `src/lib.rs`. A new
//! solver needs a row in *both* lists.

use std::error::Error;

use rstest::rstest;
use send_more_money::analytic::AnalyticSolver;
use send_more_money::generator::GeneratorSolver;
use send_more_money::imperative::ImperativeSolver;
use send_more_money::monadic::MonadicSolver;
use send_more_money::monadic_syntax::MonadicSyntaxSolver;
use send_more_money::naive::NaiveSolver;
use send_more_money::optimal::OptimalSolver;
use send_more_money::parallel::ParallelSolver;
use send_more_money::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use send_more_money::z3_solver::Z3Solver;

/// The digits the unique solution `9567 + 1085 = 10652` assigns to its letters.
const SOLUTION_DIGITS: [Digit; 8] = [
    Digit::Zero,
    Digit::One,
    Digit::Two,
    Digit::Five,
    Digit::Six,
    Digit::Seven,
    Digit::Eight,
    Digit::Nine,
];

/// The puzzle's unique solution, found by hand (see `src/analytic.rs`).
fn unique_solution() -> Solution {
    Solution::new(9567, 1085, 10652)
}

/// Given all ten digits, every solver finds exactly the unique solution.
#[rstest]
#[case::naive(NaiveSolver)]
#[case::imperative(ImperativeSolver)]
#[case::monadic(MonadicSolver)]
#[case::monadic_syntax(MonadicSyntaxSolver)]
#[case::generator(GeneratorSolver)]
#[case::parallel(ParallelSolver)]
#[case::z3(Z3Solver)]
#[case::optimal(OptimalSolver)]
#[case::analytic(AnalyticSolver)]
fn finds_the_unique_solution(#[case] solver: impl AlphameticSolver) -> Result<(), Box<dyn Error>> {
    assert_eq!(solver.solve(DistinctDigits::ALL)?, [unique_solution()]);
    assert!(!solver.name().is_empty());
    Ok(())
}

/// Every solver uses only the digits it is given, for all 1024 subsets.
///
/// The puzzle has one solution over the full alphabet, so a subset admits that
/// solution when it contains all eight of the solution's digits, and admits
/// nothing otherwise. Checking every subset is cheap enough that there is no
/// reason to sample them randomly.
#[rstest]
#[case::naive(NaiveSolver)]
#[case::imperative(ImperativeSolver)]
#[case::monadic(MonadicSolver)]
#[case::monadic_syntax(MonadicSyntaxSolver)]
#[case::generator(GeneratorSolver)]
#[case::parallel(ParallelSolver)]
#[case::z3(Z3Solver)]
#[case::optimal(OptimalSolver)]
#[case::analytic(AnalyticSolver)]
fn respects_every_digit_subset(
    #[case] solver: impl AlphameticSolver,
) -> Result<(), Box<dyn Error>> {
    let all = DistinctDigits::ALL.as_slice();
    for mask in 0u16..1 << all.len() {
        let digits: Vec<Digit> = all
            .iter()
            .copied()
            .filter(|digit| mask & (1 << digit.value()) != 0)
            .collect();
        let expected: Vec<Solution> = SOLUTION_DIGITS
            .iter()
            .all(|digit| digits.contains(digit))
            .then(unique_solution)
            .into_iter()
            .collect();
        assert_eq!(
            solver.solve(DistinctDigits::try_from(digits.as_slice())?)?,
            expected,
            "digits: {digits:?}"
        );
    }
    Ok(())
}
