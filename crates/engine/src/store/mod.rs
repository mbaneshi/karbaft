//! The engine's own SQL, one file per group of tables. The engine is the one
//! exception to "no SQL outside the kernel", and this folder is where it may
//! stand. `chat` is the first group here; the others still stand where they
//! are used.

pub(crate) mod chat;
