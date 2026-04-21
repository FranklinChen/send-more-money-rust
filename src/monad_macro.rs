//! Monad syntax `mdo!` corresponding to Haskell [`do`](https://en.wikibooks.org/wiki/Haskell/do_notation) syntax.

/// mdo! block introduces:
///
/// - ... `=<<` ...
/// - `when` ...
///
/// It uses:
///
/// - `flat_map`
/// - `ret`
/// - `mzero`
///
/// Modified from [`rust-mdo`](https://github.com/TeXitoi/rust-mdo).
#[macro_export]
macro_rules! mdo {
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
        $e.flat_map( |$p : $ty| $crate::mdo! { $( $t )* } )
    );

    (
        $e: expr ; $( $t: tt )*
    ) => (
        $e.flat_map( move |_| $crate::mdo! { $( $t )* })
    );

    (
        when $e: expr ; $( $t: tt )*
    ) => (
        if !$e { $crate::iter_monad::mzero() } else { $crate::mdo! { $( $t )* } }
    );

    (
        ret $f: expr
    ) => (
        $f
    )
}
