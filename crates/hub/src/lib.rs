//! The Bale hub: polls the Bale bot, links Bale users to sites with one-time
//! codes and relays private chats to each site's bot-chat route.

pub mod check;
pub mod config;
pub mod handler;
pub mod plain;
pub mod poll;
pub mod site;
pub mod store;
pub mod texts;
