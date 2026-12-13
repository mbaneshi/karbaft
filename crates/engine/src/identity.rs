//! Per-role agent identities: an agent never holds a permission its owner
//! lacks, nor one outside its role's tools.

use crate::config::EngineConfig;
use karb_core::auth::{Actor, ActorKind};
use karb_core::command::Commands;
use std::collections::{BTreeMap, BTreeSet};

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

/// The actor a role's runs execute as. Permissions are exact strings (never a
/// wildcard): the permission of each of the role's tools that the owner's
/// agent identity holds. An unknown role gets none. A `changeset:` permission
/// is never granted, even when the owner's `*:*` covers it: an agent never
/// decides changesets (`Actor::agent_for`).
pub fn role_actor(
    owner: &Actor,
    cfg: &EngineConfig,
    role: &str,
    tool_perms: &BTreeMap<String, String>,
) -> Actor {
    let ceiling = Actor::agent_for(owner);
    let perms: BTreeSet<String> = cfg
        .agents
        .get(role)
        .into_iter()
        .flat_map(|a| a.tools.iter())
        .filter_map(|t| tool_perms.get(t))
        .filter(|p| !p.starts_with("changeset:") && ceiling.can(p))
        .cloned()
        .collect();
    Actor {
        sub: format!("agent:{role}"),
        username: format!("agent:{role}"),
        perms: perms.into_iter().collect(),
        kind: ActorKind::Agent,
    }
}
