//! The reads of this module that are still SQL, all of them here.
//!
//! A read stands here only when `Find` can't say it, or when a measurement
//! shows that `Find` makes it slower; its file says which, in one line that
//! begins with "Why SQL:". The rules, held by `core/tests/debt_guard.rs`:
//!
//! - the text is fixed: nothing is put together at run time, values are bound;
//! - it only reads, and only tables this module has declared;
//! - its function takes a [`karb_core::sdk::Read`], which is never committed,
//!   and not a connection: a write can't call it.

pub(crate) mod upcoming;
