//! Property tests for inputs too numerous to enumerate.
//!
//! `tests/solutions.rs` already checks every digit *subset* exhaustively. What
//! is left to sample is the 10! *orderings* of the digits.

use std::convert::Infallible;

use proptest::prelude::*;
use send_more_money::analytic::AnalyticSolver;
use send_more_money::imperative::ImperativeSolver;
use send_more_money::optimal::OptimalSolver;
use send_more_money::parallel::ParallelSolver;
use send_more_money::types::{
    AlphameticSolver, Digit, DistinctDigits, DuplicateDigit, NotADigit, Solution,
};
use send_more_money::utils::{DigitSet, to_money_value};

/// Any of the ten digits.
fn any_digit() -> impl Strategy<Value = Digit> {
    prop::sample::select(DistinctDigits::ALL.as_slice().to_vec())
}

proptest! {
    // Each case is several full searches in an unoptimized build, so run fewer
    // than the default 256.
    #![proptest_config(ProptestConfig::with_cases(16))]

    /// The order in which digits are supplied does not change the answer.
    #[test]
    fn digit_order_does_not_matter(digits in Just(DistinctDigits::ALL.as_slice().to_vec()).prop_shuffle()) {
        let digits = DistinctDigits::try_from(digits.as_slice())?;
        let expected = [Solution::new(9567, 1085, 10652)];
        let solvers: [&dyn AlphameticSolver<Error = Infallible>; 4] =
            [&ImperativeSolver, &ParallelSolver, &OptimalSolver, &AnalyticSolver];
        for solver in solvers {
            let Ok(actual) = solver.solve(digits);
            prop_assert_eq!(actual, expected, "solver: {}", solver.name());
        }
    }
}

proptest! {
    /// `DigitSet` agrees with a plain slice about membership.
    #[test]
    fn digit_set_matches_slice(members in prop::collection::vec(any_digit(), 0..10), probe in any_digit()) {
        let set: DigitSet = members.iter().copied().collect();
        prop_assert_eq!(set.contains(probe), members.contains(&probe));
        prop_assert!(!set.remove(probe).contains(probe));
        prop_assert!(set.is_superset(set.remove(probe)));
    }

    /// A list is accepted unchanged, or rejected for a digit that does repeat.
    #[test]
    fn distinct_digits_rejects_exactly_the_repeats(digits in prop::collection::vec(any_digit(), 0..10)) {
        let count = |digit| digits.iter().filter(|&&other| other == digit).count();
        match DistinctDigits::try_from(digits.as_slice()) {
            Ok(distinct) => {
                prop_assert_eq!(distinct.as_slice(), digits.as_slice());
                prop_assert!(digits.iter().all(|&digit| count(digit) == 1));
            }
            Err(DuplicateDigit(digit)) => prop_assert!(count(digit) > 1),
        }
    }

    /// Reading digits as a number agrees with parsing them as decimal text.
    #[test]
    fn money_value_matches_decimal_text(digits in prop::collection::vec(any_digit(), 1..10)) {
        let text: String = digits.iter().map(Digit::to_string).collect();
        prop_assert_eq!(to_money_value(&digits).0, text.parse::<usize>()?);
    }

    /// Exactly the numbers 0 to 9 convert to digits, and they keep their value.
    #[test]
    fn digit_conversion_checks_its_range(value: u8) {
        match Digit::try_from(value) {
            Ok(digit) => prop_assert_eq!(digit.value(), value),
            Err(error) => {
                prop_assert!(value > 9);
                prop_assert_eq!(error, NotADigit(value));
            }
        }
    }
}
