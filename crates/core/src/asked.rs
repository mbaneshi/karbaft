//! Who asks, for a read that answers by the caller: a command's [`Ctx`], or an
//! address's [`Request`]. The trait is no name of the sdk, so a module
//! can pass either and can reach the `Ctx` through neither. One shared program
//! names it, the files service, counted in `sdk_boundary.rs` (F, 1 January).
//!
//! [`Request`]: crate::address::Request

use crate::ctx::Ctx;

pub trait Asked: Sync {
    fn asked(&self) -> &Ctx;
}

impl Asked for Ctx {
    fn asked(&self) -> &Ctx {
        self
    }
}
