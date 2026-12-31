//! Conversations with customers over SMS and Bale: one thread per person and
//! channel, and the messages in it. Not in the default build.

mod guard;
mod records;
mod reply;
mod send;
#[doc(hidden)]
pub mod testing;
mod views;

pub use records::{Message, Thread};
pub use send::queued;

use karb_core::sdk::{Module, ModuleBuilder};

pub struct Channels;

impl Module for Channels {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.setup(guard::SETUP);
        m.entity::<Thread>();
        m.entity::<Message>();
        m.command_with(|db| send::Send { db });
        m.command_with(|db| reply::Reply { db });
        m.command_with(|db| views::Threads { db });
        m.command_with(|db| views::ThreadView { db });
        m.command_with(|db| views::MarkRead { db });
    }
}
