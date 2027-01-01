//! The engine's own SQL, one file per group of tables. The engine is the one
//! exception to "no SQL outside the kernel", and this folder is where it may
//! stand. Every write of the engine is here, each with its `Why here:`; reads
//! that are not here yet still stand where they are used.

pub(crate) mod brief;
pub(crate) mod budget;
pub(crate) mod chat;
pub(crate) mod config;
pub(crate) mod control;
pub(crate) mod journal;
pub(crate) mod proactive;
pub(crate) mod run;
pub(crate) mod schema;
pub(crate) mod workflow;
