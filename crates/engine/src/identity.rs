//! Per-role agent identities: an agent never holds a permission its owner
//! lacks, nor one outside its role's tools. The kernel builds the actor.

use crate::config::EngineConfig;
use karb_core::auth::Actor;
use karb_core::command::{Autonomy, Commands};
use std::collections::BTreeMap;

/// Command name -> the permission that command requires.
pub fn tool_permissions(commands: &Commands) -> BTreeMap<String, String> {
    commands
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            Some((
                c["name"].as_str()?.to_owned(),
                c["permission"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

/// Command name -> its kernel autonomy. A command whose autonomy is not one
/// of `auto`, `ask` or `never` is left out (treated as unregistered).
pub fn tool_autonomy(commands: &Commands) -> BTreeMap<String, Autonomy> {
    commands
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let autonomy = match c["autonomy"].as_str()? {
                "auto" => Autonomy::Auto,
                "ask" => Autonomy::Ask,
                "never" => Autonomy::Never,
                _ => return None,
            };
            Some((c["name"].as_str()?.to_owned(), autonomy))
        })
        .collect()
}

/// The actor a role's runs execute as: the kernel's agent for `owner` in
/// that role, allowed the permission of each of the role's tools. The kernel
/// keeps it at or below the owner (`Actor::agent_in_role`). An unknown role
/// gets none.
pub fn role_actor(
    owner: &Actor,
    cfg: &EngineConfig,
    role: &str,
    tool_perms: &BTreeMap<String, String>,
) -> Actor {
    role_actor_with(owner, cfg, role, tool_perms, &[])
}

/// [`role_actor`] with `extra` permissions, held only when the owner holds
/// them, as every other.
pub(crate) fn role_actor_with(
    owner: &Actor,
    cfg: &EngineConfig,
    role: &str,
    tool_perms: &BTreeMap<String, String>,
    extra: &[String],
) -> Actor {
    let mut allowed: Vec<String> = cfg
        .agents
        .get(role)
        .into_iter()
        .flat_map(|a| a.tools.iter())
        .filter_map(|t| tool_perms.get(t))
        // The engine's own commands are for people: an agent never holds
        // the grant that decides its approvals or switches a workflow.
        .filter(|p| !p.starts_with("engine:"))
        .cloned()
        .collect();
    allowed.extend_from_slice(extra);
    Actor::agent_in_role(owner, role, &allowed)
}
