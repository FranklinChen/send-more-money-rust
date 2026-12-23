//! Proofs about the real code, checked by
//! [Kani](https://github.com/model-checking/kani).
//!
//! A test runs code on chosen inputs. A Kani *harness* runs it on symbolic ones:
//! `kani::any()` stands for every value of its type at once, and Kani proves
//! that no choice makes an assertion fail, arithmetic overflow, or code panic.
//!
//! Loops are unrolled a fixed number of times, given by `kani::unwind`. That is
//! not a gap in the proof: Kani reports a failure if a loop could run longer.
//!
//! # How to read a harness
//!
//! | Code | Meaning |
//! | :--- | :--- |
//! | `let x: Digit = kani::any();` | "Let `x` be any digit." |
//! | `kani::assume(p);` | "Consider only the cases where `p` holds." |
//! | `assert!(q);` | "Then `q` holds in all of them." |
//! | `kani::cover!(p);` | "And there is at least one case where `p` holds." |
//!
//! The last matters more than it seems. If the assumptions contradict each
//! other, no cases remain, and *every* assertion about them passes. `cover!`
//! shows that the claim is about something.
//!
//! This module exists only under Kani. Run it with `cargo kani`.
//!
//! `proofs/uniqueness.rs` proves uniqueness again, with Verus, as a derivation
//! that a person can follow.

use crate::analytic::AnalyticSolver;
use crate::optimal::OptimalSolver;
use crate::types::{AlphameticSolver, Digit, DistinctDigits, DuplicateDigit, NotADigit, Solution};
use crate::utils::{DigitSet, to_money_value};

const SOLUTION: Solution = Solution::new(9567, 1085, 10652);

/// Any of the 1024 sets of digits.
fn any_digit_set() -> DigitSet {
    let mut set = DigitSet::empty();
    for &digit in DistinctDigits::ALL.as_slice() {
        if kani::any() {
            set = set.insert(digit);
        }
    }
    set
}

/// The puzzle has exactly one solution, as computed by the crate's own types.
#[kani::proof]
#[kani::unwind(9)]
fn solution_is_unique() {
    let letters: [Digit; 8] = kani::any();
    let mut used = DigitSet::empty();
    for letter in letters {
        kani::assume(!used.contains(letter));
        used = used.insert(letter);
    }
    let [s, e, n, d, m, o, r, y] = letters;
    kani::assume(s != Digit::Zero && m != Digit::Zero);

    let send = to_money_value(&[s, e, n, d]);
    let more = to_money_value(&[m, o, r, e]);
    let money = to_money_value(&[m, o, n, e, y]);
    kani::assume(send + more == money);

    // At least one assignment gets this far, so the claim is not vacuous.
    kani::cover!(true, "a solution exists");
    assert!(Solution { send, more, money } == SOLUTION);
}

/// `OptimalSolver` finds that solution, without panicking or overflowing.
#[kani::proof]
#[kani::unwind(12)]
fn optimal_finds_the_solution() {
    let Ok(solutions) = OptimalSolver.solve(DistinctDigits::ALL);
    assert!(solutions.len() == 1 && solutions[0] == SOLUTION);
}

/// `AnalyticSolver` answers exactly when the solution's digits are available,
/// for every list of distinct digits in every order.
#[kani::proof]
#[kani::unwind(12)]
fn analytic_needs_exactly_the_solution_digits() {
    let digits: [Digit; 10] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= digits.len());
    if let Ok(digits) = DistinctDigits::try_from(&digits[..len]) {
        let missing = |digit| !digits.as_slice().contains(&digit);
        let answerable = !(missing(Digit::Zero)
            || missing(Digit::One)
            || missing(Digit::Two)
            || missing(Digit::Five)
            || missing(Digit::Six)
            || missing(Digit::Seven)
            || missing(Digit::Eight)
            || missing(Digit::Nine));
        kani::cover!(answerable, "enough digits");
        kani::cover!(!answerable, "too few digits");
        let Ok(solutions) = AnalyticSolver.solve(digits);
        assert!(solutions.len() == usize::from(answerable));
        assert!(solutions.iter().all(|solution| *solution == SOLUTION));
    }
}

/// `DistinctDigits` accepts a list exactly when no digit repeats.
#[kani::proof]
#[kani::unwind(12)]
fn distinct_digits_rejects_exactly_the_repeats() {
    let digits: [Digit; 10] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= digits.len());
    let (i, j): (usize, usize) = (kani::any(), kani::any());
    kani::assume(i < j && j < len);
    match DistinctDigits::try_from(&digits[..len]) {
        // Any two positions differ.
        Ok(_) => assert!(digits[i] != digits[j]),
        // The reported digit occurs at least twice.
        Err(DuplicateDigit(repeated)) => {
            let count = digits[..len].iter().filter(|&&d| d == repeated).count();
            assert!(count >= 2);
        }
    }
}

/// The bitmask behaves as a mathematical set.
#[kani::proof]
#[kani::unwind(11)]
fn digit_set_is_a_set() {
    let set = any_digit_set();
    let (a, b): (Digit, Digit) = (kani::any(), kani::any());
    assert!(!DigitSet::empty().contains(a));
    assert!(set.insert(a).contains(b) == (a == b || set.contains(b)));
    assert!(set.remove(a).contains(b) == (a != b && set.contains(b)));

    // A superset contains every member of the other set.
    let other = any_digit_set();
    if set.is_superset(other) && other.contains(a) {
        assert!(set.contains(a));
    }
    assert!(set.insert(a).is_superset(set));
}

/// Exactly the bytes 0 to 9 are digits, and conversion keeps their value.
#[kani::proof]
fn digit_conversion_is_exact() {
    let byte: u8 = kani::any();
    match Digit::try_from(byte) {
        Ok(digit) => assert!(byte <= 9 && digit.value() == byte),
        Err(NotADigit(rejected)) => assert!(byte > 9 && rejected == byte),
    }
}
