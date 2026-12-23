//! The [`mdo!`] macro, which imitates Haskell's
//! [`do`](https://en.wikibooks.org/wiki/Haskell/do_notation) notation.
//!
//! # How it works
//!
//! The macro peels off the first statement, translates it, and calls itself on
//! the rest. Take this block:
//!
//! ```text
//! mdo! { x =<< xs;  when x > 2;  ret ret(x) }
//! ```
//!
//! It expands in three steps, each handling one statement:
//!
//! ```text
//! xs.flat_map(move |x| mdo! { when x > 2;  ret ret(x) })
//! xs.flat_map(move |x| if !(x > 2) { mzero() } else { mdo! { ret ret(x) } })
//! xs.flat_map(move |x| if !(x > 2) { mzero() } else { ret(x) })
//! ```
//!
//! So a flat list of statements becomes nested closures, and `x` is in scope for
//! everything after it. All this happens before type checking, so the compiler
//! sees only the last line.
//!
//! `ret ret(x)` looks like a mistake, but the two words differ. The first is the
//! macro's keyword for "this is the final statement". The second is the function
//! [`ret`](crate::iter_monad::ret), which wraps a value.
//!
//! # Why a macro?
//!
//! Haskell's `do` works for *every* monad, because Haskell can express "any type
//! constructor `M` with these operations". Rust has no direct way to say that.
//! The macro avoids the question: it writes the text `.flat_map(..)` and lets the
//! compiler decide whether that makes sense for the type at hand.
//!
//! To see a real expansion, install
//! [`cargo-expand`](https://github.com/dtolnay/cargo-expand) and run
//! `cargo expand monadic_syntax`.
//!
//! [`mdo!`]: crate::mdo

/// Write nested `flat_map` calls as a flat list of statements.
///
/// The block is a sequence of statements ending in `ret`:
///
/// - `x =<< iter;` binds `x` to each item in turn, using `flat_map`. It may be
///   written `x: Type =<< iter;`.
/// - `let x = value;` is an ordinary `let`.
/// - `when condition;` abandons this branch unless the condition holds.
/// - `iter;` runs the rest once per item, discarding the items.
/// - `ret expression` ends the block. The expression must itself be an
///   iterator, usually [`ret(value)`](crate::iter_monad::ret).
///
/// # Examples
///
/// ```
/// use send_more_money::iter_monad::ret;
/// use send_more_money::mdo;
///
/// let pairs: Vec<(u32, u32)> = mdo! {
///     x =<< 1..5u32;
///     y =<< x..5;
///     when x * y == 4;
///     ret ret((x, y))
/// }
/// .collect();
/// assert_eq!(pairs, [(1, 4), (2, 2)]);
/// ```
///
/// Modified from [`rust-mdo`](https://github.com/TeXitoi/rust-mdo).
#[macro_export]
macro_rules! mdo {
    // Each arm handles the first statement and recurses on the rest. Arms are
    // tried in order, so `when` must come first: `when (x)` is also a valid
    // expression, a function call, which the bare-expression arm would accept.
    (
        when $e: expr ; $( $t: tt )*
    ) => (
        if !$e { $crate::iter_monad::mzero() } else { $crate::mdo! { $( $t )* } }
    );

    (
        let $p: pat = $e: expr ; $( $t: tt )*
    ) => (
        { let $p = $e ; $crate::mdo! { $( $t )* } }
    );

    (
        let $p: ident : $ty: ty = $e: expr ; $( $t: tt )*
    ) => (
        { let $p: $ty = $e ; $crate::mdo! { $( $t )* } }
    );

    (
        $p: pat =<< $e: expr ; $( $t: tt )*
    ) => (
        $e.flat_map( move |$p| $crate::mdo! { $( $t )* } )
    );

    (
        $p: ident : $ty: ty =<< $e: expr ; $( $t: tt )*
    ) => (
        $e.flat_map( move |$p : $ty| $crate::mdo! { $( $t )* } )
    );

    (
        $e: expr ; $( $t: tt )*
    ) => (
        $e.flat_map( move |_| $crate::mdo! { $( $t )* })
    );

    (
        ret $f: expr
    ) => (
        $f
    )
}
