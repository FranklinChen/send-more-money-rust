use rstest::rstest;
use send_more_money::analytic::AnalyticSolver;
use send_more_money::constants::DIGITS;
use send_more_money::generator::GeneratorSolver;
use send_more_money::imperative::ImperativeSolver;
use send_more_money::monadic::MonadicSolver;
use send_more_money::monadic_syntax::MonadicSyntaxSolver;
use send_more_money::naive::NaiveSolver;
use send_more_money::optimal::OptimalSolver;
use send_more_money::parallel::ParallelSolver;
use send_more_money::types::{AlphameticSolver, Solution};
use send_more_money::z3_solver::Z3Solver;

const EXPECTED_SOLUTION: (usize, usize, usize) = (9567, 1085, 10652);

#[rstest]
#[case::naive(Box::new(NaiveSolver))]
#[case::imperative(Box::new(ImperativeSolver))]
#[case::monadic(Box::new(MonadicSolver))]
#[case::monadic_syntax(Box::new(MonadicSyntaxSolver))]
#[case::parallel(Box::new(ParallelSolver))]
#[case::optimal(Box::new(OptimalSolver))]
#[case::z3(Box::new(Z3Solver))]
#[case::generator(Box::new(GeneratorSolver))]
#[case::analytic(Box::new(AnalyticSolver))]
fn test_solvers(#[case] solver: Box<dyn AlphameticSolver>) {
    let actual_solutions = solver.solve(&DIGITS);
    assert_eq!(actual_solutions.len(), 1);
    let expected = Solution::new(
        EXPECTED_SOLUTION.0,
        EXPECTED_SOLUTION.1,
        EXPECTED_SOLUTION.2,
    );
    assert_eq!(actual_solutions[0], expected);
    assert!(!solver.name().is_empty());
}
