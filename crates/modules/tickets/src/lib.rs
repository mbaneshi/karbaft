//! Tickets: where a person asks a business for something and the business
//! answers. Design: `docs/architecture/tickets.md`. Nothing is sent from here.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it). Guide: docs/guides/new-karb.md.

mod commands;
mod customer;
mod forget;
mod mine;
mod owner;
mod record;

use karb_core::sdk::{Module, ModuleBuilder, Waits};
pub use record::{REPLIES_MAX, RETENTION_DAYS};

pub struct Tickets;

impl Module for Tickets {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<record::Ticket>();
        m.command_with(|db| commands::Answer { db });
        m.command_with(|db| commands::Ask { db });
        m.command_with(|db| commands::Resolve { db });
        m.command_with(|db| commands::Reopen { db });
        m.waiting(|db| Waits::counts(owner::Open { db }));
        m.wording(owner::WORDS);
        m.address(mine::Mine);
        m.address(mine::One);
        m.command_with(|db| customer::Write { db });
        m.command_with(|db| customer::Say { db });
        for (name, number, window) in [customer::NEW, customer::SAID] {
            m.limit(name, number, window);
        }
        m.address(customer::New);
        m.address(customer::Answering);
        m.command_with(|db| forget::Forget { db });
        for subscription in forget::SUBSCRIPTIONS {
            m.on(subscription);
        }
    }
}
