//! Declarative engine configuration: load a directory of TOML files, validate
//! it, hash it, and pin each hash to its body so a running run keeps the
//! config it started with.
//!
//! Errors name the file and the key, never a value: a bad line may hold a
//! secret, and `toml`'s own error text quotes source snippets.

use crate::assistant::ASSISTANT_ROLE;
use crate::workflow::{self, PromptDef, WorkflowDef};
use karb_core::clock::{Clock, to_db};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
pub enum RiskTier {
    R0,
    R1,
    R2,
    R3,
    R4,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AgentDef {
    pub role: String,
    pub model_class: String,
    /// Not enforced in phase A: no skill loader reads it yet.
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub tools: Vec<String>,
    /// Not enforced in phase A: the runner checks the run's own `max_turns`,
    /// set by whoever creates the run.
    pub max_turns: u32,
    /// Not enforced in phase A: the budget guard checks the run's own
    /// `budget_usd_micros`, set by whoever creates the run.
    pub per_run_usd: f64,
    /// Not enforced in phase A: every role runs on `nodes.this_node`; a later
    /// multi-node phase will place roles by this.
    pub node: String,
    /// Required, like `reads_sensitive`: the Rule of Two check must not pass
    /// because a flag was left out.
    pub reads_untrusted: bool,
    pub reads_sensitive: bool,
}

/// `AgentDef` fields with no default; a file that omits one fails to load.
const REQUIRED_AGENT_FLAGS: [&str; 2] = ["reads_untrusted", "reads_sensitive"];

/// class -> node -> ordered provider ids.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Routing {
    pub classes: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Budgets {
    /// Not enforced in phase A: the runner checks the run's own `max_turns`,
    /// set by whoever creates the run.
    #[serde(default = "d_max_turns")]
    pub max_turns: u32,
    /// Not enforced in phase A: the budget guard checks the run's own
    /// `budget_usd_micros`, set by whoever creates the run.
    #[serde(default = "d_per_run_usd")]
    pub per_run_usd: f64,
    #[serde(default = "d_per_role_day_usd")]
    pub per_role_day_usd: f64,
    #[serde(default = "d_global_day_usd")]
    pub global_day_usd: f64,
    #[serde(default = "d_global_month_usd")]
    pub global_month_usd: f64,
    #[serde(default = "d_alert_percents")]
    pub alert_percents: Vec<u8>,
    #[serde(default = "d_max_pending_approvals")]
    pub max_pending_approvals: u32,
    /// How long an approval waits for a human before it expires; must be
    /// greater than zero.
    #[serde(default = "d_approval_ttl_hours")]
    pub approval_ttl_hours: u32,
    /// Not enforced in phase A: no outbound channel counts its sends yet; a
    /// later phase's channel senders will.
    #[serde(default = "d_max_sends_per_channel_day")]
    pub max_sends_per_channel_day: u32,
    #[serde(default = "d_breaker_failures")]
    pub breaker_failures: u32,
    #[serde(default = "d_breaker_open_minutes")]
    pub breaker_open_minutes: u32,
    #[serde(default = "d_max_attempts_per_provider")]
    pub max_attempts_per_provider: u32,
    #[serde(default = "d_runway_alert_days")]
    pub runway_alert_days: f64,
    /// How long a claim or a renew holds a run; must be greater than zero.
    #[serde(default = "d_run_lease_secs")]
    pub run_lease_secs: u32,
    /// What a model call is charged when its real cost is unknown, and the
    /// pre-call estimate for the budget preflight.
    #[serde(default = "d_estimate_per_call_usd")]
    pub estimate_per_call_usd: f64,
}

fn d_max_turns() -> u32 {
    30
}
fn d_per_run_usd() -> f64 {
    0.30
}
fn d_per_role_day_usd() -> f64 {
    2.0
}
fn d_global_day_usd() -> f64 {
    6.0
}
fn d_global_month_usd() -> f64 {
    120.0
}
fn d_alert_percents() -> Vec<u8> {
    vec![50, 80, 100]
}
fn d_max_pending_approvals() -> u32 {
    20
}
/// The kernel's default wait for a decision: one definition of it.
fn d_approval_ttl_hours() -> u32 {
    u32::try_from(karb_core::proposal::DEFAULT_TTL_HOURS).expect("a positive number of hours")
}
fn d_max_sends_per_channel_day() -> u32 {
    15
}
fn d_breaker_failures() -> u32 {
    3
}
fn d_breaker_open_minutes() -> u32 {
    15
}
fn d_max_attempts_per_provider() -> u32 {
    3
}
fn d_runway_alert_days() -> f64 {
    7.0
}
fn d_run_lease_secs() -> u32 {
    60
}
fn d_estimate_per_call_usd() -> f64 {
    0.01
}

impl Default for Budgets {
    fn default() -> Budgets {
        Budgets {
            max_turns: d_max_turns(),
            per_run_usd: d_per_run_usd(),
            per_role_day_usd: d_per_role_day_usd(),
            global_day_usd: d_global_day_usd(),
            global_month_usd: d_global_month_usd(),
            alert_percents: d_alert_percents(),
            max_pending_approvals: d_max_pending_approvals(),
            approval_ttl_hours: d_approval_ttl_hours(),
            max_sends_per_channel_day: d_max_sends_per_channel_day(),
            breaker_failures: d_breaker_failures(),
            breaker_open_minutes: d_breaker_open_minutes(),
            max_attempts_per_provider: d_max_attempts_per_provider(),
            runway_alert_days: d_runway_alert_days(),
            run_lease_secs: d_run_lease_secs(),
            estimate_per_call_usd: d_estimate_per_call_usd(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PolicyFile {
    pub tiers: BTreeMap<String, RiskTier>,
    /// Tools that send outside the company, beyond those tiered `R3` or
    /// higher (which count as outbound anyway). Each must have a tier.
    #[serde(default)]
    pub outbound_tools: BTreeSet<String>,
    /// Writes that stay inside the business. A tool listed here does not
    /// count as outbound for the Rule of Two when its tier is `R3` or
    /// higher, so a person still approves every call. Anything not listed
    /// counts as before. Each must have a tier and must not be in
    /// `outbound_tools`.
    #[serde(default)]
    pub internal_writes: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Nodes {
    pub this_node: String,
    /// Not enforced in phase A: every role runs on `this_node`; a later
    /// multi-node phase will place roles by this.
    pub roles: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EngineConfig {
    /// Keyed by `AgentDef.role`.
    pub agents: BTreeMap<String, AgentDef>,
    pub routing: Routing,
    pub budgets: Budgets,
    pub policy: PolicyFile,
    pub nodes: Nodes,
    /// Keyed by `WorkflowDef.name`, from `workflows/<name>.toml`.
    #[serde(default)]
    pub workflows: BTreeMap<String, WorkflowDef>,
    /// Prompt texts by name, from `prompts/<name>.toml`.
    #[serde(default)]
    pub prompts: BTreeMap<String, String>,
}

/// sha256 hex over the sorted relative paths and bytes of the config files.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConfigHash(pub String);

impl ConfigHash {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("config: cannot read {file}")]
    Io { file: String },
    #[error("config: {file}: invalid{}", fmt_where(.line, .key))]
    Parse {
        file: String,
        line: Option<usize>,
        key: Option<String>,
    },
    #[error("config: role `{role}` is declared by more than one agent file ({file})")]
    DuplicateRole { role: String, file: String },
    #[error("config: role `{role}` reads untrusted and sensitive data and holds an outbound tool")]
    RuleOfTwo { role: String },
    #[error("config: role `{role}` uses tool `{tool}` which has no tier in policy.tiers")]
    UntieredTool { role: String, tool: String },
    #[error("config: role `{role}` uses tool `{tool}`, which is not a registered command")]
    UnknownTool { role: String, tool: String },
    #[error("config: tool `{tool}` is `{kernel}` in the kernel; its tier is too low")]
    TierBelowKernel { tool: String, kernel: &'static str },
    #[error("config: the role `{role}` is built in and may not be declared")]
    ReservedRole { role: String },
    #[error("config: {file}: `{key}` must be greater than zero")]
    Zero { file: String, key: String },
    #[error("config: {file}: required field `{field}` is missing")]
    MissingField { file: String, field: String },
    #[error("config: {file}: outbound tool `{tool}` has no tier in policy.tiers")]
    UntieredOutboundTool { file: String, tool: String },
    #[error("config: {file}: internal write `{tool}` has no tier in policy.tiers")]
    UntieredInternalWrite { file: String, tool: String },
    #[error("config: tool `{tool}` is listed as both outbound and an internal write")]
    OutboundAndInternal { tool: String },
    /// `problem` is one fixed word (see `workflow::validate`).
    #[error("config: {file}: invalid workflow ({problem})")]
    Workflow { file: String, problem: &'static str },
}

fn fmt_where(line: &Option<usize>, key: &Option<String>) -> String {
    match (line, key) {
        (Some(l), Some(k)) => format!(" at line {l}, key `{k}`"),
        (Some(l), None) => format!(" at line {l}"),
        _ => String::new(),
    }
}

/// Parse one file. The `toml` error text can quote the offending value, so it
/// is dropped: only the line number and the key left of `=` survive.
fn parse<T: DeserializeOwned>(file: &str, text: &str) -> Result<T, ConfigError> {
    toml::from_str(text).map_err(|e| {
        let start = e.span().map(|s| s.start.min(text.len()));
        let line = start.map(|s| text[..s].matches('\n').count() + 1);
        let key = line
            .and_then(|l| text.lines().nth(l - 1))
            .and_then(|l| l.split_once('='))
            .map(|(k, _)| k.trim().to_string())
            .filter(|k| {
                !k.is_empty()
                    && k.chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
            });
        ConfigError::Parse {
            file: file.to_string(),
            line,
            key,
        }
    })
}

/// Config files only: regular `*.toml` files, no dotfiles or dot-directories.
fn collect(dir: &Path, rel: &Path, out: &mut Vec<PathBuf>) -> Result<(), ConfigError> {
    let io = |p: &Path| ConfigError::Io {
        file: p.display().to_string(),
    };
    for entry in std::fs::read_dir(dir.join(rel)).map_err(|_| io(rel))? {
        let entry = entry.map_err(|_| io(rel))?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let r = rel.join(&name);
        let ft = entry.file_type().map_err(|_| io(&r))?;
        if ft.is_dir() {
            collect(dir, &r, out)?;
        } else if ft.is_file() && r.extension().is_some_and(|e| e == "toml") {
            out.push(r);
        }
    }
    Ok(())
}

pub fn load_dir(dir: &Path) -> Result<(EngineConfig, ConfigHash), ConfigError> {
    let mut files = Vec::new();
    collect(dir, Path::new(""), &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for rel in &files {
        let name = rel.to_string_lossy().replace('\\', "/");
        let bytes =
            std::fs::read(dir.join(rel)).map_err(|_| ConfigError::Io { file: name.clone() })?;
        hasher.update((name.len() as u64).to_be_bytes());
        hasher.update(name.as_bytes());
        hasher.update((bytes.len() as u64).to_be_bytes());
        hasher.update(&bytes);
        let text = String::from_utf8(bytes).map_err(|_| ConfigError::Parse {
            file: name.clone(),
            line: None,
            key: None,
        })?;
        texts.insert(name, text);
    }
    let hash = ConfigHash(
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
    );

    let get = |name: &str| {
        texts
            .get(name)
            .ok_or_else(|| ConfigError::Io { file: name.into() })
    };
    let mut agents = BTreeMap::new();
    for (name, text) in &texts {
        if name.starts_with("agents/") && name.ends_with(".toml") {
            let table: toml::Table = parse(name, text)?;
            if let Some(field) = REQUIRED_AGENT_FLAGS
                .iter()
                .find(|f| !table.contains_key(**f))
            {
                return Err(ConfigError::MissingField {
                    file: name.clone(),
                    field: (*field).to_string(),
                });
            }
            let a: AgentDef = parse(name, text)?;
            if a.role == ASSISTANT_ROLE {
                return Err(ConfigError::ReservedRole { role: a.role });
            }
            if agents.contains_key(&a.role) {
                return Err(ConfigError::DuplicateRole {
                    role: a.role,
                    file: name.clone(),
                });
            }
            agents.insert(a.role.clone(), a);
        }
    }
    // The key is the file's name; `workflow::validate` checks it against
    // the name inside.
    let stem = |name: &str, folder: &str| {
        name.strip_prefix(folder)
            .and_then(|n| n.strip_suffix(".toml"))
            .filter(|n| !n.contains('/'))
            .map(str::to_owned)
    };
    let mut workflows = BTreeMap::new();
    let mut prompts = BTreeMap::new();
    for (name, text) in &texts {
        if let Some(stem) = stem(name, "workflows/") {
            workflows.insert(stem, parse::<WorkflowDef>(name, text)?);
        } else if let Some(stem) = stem(name, "prompts/") {
            prompts.insert(stem, parse::<PromptDef>(name, text)?.text);
        }
    }
    let cfg = EngineConfig {
        agents,
        routing: parse("routing.toml", get("routing.toml")?)?,
        budgets: parse("budgets.toml", get("budgets.toml")?)?,
        policy: parse("policy.toml", get("policy.toml")?)?,
        nodes: parse("nodes.toml", get("nodes.toml")?)?,
        workflows,
        prompts,
    };
    validate(&cfg)?;
    Ok((cfg, hash))
}

fn validate(cfg: &EngineConfig) -> Result<(), ConfigError> {
    if cfg.budgets.run_lease_secs == 0 {
        return Err(ConfigError::Zero {
            file: "budgets.toml".into(),
            key: "run_lease_secs".into(),
        });
    }
    if cfg.budgets.approval_ttl_hours == 0 {
        return Err(ConfigError::Zero {
            file: "budgets.toml".into(),
            key: "approval_ttl_hours".into(),
        });
    }
    for tool in &cfg.policy.outbound_tools {
        if !cfg.policy.tiers.contains_key(tool) {
            return Err(ConfigError::UntieredOutboundTool {
                file: "policy.toml".into(),
                tool: tool.clone(),
            });
        }
    }
    for tool in &cfg.policy.internal_writes {
        if !cfg.policy.tiers.contains_key(tool) {
            return Err(ConfigError::UntieredInternalWrite {
                file: "policy.toml".into(),
                tool: tool.clone(),
            });
        }
        if cfg.policy.outbound_tools.contains(tool) {
            return Err(ConfigError::OutboundAndInternal { tool: tool.clone() });
        }
    }
    // Outbound for the Rule of Two: listed in `outbound_tools`, or tiered R3
    // ("sends outside the company") or higher and not listed as an internal
    // write. Fails closed when the lists and the tiers drift apart.
    let outbound = |t: &String| {
        cfg.policy.outbound_tools.contains(t)
            || (cfg
                .policy
                .tiers
                .get(t)
                .is_some_and(|&tier| tier >= RiskTier::R3)
                && !cfg.policy.internal_writes.contains(t))
    };
    for (role, a) in &cfg.agents {
        for tool in &a.tools {
            if !cfg.policy.tiers.contains_key(tool) {
                return Err(ConfigError::UntieredTool {
                    role: role.clone(),
                    tool: tool.clone(),
                });
            }
        }
        if a.reads_untrusted && a.reads_sensitive && a.tools.iter().any(outbound) {
            return Err(ConfigError::RuleOfTwo { role: role.clone() });
        }
    }
    workflow::validate(cfg)
}

impl EngineConfig {
    /// This config with the built-in assistant role added.
    pub fn with_assistant(mut self, role: AgentDef) -> Result<EngineConfig, ConfigError> {
        if self.agents.contains_key(&role.role) {
            return Err(ConfigError::ReservedRole { role: role.role });
        }
        self.agents.insert(role.role.clone(), role);
        Ok(self)
    }
}

/// Content-addressed store of the configs runs started under.
#[derive(Clone)]
pub struct ConfigStore {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
}

impl ConfigStore {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> ConfigStore {
        ConfigStore { pool, clock }
    }

    /// First write wins: pinning a hash that exists is a no-op.
    pub async fn pin(&self, hash: &ConfigHash, body: &EngineConfig) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT OR IGNORE INTO engine_config_version (hash, body, loaded_at) VALUES (?, ?, ?)",
        )
        .bind(hash.as_str())
        .bind(serde_json::to_string(body)?)
        .bind(to_db(self.clock.now()))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get(&self, hash: &ConfigHash) -> anyhow::Result<Option<EngineConfig>> {
        let body: Option<String> =
            sqlx::query_scalar("SELECT body FROM engine_config_version WHERE hash = ?")
                .bind(hash.as_str())
                .fetch_optional(&self.pool)
                .await?;
        Ok(body.map(|b| serde_json::from_str(&b)).transpose()?)
    }
}
