//! The site agent: the business brain it reads before editing the site, and
//! the chat turn that queues its edits for the owner's approval.

pub mod answer;
pub mod brain;
mod record;
pub use crate::capability::telemetry;
pub mod tools;
pub mod turn;

pub use answer::{Choice, Choices, TurnOptions};
pub use brain::{Brain, Faq, Service, brain_prompt};
pub use record::update_input;
pub use turn::{
    ASSISTANT_ORIGIN, AgentDeps, AgentError, RecordProposals, TurnOutcome, conversation,
    conversation_with_views, run_bot_turn, run_turn, run_turn_with,
};
