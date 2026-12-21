//! Tests for the `mdo!` macro on its own, away from the puzzle.
//!
//! These cover syntax that `src/monadic_syntax.rs` does not happen to use, so
//! that a change to the macro's arm order is caught here.

use send_more_money::iter_monad::ret;
use send_more_money::mdo;

/// A parenthesized guard must be read as a guard, not as a call to a function
/// named `when`.
#[test]
fn guard_may_be_parenthesized() {
    let evens: Vec<u32> = mdo! {
        x =<< 0..6u32;
        when (x % 2 == 0);
        ret ret(x)
    }
    .collect();
    assert_eq!(evens, [0, 2, 4]);
}

/// A binding with a type annotation can use variables bound before it.
#[test]
fn typed_binding_captures_earlier_bindings() {
    let pairs: Vec<(u32, u32)> = mdo! {
        x: u32 =<< 0..3u32;
        y: u32 =<< 0..x;
        ret ret((x, y))
    }
    .collect();
    assert_eq!(pairs, [(1, 0), (2, 0), (2, 1)]);
}

/// A bare expression runs for its effect: its values are discarded, but their
/// number still multiplies the results.
#[test]
fn bare_expression_repeats_the_rest() {
    let repeated: Vec<char> = mdo! {
        0..3u32;
        ret ret('a')
    }
    .collect();
    assert_eq!(repeated, ['a', 'a', 'a']);
}
