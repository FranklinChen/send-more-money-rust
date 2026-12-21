//! The list monad again, in Haskell-style `do`-notation via [`mdo!`].
//!
//! The macro expands to the same `flat_map` nesting that [`MonadicSolver`]
//! spells out by hand, so the two should perform alike. What changes is that
//! each binding takes one flat line. It shows how close a syntactic macro can
//! get to `do`-notation without higher-kinded types.
//!
//! [`mdo!`]: crate::mdo
//! [`MonadicSolver`]: crate::monadic::MonadicSolver

use std::convert::Infallible;

use crate::iter_monad::ret;
use crate::mdo;
use crate::types::{AlphameticSolver, Digit, DistinctDigits, Solution};
use crate::utils::to_money_value;

/// Monadic solver written with the [`mdo!`] macro.
pub struct MonadicSyntaxSolver;

impl AlphameticSolver for MonadicSyntaxSolver {
    type Error = Infallible;

    fn solve(&self, digits: DistinctDigits<'_>) -> Result<Vec<Solution>, Infallible> {
        let digits = digits.as_slice();
        let iter = mdo! {
            s =<< digits.iter().copied()
                .filter(move |&z| ![Digit::Zero].contains(&z));
            e =<< digits.iter().copied()
                .filter(move |&z| ![s].contains(&z));
            n =<< digits.iter().copied()
                .filter(move |&z| ![s,e].contains(&z));
            d =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n].contains(&z));

            let send = to_money_value(&[s,e,n,d]);

            m =<< digits.iter().copied()
                .filter(move |&z| ![Digit::Zero,s,e,n,d].contains(&z));
            o =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n,d,m].contains(&z));
            r =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n,d,m,o].contains(&z));

            let more = to_money_value(&[m,o,r,e]);

            y =<< digits.iter().copied()
                .filter(move |&z| ![s,e,n,d,m,o,r].contains(&z));

            let money = to_money_value(&[m,o,n,e,y]);

            when send + more == money;
            ret ret(Solution { send, more, money })
        };

        Ok(iter.collect())
    }

    fn name(&self) -> &'static str {
        "Monadic Syntax"
    }
}
