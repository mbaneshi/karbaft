//! The dashboard chat and the Bale bot as runs of the engine (issue #834,
//! package G). Nothing the assistant asks for runs: a page edit is simulated
//! and drafted, a record change is dry-run and proposed, and the one settle
//! step files them.
//!
//! Not here: the views a dashboard reply may carry (`views` on the chat
//! request) need `agent::answer`, which the kernel does not export. The
//! server keeps those turns on the kernel's path.

mod document;
mod history;
mod progress;
mod prompt;
mod replay;
mod sweep;
mod tools;
mod turn;

use crate::config::AgentDef;
use karb_core::agent::RecordProposals;
use karb_core::changeset::{Changesets, SIMULATED_COMMANDS};
use karb_core::command::Commands;
use karb_core::entity::{EntityDef, EntityStore};
use karb_core::settings::SettingsStore;
use std::sync::Arc;

pub use document::{MAX_DOCUMENT_CHARS, TurnDocument};
pub use progress::{TurnProgress, TurnState, TurnStep};
pub use prompt::{CAPPED_REPLY, STOPPED_REPLY};
pub use turn::{Assistant, AssistantEngine, ChatError, TurnOutcome};

/// The built-in role. A site's engine folder may not declare it.
pub const ASSISTANT_ROLE: &str = "assistant";
/// Model calls per turn, at most.
pub const MAX_MODEL_CALLS: u32 = 6;

/// What the assistant reads and drafts with.
#[derive(Clone)]
pub struct AssistantDeps {
    pub commands: Arc<Commands>,
    pub changesets: Changesets,
    pub settings: Arc<SettingsStore>,
    pub entities: EntityStore,
    /// The `page` entity; `None` without the site module (no page tools).
    pub page: Option<Arc<EntityDef>>,
    /// `None`: the turn offers no record tools.
    pub records: Option<RecordProposals>,
}

/// The assistant's role, from the command registry: the page edits the
/// preview can show, the record changes that opted in, and the three reads.
pub fn assistant_role(commands: &Commands, records: Option<&RecordProposals>) -> AgentDef {
    let mut offered: Vec<String> = SIMULATED_COMMANDS
        .iter()
        .filter(|c| commands.autonomy(c).is_some())
        .map(|c| (*c).to_owned())
        .collect();
    for type_ in records.iter().flat_map(|r| r.defs.keys()) {
        for verb in ["create", "update"] {
            let command = format!("{type_}.{verb}");
            if commands.autonomy(&command).is_some() {
                offered.push(command);
            }
        }
    }
    offered.extend(tools::READ_TOOLS.map(str::to_owned));
    AgentDef {
        role: ASSISTANT_ROLE.to_owned(),
        model_class: "chat".to_owned(),
        skills: Vec::new(),
        tools: offered,
        max_turns: MAX_MODEL_CALLS,
        per_run_usd: 0.0,
        node: "local".to_owned(),
        reads_untrusted: false,
        reads_sensitive: false,
    }
}
