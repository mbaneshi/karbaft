//! What the assistant's doors ask that needs the assistant or the commands,
//! both built after the parts: the host fills the [`Desk`] once they are.

use crate::Assistant;
use karb_core::auth::Actor;
use karb_core::bot_link::{self, IssuedCode, LinkInfo};
use karb_core::clock::Clock;
use karb_core::command::Commands;
use karb_core::command_tools::command_tools;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, OnceLock};

pub type Desk = Arc<OnceLock<Host>>;

pub struct Host {
    pub assistant: Assistant,
    pub commands: Arc<Commands>,
    /// For the chat links, which are the kernel's to keep.
    pub pool: SqlitePool,
    pub clock: Arc<dyn Clock>,
    /// What a link code of this site begins with.
    pub site_prefix: String,
}

impl Host {
    /// A new code by which `owner` links a chat; shown once.
    pub async fn link_code(&self, owner: &str) -> anyhow::Result<IssuedCode> {
        bot_link::issue_code(&self.pool, self.clock.as_ref(), owner, &self.site_prefix).await
    }

    /// `owner`'s active chat links, newest first. Never a token.
    pub async fn links(&self, owner: &str) -> anyhow::Result<Vec<LinkInfo>> {
        bot_link::list(&self.pool, self.clock.as_ref(), owner).await
    }

    /// `false` unless `id` is an active link of `owner`'s.
    pub async fn unlink(&self, owner: &str, id: &str) -> anyhow::Result<bool> {
        bot_link::revoke(&self.pool, owner, id).await
    }

    /// The actor's permitted commands as OpenAI-style function tools.
    pub fn tools(&self, actor: &Actor) -> Vec<Value> {
        command_tools(&self.commands.list_for(actor))
            .into_iter()
            .map(|t| {
                json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters,
                    }
                })
            })
            .collect()
    }
}
