//! Conversations with customers over SMS and Bale: one thread per person and
//! channel, and the messages in it. Not in the default build.

mod records;

pub use records::{Message, Thread};

use karb_core::sdk::{Module, ModuleBuilder};

pub struct Channels;

impl Module for Channels {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Thread>();
        m.entity::<Message>();
    }
}
