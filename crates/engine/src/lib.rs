//! Durable, governed AI agent runs (engine phase A).

pub mod alert;
pub mod approval;
pub mod budget;
pub mod config;
pub mod control;
pub mod credit;
pub mod gateway;
pub mod identity;
pub mod journal;
pub mod park;
pub mod policy;
pub mod run;
pub mod runner;
pub mod schema;

pub use alert::{Alert, AlertSink, FakeAlertSink};
pub use approval::{ApprovalError, ApprovalStore, PendingApproval, register_approval_commands};
pub use budget::{BudgetDecision, BudgetGuard, BudgetScope};
pub use config::{
    AgentDef, Budgets, ConfigError, ConfigHash, ConfigStore, EngineConfig, Nodes, PolicyFile,
    RiskTier, Routing, load_dir,
};
pub use control::{Control, ControlDecision, register_control_commands};
pub use credit::CostModel;
pub use gateway::{Gateway, GuardLimits, Guarded};
pub use identity::{role_actor, tool_permissions};
pub use journal::{
    Journal, Provenance, StepKind, StepRecord, StepStatus, ToolOutcome, effect_applied, effect_key,
    run_tool,
};
pub use park::{ApprovalLookup, ApprovalStatus, Scheduler, TickReport};
pub use policy::{GateDecision, gate};
pub use run::{Lease, NewRun, RunId, RunRow, RunStatus, RunStore};
pub use runner::{EngineDeps, Runner};
