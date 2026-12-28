//! The pure part of the look, a library under the kernel: every function is a
//! function of its values, with the same answer on every machine at every time.
//! It measures and gives findings; whether a save is refused is the kernel's.

pub mod color;
pub mod finding;
pub mod free;
pub mod readable;
pub mod see_through;
mod style_use;

pub use style_use::StyleUse;
