//! Durable, governed AI agent runs (engine phase A).

pub mod agent;
pub mod alert;
pub mod approval;
pub mod assistant;
pub mod brief;
pub mod brief_today;
pub mod budget;
pub mod chat;
pub mod commands;
pub mod config;
pub mod control;
pub mod credit;
pub mod desk;
pub mod gateway;
pub mod identity;
pub mod journal;
mod owner_alerts;
pub mod park;
pub mod policy;
pub mod proactive;
pub mod retention;
pub mod run;
pub mod runner;
pub mod schema;
mod store;
pub mod workflow;

pub use alert::{Alert, AlertSink, FakeAlertSink, LogAlertSink};
pub use approval::{
    ApprovalError, ApprovalStore, EngineGuard, PendingApproval, register_approval_commands,
};
pub use assistant::{
    ASSISTANT_ROLE, Assistant, AssistantDeps, AssistantEngine, ChatError, MAX_DOCUMENT_CHARS,
    MAX_MODEL_CALLS, TurnDocument, TurnOutcome, TurnProgress, TurnState, TurnStep, assistant_role,
};
pub use budget::{BudgetDecision, BudgetGuard, BudgetScope};
pub use commands::{Workflows, register_engine_commands};
pub use config::{
    AgentDef, Budgets, ConfigError, ConfigHash, ConfigStore, EngineConfig, Nodes, PolicyFile,
    RiskTier, Routing, load_dir,
};
pub use control::{Control, ControlDecision, register_control_commands};
pub use credit::{
    CostModel, Credit, CreditSource, CreditWatch, ExchangeRate, ProviderCost, runway_days,
};
pub use gateway::{Gateway, GuardLimits, Guarded};
pub use identity::{role_actor, tool_autonomy, tool_permissions};
pub use journal::{
    Journal, Provenance, StepKind, StepRecord, StepStatus, ToolOutcome, effect_applied,
    effect_cause, effect_key, run_tool,
};
pub use owner_alerts::OwnerAlertSink;
pub use park::{ApprovalLookup, ApprovalStatus, Scheduler, TickReport};
pub use policy::{GateDecision, check_against_registry, gate};
pub use retention::{Swept, sweep_records};
pub use run::{
    CHAT_KIND, Claim, Lease, NewRun, RUN_KIND, RunId, RunRow, RunStatus, RunStore, Started,
    StartedChat,
};
pub use runner::{Ending, EngineDeps, Halted, RunKind, Runner};
pub use workflow::{FixedStep, PromptDef, StepDef, WorkflowDef, WorkflowStore, WorkflowSwitch};
