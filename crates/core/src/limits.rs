//! Limits on how often something may be done: a module declares them when it
//! registers and asks at its address; counting, waiting and forgetting are the
//! kernel's.
//!
//! Names only: the bodies are written after the names are read.

use crate::address::{Refuse, Request};
use crate::module::ModuleBuilder;
use std::time::Duration;

/// At most `number` uses in any `window` for one key. Counted in memory, so a
/// restart forgets it: what must last is a column of the module's own table.
#[derive(Debug, Clone, Copy)]
pub struct Limit {
    /// The module's own word for it, which [`Request::limit`] asks by.
    pub name: &'static str,
    /// Zero refuses every call.
    pub number: u32,
    pub window: Duration,
}

impl ModuleBuilder {
    /// Declares a limit of this module. One name twice stops the start.
    pub fn limit(&mut self, limit: Limit) {
        todo!("{limit:?}")
    }
}

impl Request {
    /// Counts one use of the limit `name` by `key`. A key already at the
    /// number is answered `Refuse::Full` with how long to wait, and nothing
    /// is counted. A name the module did not declare is [`Refuse::Failed`].
    /// The key is held in memory only and never written down.
    pub fn limit(&self, name: &str, key: &str) -> Result<(), Refuse> {
        todo!("{name} {}", key.len())
    }
}
