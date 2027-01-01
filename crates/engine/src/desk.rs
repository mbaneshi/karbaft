//! What the assistant's doors ask that needs the assistant or the commands,
//! both built after the parts: the host fills the [`Desk`] once they are.

use crate::Assistant;
use karb_core::auth::Actor;
use karb_core::command::Commands;
use karb_core::command_tools::command_tools;
use serde_json::{Value, json};
use std::sync::{Arc, OnceLock};

pub type Desk = Arc<OnceLock<Host>>;

pub struct Host {
    pub assistant: Assistant,
    pub commands: Arc<Commands>,
}

impl Host {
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
