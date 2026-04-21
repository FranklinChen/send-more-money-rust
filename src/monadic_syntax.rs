//! Monadic solver with Haskell-style `do`-notation via the [`mdo!`] macro.
//!
//! Same semantics as [`MonadicSolver`] — still the `Iterator` monad, still
//! the same runtime cost — but the macro collapses the nested closures
//! into line-per-binding syntax. The point is purely ergonomic: it
//! demonstrates how far syntax-level macros can get in approximating
//! `do`-notation without true higher-kinded types.
//!
//! [`mdo!`]: crate::mdo
//! [`MonadicSolver`]: crate::monadic::MonadicSolver

use crate::iter_monad::ret;
use crate::mdo;
use crate::types::{AlphameticSolver, Digit, Solution};
use crate::utils::to_money_value;

/// Monadic solver using macros for do-notation syntax.
pub struct MonadicSyntaxSolver;

impl AlphameticSolver for MonadicSyntaxSolver {
    fn solve(&self, digits: &[Digit]) -> Vec<Solution> {
        mdo! {
            s =<< digits.iter().copied()
                .filter(move |&z| ![Digit(0)].contains(&z));
            e =<< digits.iter().copied()
                .filter(move |&z| ![s].contains(&z));
            n =<< digits.iter().copied()
                .filter(move |&z| ![s,e].contains(&z));
            d =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n].contains(&z));

            let send = to_money_value(&[s,e,n,d]);

            m =<< digits.iter().copied()
                .filter(move |&z| ![Digit(0),s,e,n,d].contains(&z));
            o =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n,d,m].contains(&z));
            r =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n,d,m,o].contains(&z));

            let more = to_money_value(&[m,o,r,e]);

            y =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n,d,m,o,r].contains(&z));

            let money = to_money_value(&[m,o,n,e,y]);

            when send.0 + more.0 == money.0;
            ret ret(Solution { send, more, money })
        }
        .collect()
    }

    fn name(&self) -> &'static str {
        "Monadic Syntax"
    }
}

/// Backward compatibility.
pub fn solutions(digits: &[Digit]) -> Vec<Solution> {
    MonadicSyntaxSolver.solve(digits)
}
