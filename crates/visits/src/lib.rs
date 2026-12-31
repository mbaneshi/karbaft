//! The visitor numbers, a shared program: always built in, and it sees the
//! kernel only as a module does. The server hands it what it alone knows of a
//! request and mounts its reports (`crates/server/src/api/visits.rs`).

pub mod analytics;
pub mod api;
pub mod bazdid;
pub mod carried;
mod store;
