//! SMT solver: state the puzzle as constraints and let Z3 find the answer.
//!
//! Nothing here says *how* to search. The code describes the rules (digit
//! ranges, distinct letters, nonzero leading letters and the sum), then asks Z3
//! for values that obey them. The approach carries over to problems where
//! writing a search by hand is impractical.
//!
//! # How it works
//!
//! `Int` is not a number but an *expression*. `send + more` builds a larger
//! expression and adds nothing up. `word` is the clearest example: it has the
//! same shape as [`to_money_value`], but one produces a number and the other
//! produces a formula.
//!
//! Z3 answers one question: can these formulas all be true? To list *every*
//! solution, `enumerate` asks repeatedly:
//!
//! ```text
//! loop:
//!     Sat      record the solution, then add the rule "not this one again"
//!     Unsat    proved: there are no more. The list is complete.
//!     Unknown  Z3 gave up. The list may be incomplete, so report an error.
//! ```
//!
//! For this puzzle Z3 is asked twice. The first answer finds the solution, and
//! the second proves that it is the only one.
//!
//! # What to notice
//!
//! - **Order does not matter.** The rules could be stated in any order without
//!   changing the meaning. In every other solver, order *is* the algorithm.
//! - **"No" and "don't know" are different.** This is the one solver that can
//!   fail. If it returned an empty list when Z3 gave up, that would look like
//!   proof that no solution exists. See [`Z3Error`].
//! - **Results are checked at the border.** Z3 returns arbitrary integers. They
//!   are converted to [`Digit`] at once, and a value that is not a digit is an
//!   error, not something to assume away.
//!
//! # What to compare it with
//!
//! [`OptimalSolver`](crate::optimal::OptimalSolver) contains ideas about *this*
//! puzzle that a person had to find. Here a general tool has to find its own.

use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::to_money_value;
use thiserror::Error;
use z3::{
    Model, SatResult, Solver,
    ast::{Ast, Bool, Int},
};

/// Why [`Z3Solver`] could not produce a complete answer.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Z3Error {
    /// Z3 could not decide whether another solution exists. Any solutions
    /// found so far are dropped, because the list might be incomplete.
    #[error("Z3 could not decide whether another solution exists: {}", .reason.as_deref().unwrap_or("no reason given"))]
    Undecided { reason: Option<String> },

    /// Z3 reported a solution but did not provide it.
    #[error("Z3 reported a solution but provided no model")]
    NoModel,

    /// Z3's model has no number for a letter.
    #[error("Z3's model has no value for the letter {letter}")]
    NoValue { letter: String },

    /// Z3's model breaks the constraint that every letter is a digit.
    #[error("Z3's model gives the letter {letter} the value {value}, which is not a digit")]
    NotADigit { letter: String, value: u64 },
}

/// The names of the eight letters, in the order all the arrays here use.
const LETTERS: [&str; 8] = ["S", "E", "N", "D", "M", "O", "R", "Y"];

/// Solver using the Z3 theorem prover.
pub struct Z3Solver;

impl AlphameticSolver for Z3Solver {
    type Error = Z3Error;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Z3Error> {
        let solver = Solver::new();
        let letters = LETTERS.map(Int::new_const);
        assert_puzzle(&solver, &letters, digits);
        enumerate(&solver, &letters)
    }

    fn name(&self) -> &'static str {
        "Z3"
    }
}

/// Describe the puzzle to Z3.
fn assert_puzzle(solver: &Solver, letters: &[Int; 8], digits: DistinctDigits<'_>) {
    let [s, e, n, d, m, o, r, y] = letters;

    // Each letter is a digit.
    let zero = Int::from_u64(0);
    let nine = Int::from_u64(9);
    for letter in letters {
        solver.assert(letter.ge(&zero));
        solver.assert(letter.le(&nine));
    }

    // Letters may only use the digits we were given. With all ten available
    // this adds nothing.
    let available = digits.as_slice();
    for missing in DistinctDigits::ALL
        .as_slice()
        .iter()
        .filter(|digit| !available.contains(digit))
    {
        let missing = Int::from_u64(u64::from(missing.value()));
        for letter in letters {
            solver.assert(letter.eq(&missing).not());
        }
    }

    // Leading letters are not zero.
    let one = Int::from_u64(1);
    solver.assert(s.ge(&one));
    solver.assert(m.ge(&one));

    // All letters are distinct.
    solver.assert(Int::distinct(&letters.each_ref()));

    // SEND + MORE = MONEY
    let send = word(&[s, e, n, d]);
    let more = word(&[m, o, r, e]);
    let money = word(&[m, o, n, e, y]);
    solver.assert((send + more).eq(&money));
}

/// The symbolic value of a word: each letter times its power of ten, summed.
fn word(letters: &[&Int]) -> Int {
    let ten = Int::from_u64(10);
    letters
        .iter()
        .fold(Int::from_u64(0), |value, letter| value * &ten + *letter)
}

/// Collect every model, ruling each one out before asking for the next.
fn enumerate(solver: &Solver, letters: &[Int; 8]) -> Result<Vec<Solution>, Z3Error> {
    let mut results = vec![];
    loop {
        match solver.check() {
            SatResult::Unsat => return Ok(results),
            SatResult::Unknown => {
                return Err(Z3Error::Undecided {
                    reason: solver.get_reason_unknown(),
                });
            }
            SatResult::Sat => {
                let model = solver.get_model().ok_or(Z3Error::NoModel)?;
                let mut values = [Digit::Zero; 8];
                for (value, letter) in values.iter_mut().zip(letters) {
                    *value = letter_value(&model, letter)?;
                }
                let [s, e, n, d, m, o, r, y] = values;
                results.push(Solution {
                    send: to_money_value(&[s, e, n, d]),
                    more: to_money_value(&[m, o, r, e]),
                    money: to_money_value(&[m, o, n, e, y]),
                });

                // At least one letter must differ next time.
                let differs: Vec<Bool> = letters
                    .iter()
                    .zip(values)
                    .map(|(letter, value)| letter.eq(Int::from_u64(u64::from(value.value()))).not())
                    .collect();
                solver.assert(Bool::or(&differs));
            }
        }
    }
}

/// Read one letter's digit out of a model.
fn letter_value(model: &Model, letter: &Int) -> Result<Digit, Z3Error> {
    let value = model
        .eval(letter, true)
        .and_then(|value| value.as_u64())
        .ok_or_else(|| Z3Error::NoValue {
            letter: letter.to_string(),
        })?;
    let not_a_digit = || Z3Error::NotADigit {
        letter: letter.to_string(),
        value,
    };
    let byte = u8::try_from(value).map_err(|_| not_a_digit())?;
    Digit::try_from(byte).map_err(|_| not_a_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use z3::Params;

    /// When Z3 gives up, the caller gets an error, not an empty list that looks
    /// like proof that the puzzle has no solution.
    #[test]
    fn giving_up_is_an_error() -> Result<(), z3::Error> {
        let solver = Solver::new();
        let letters = LETTERS.map(Int::new_const);
        assert_puzzle(&solver, &letters, DistinctDigits::ALL);

        // Allow Z3 almost no work, so that it cannot finish.
        let mut params = Params::new();
        params.set_u32("rlimit", 1);
        solver.set_params(&params)?;

        let result = enumerate(&solver, &letters);
        assert!(
            matches!(result, Err(Z3Error::Undecided { .. })),
            "{result:?}"
        );
        Ok(())
    }
}
