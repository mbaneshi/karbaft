//! The engine's own SQL, one file per group of tables. The engine is the one
//! exception to "no SQL outside the kernel", and this folder is where it may
//! stand. The groups that are not here yet still stand where they are used.

pub(crate) mod alerts;
pub(crate) mod brief;
pub(crate) mod chat;
pub(crate) mod run;
