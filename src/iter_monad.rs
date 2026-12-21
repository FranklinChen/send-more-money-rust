//! `Iterator` as a monad.
//!
//! `Iterator::flat_map` already is the monad's bind, so only the small pieces
//! around it are needed. They return `option::IntoIter`, the cheapest iterator
//! over zero or one items, so that both outcomes of a guard have the same type.
//!
//! Based on [`rust-mdo`](https://github.com/TeXitoi/rust-mdo/blob/master/src/lib.rs).

use std::option;

/// Yield exactly one value. Corresponds to Haskell [`return`](https://hackage.haskell.org/package/base-4.8.1.0/docs/Control-Monad.html#v:return).
#[inline]
pub fn ret<T>(x: T) -> option::IntoIter<T> {
    Some(x).into_iter()
}

/// Yield nothing. Corresponds to Haskell [`mzero`](https://hackage.haskell.org/package/base-4.8.1.0/docs/Control-Monad.html#v:mzero).
#[inline]
pub fn mzero<T>() -> option::IntoIter<T> {
    None.into_iter()
}

/// Continue with `f` if `b` holds, otherwise yield nothing. Plays the role of
/// Haskell's [`guard`](https://hackage.haskell.org/package/base-4.8.1.0/docs/Control-Monad.html#v:guard),
/// but takes the rest of the computation as a closure so that it is only
/// evaluated when needed.
#[inline]
pub fn when<F, T>(b: bool, f: F) -> option::IntoIter<T>
where
    F: FnOnce() -> option::IntoIter<T>,
{
    if b { f() } else { mzero() }
}
