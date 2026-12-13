//! The risk-tier gate: may an agent's tool call run, wait for a human, or never run.
//! The tier comes from config, never from model output. The kernel's autonomy for
//! the command is a floor under that tier: config may raise a tool's tier, never
//! lower it.

pub use crate::config::RiskTier;
use crate::config::{ConfigError, EngineConfig};
use karb_core::command::Autonomy;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateDecision {
    Run,
    NeedsApproval,
    Deny { reason: String },
}

/// The lowest tier the kernel allows for a command of this autonomy.
fn kernel_floor(autonomy: Autonomy) -> RiskTier {
    match autonomy {
        Autonomy::Auto => RiskTier::R0,
        Autonomy::Ask => RiskTier::R3,
        Autonomy::Never => RiskTier::R4,
    }
}

/// The tier a tool is governed at: the stricter of its config tier and the
/// kernel's floor for its autonomy. The gate decides on it, and the runner's
/// kill-switch check uses it, so the two never disagree.
pub fn floored_tier(tier: RiskTier, autonomy: Autonomy) -> RiskTier {
    tier.max(kernel_floor(autonomy))
}

fn kernel_word(autonomy: Autonomy) -> &'static str {
    match autonomy {
        Autonomy::Auto => "auto",
        Autonomy::Ask => "ask",
        Autonomy::Never => "never",
    }
}

/// Fails closed: an unknown role, a tool outside the role's allow-list, an
/// untiered tool and a tool that is not a registered command (`floor` is
/// `None`) are all denied. Otherwise the stricter of the config tier and the
/// kernel floor decides.
pub fn gate(cfg: &EngineConfig, role: &str, tool: &str, floor: Option<Autonomy>) -> GateDecision {
    let deny = |reason: String| GateDecision::Deny { reason };
    let Some(agent) = cfg.agents.get(role) else {
        return deny(format!("unknown role `{role}`"));
    };
    if !agent.tools.iter().any(|t| t == tool) {
        return deny(format!(
            "tool `{tool}` is not in role `{role}`'s allow-list"
        ));
    }
    let Some(&tier) = cfg.policy.tiers.get(tool) else {
        return deny(format!("tool `{tool}` has no risk tier"));
    };
    let Some(floor) = floor else {
        return deny(format!("tool `{tool}` is not a registered command"));
    };
    match floored_tier(tier, floor) {
        RiskTier::R4 => deny(format!("tool `{tool}` is R4 and never runs for an agent")),
        RiskTier::R3 => GateDecision::NeedsApproval,
        RiskTier::R0 | RiskTier::R1 | RiskTier::R2 => GateDecision::Run,
    }
}

/// Checks every tool of every agent against the kernel's command registry:
/// each must be a registered command, and its tier must not sit below the
/// kernel's floor. Returns the first violation, in role then tool order.
pub fn check_against_registry(
    cfg: &EngineConfig,
    autonomy: &BTreeMap<String, Autonomy>,
) -> Result<(), ConfigError> {
    for (role, agent) in &cfg.agents {
        for tool in &agent.tools {
            let Some(&kernel) = autonomy.get(tool) else {
                return Err(ConfigError::UnknownTool {
                    role: role.clone(),
                    tool: tool.clone(),
                });
            };
            // An untiered tool is a load error elsewhere.
            if let Some(&tier) = cfg.policy.tiers.get(tool)
                && tier < kernel_floor(kernel)
            {
                return Err(ConfigError::TierBelowKernel {
                    tool: tool.clone(),
                    kernel: kernel_word(kernel),
                });
            }
        }
    }
    Ok(())
}
