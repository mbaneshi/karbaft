//! The reads of this module that are still SQL, all of them here.
//!
//! A read stands here only when `Find` can't say it, or when a measurement
//! shows that `Find` makes it slower. A new file gives the measured number or
//! names exactly what `Find` can't say, in a line that begins with "Why SQL:",
//! and a reader accepts it. The rules, held by `core/tests/debt_guard.rs`:
//!
//! - a query takes the name of one `const` of the same file, one whole text;
//! - the text is one `SELECT`, and every table in it is one this module has
//!   declared;
//! - its function takes a [`karb_core::sdk::Read`], which is never committed.
//!   What must see its own write goes by `Records`: read here first, then open
//!   the write and check each row again.

pub(crate) mod counts;
pub(crate) mod due;
pub(crate) mod readiness;
pub(crate) mod services;
pub(crate) mod upcoming;
