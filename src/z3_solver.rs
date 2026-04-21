//! SMT-based solver: encode the puzzle as Z3 constraints.
//!
//! Instead of searching, we *describe* the problem — digit ranges, distinctness,
//! leading-digit nonzero, and the linear equation `SEND + MORE = MONEY` — and
//! ask the SMT solver to find models. The `while check() == Sat` loop blocks
//! each model and asks for another, so in principle this enumerates *all*
//! solutions. Slower than native search at this problem size because of the
//! FFI + solver-setup overhead, but the paradigm scales to problems where
//! hand-coding the search is impractical.

use z3::{ast::Int, Solver, ast::Ast, ast::Bool};
use crate::types::{Digit, Solution, MoneyValue, AlphameticSolver};

/// Solver using the Z3 theorem prover.
pub struct Z3Solver;

impl AlphameticSolver for Z3Solver {
    fn solve(&self, _digits: &[Digit]) -> Vec<Solution> {
        let solver = Solver::new();

        // Variables for each letter
        let s = Int::new_const("S");
        let e = Int::new_const("E");
        let n = Int::new_const("N");
        let d = Int::new_const("D");
        let m = Int::new_const("M");
        let o = Int::new_const("O");
        let r = Int::new_const("R");
        let y = Int::new_const("Y");

        let letters = [&s, &e, &n, &d, &m, &o, &r, &y];

        // Range constraints: each letter is a digit 0-9
        let zero = Int::from_i64(0);
        let nine = Int::from_i64(9);
        for letter in &letters {
            solver.assert(letter.ge(&zero));
            solver.assert(letter.le(&nine));
        }

        // Leading letters cannot be zero
        let one = Int::from_i64(1);
        solver.assert(s.ge(&one));
        solver.assert(m.ge(&one));

        // All letters must be distinct
        solver.assert(Int::distinct(&letters));

        // SEND + MORE = MONEY
        let i10 = Int::from_i64(10);
        let i100 = Int::from_i64(100);
        let i1000 = Int::from_i64(1000);
        let i10000 = Int::from_i64(10000);

        let send_ast = &s * &i1000 + &e * &i100 + &n * &i10 + &d;
        let more_ast = &m * &i1000 + &o * &i100 + &r * &i10 + &e;
        let money_ast = &m * &i10000 + &o * &i1000 + &n * &i100 + &e * &i10 + &y;

        solver.assert((send_ast + more_ast).eq(&money_ast));

        let mut results = vec![];
        while solver.check() == z3::SatResult::Sat {
            let model = solver.get_model().unwrap();
            let s_val = model.eval(&s, true).unwrap().as_i64().unwrap() as usize;
            let e_val = model.eval(&e, true).unwrap().as_i64().unwrap() as usize;
            let n_val = model.eval(&n, true).unwrap().as_i64().unwrap() as usize;
            let d_val = model.eval(&d, true).unwrap().as_i64().unwrap() as usize;
            let m_val = model.eval(&m, true).unwrap().as_i64().unwrap() as usize;
            let o_val = model.eval(&o, true).unwrap().as_i64().unwrap() as usize;
            let r_val = model.eval(&r, true).unwrap().as_i64().unwrap() as usize;
            let y_val = model.eval(&y, true).unwrap().as_i64().unwrap() as usize;

            results.push(Solution {
                send: MoneyValue(s_val * 1000 + e_val * 100 + n_val * 10 + d_val),
                more: MoneyValue(m_val * 1000 + o_val * 100 + r_val * 10 + e_val),
                money: MoneyValue(m_val * 10000 + o_val * 1000 + n_val * 100 + e_val * 10 + y_val),
            });

            // Block this solution
            let mut block = vec![];
            for letter in &letters {
                let val = model.eval(*letter, true).unwrap();
                block.push((*letter).eq(&val).not());
            }
            solver.assert(Bool::or(&block.iter().collect::<Vec<_>>()));
        }

        results
    }

    fn name(&self) -> &'static str {
        "Z3"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    Z3Solver.solve(digits)
}
