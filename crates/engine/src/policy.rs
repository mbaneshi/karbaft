//! The risk-tier gate: may an agent's tool call run, wait for a human, or never run.
//! The tier comes from config, never from model output.

use crate::config::EngineConfig;
pub use crate::config::RiskTier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateDecision {
    Run,
    NeedsApproval,
    Deny { reason: String },
}

/// Fails closed: an unknown role, a tool outside the role's allow-list and an
/// untiered tool are all denied.
pub fn gate(cfg: &EngineConfig, role: &str, tool: &str) -> GateDecision {
    let deny = |reason: String| GateDecision::Deny { reason };
    let Some(agent) = cfg.agents.get(role) else {
        return deny(format!("unknown role `{role}`"));
    };
    if !agent.tools.iter().any(|t| t == tool) {
        return deny(format!(
            "tool `{tool}` is not in role `{role}`'s allow-list"
        ));
    }
    match cfg.policy.tiers.get(tool) {
        None => deny(format!("tool `{tool}` has no risk tier")),
        Some(RiskTier::R4) => deny(format!("tool `{tool}` is R4 and never runs for an agent")),
        Some(RiskTier::R3) => GateDecision::NeedsApproval,
        Some(RiskTier::R0 | RiskTier::R1 | RiskTier::R2) => GateDecision::Run,
    }
}
