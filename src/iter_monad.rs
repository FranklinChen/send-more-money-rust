//! `Iterator` as a monad.
//!
//! A monad has a way to wrap a plain value and a way to feed each result to the
//! next step, called *bind*. `Iterator::flat_map` already is bind, so only the
//! small pieces around it are needed. They return `option::IntoIter`, the
//! cheapest iterator over zero or one items, so that both outcomes of a guard
//! have the same type.
//!
//! # The monad laws
//!
//! Three laws make bind behave like "and then". They are what allow a search to
//! be split up and rearranged without changing its result.
//!
//! ```
//! use send_more_money::iter_monad::ret;
//!
//! // Two steps that each turn one number into several.
//! let f = |x: u32| 0..x;
//! let g = |x: u32| [x, 10 * x].into_iter();
//!
//! // Left identity: wrapping a value and then using it is just using it.
//! assert!(ret(3).flat_map(f).eq(f(3)));
//!
//! // Right identity: a last step that only wraps its input changes nothing.
//! assert!((0..3).flat_map(ret).eq(0..3));
//!
//! // Associativity: grouping does not matter, only order does. This is why a
//! // long search can be cut into named pieces.
//! let left = (0..4).flat_map(f).flat_map(g);
//! let right = (0..4).flat_map(|x| f(x).flat_map(g));
//! assert!(left.eq(right));
//! ```
//!
//! These assertions check examples of the laws. They do not prove them.
//!
//! Based on [`rust-mdo`](https://github.com/TeXitoi/rust-mdo/blob/master/src/lib.rs).

use std::option;

/// Yield exactly one value. Corresponds to Haskell [`return`](https://hackage.haskell.org/package/base-4.8.1.0/docs/Control-Monad.html#v:return).
///
/// # Examples
///
/// ```
/// # use send_more_money::iter_monad::ret;
/// assert_eq!(ret(5).collect::<Vec<u32>>(), [5]);
/// ```
#[inline]
pub fn ret<T>(x: T) -> option::IntoIter<T> {
    Some(x).into_iter()
}

/// Yield nothing. Corresponds to Haskell [`mzero`](https://hackage.haskell.org/package/base-4.8.1.0/docs/Control-Monad.html#v:mzero).
///
/// In a search this means "no answer down this path". It is to [`ret`] what 0
/// is to 1: any step that follows it has nothing to work on.
///
/// # Examples
///
/// ```
/// # use send_more_money::iter_monad::{mzero, ret};
/// let nothing = mzero::<u32>().flat_map(|x| ret(x + 1));
/// assert_eq!(nothing.count(), 0);
/// ```
#[inline]
pub fn mzero<T>() -> option::IntoIter<T> {
    None.into_iter()
}

/// Continue with `f` if `b` holds, otherwise yield nothing. Plays the role of
/// Haskell's [`guard`](https://hackage.haskell.org/package/base-4.8.1.0/docs/Control-Monad.html#v:guard),
/// but takes the rest of the computation as a closure so that it is only
/// evaluated when needed.
///
/// # Examples
///
/// ```
/// # use send_more_money::iter_monad::{ret, when};
/// let even = |x: u32| when(x % 2 == 0, || ret(x));
/// assert_eq!((0..6).flat_map(even).collect::<Vec<_>>(), [0, 2, 4]);
/// ```
#[inline]
pub fn when<F, T>(b: bool, f: F) -> option::IntoIter<T>
where
    F: FnOnce() -> option::IntoIter<T>,
{
    if b { f() } else { mzero() }
}
