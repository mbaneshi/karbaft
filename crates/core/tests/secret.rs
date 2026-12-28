//! [`Secret`] cannot be printed or sent: it has no `Debug` and no `Serialize`.

use karb_core::sdk::Secret;

/// Two impls of `check` fit a type that has the trait, and then the call below
/// does not compile.
macro_rules! lacks {
    ($type:ty, $trait:path) => {{
        trait Lacks<A> {
            fn check() {}
        }
        impl<T: ?Sized> Lacks<()> for T {}
        struct Has;
        impl<T: ?Sized + $trait> Lacks<Has> for T {}
        let _ = <$type as Lacks<_>>::check;
    }};
}

#[test]
fn a_secret_is_neither_printed_nor_serialized() {
    lacks!(Secret, std::fmt::Debug);
    lacks!(Secret, serde::Serialize);
}
