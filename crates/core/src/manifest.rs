//! What a module declares as plain data: its manifest and its app mounts.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub id: String,
    pub version: String,
    pub label: String,
    pub kernel: String,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub provides: Vec<String>,
    /// The modules whose rows this one's public pages show. While one of
    /// them is locked, they are not shown (`ModuleRegistry::shows`).
    #[serde(default)]
    pub reads: Vec<String>,
    /// The named reads of other modules this one asks (`<module>.<name>`).
    /// Unlike `reads` it closes nothing. An owner that is off answers none; it
    /// still answers one that also `reads` it when it was switched off by hand,
    /// as those pages stay open, and not when it is locked.
    #[serde(default)]
    pub asks: Vec<String>,
    /// What each ready role (secretary, orders, writer) may do of this
    /// module's own rights.
    #[serde(default)]
    pub roles: std::collections::BTreeMap<String, Vec<String>>,
}

pub(crate) fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    matches!(chars.next(), Some('a'..='z'))
        && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

/// A built browser app served under `/<prefix>/` from the directory the site
/// config names in `[apps] <module id>` (ADR 0027).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppMount {
    pub prefix: &'static str,
}
