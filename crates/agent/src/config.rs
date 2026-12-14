//! Agent configuration: `/etc/karb-agent/agent.toml`.
//!
//! Errors here never echo file contents or values, so a misplaced secret
//! cannot leak through a log line.

use crate::verbs;
use anyhow::{Context, bail};
use karb_fleet_proto::PublicKey;
use serde::Deserialize;
use std::fmt;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// `^[a-z0-9-]{1,32}$`.
    pub host_id: String,
    /// A tunnel address; never a wildcard (checked by `self-test` and serve).
    pub listen: SocketAddr,
    /// Base64 Ed25519 public keys of the control room; at least one.
    pub trusted_keys: Vec<String>,
    /// Verbs this host answers; anything else is 404. Default: the read
    /// verbs only (`ping`, `status`, `capabilities`); a lifecycle verb
    /// (`provision`, `suspend`, `resume`) and `job` must be listed.
    #[serde(default = "default_allowed_verbs")]
    pub allowed_verbs: Vec<String>,
    /// argv prefix of the root wrapper; the verb (`status`) is appended.
    #[serde(default = "default_ops_command")]
    pub ops_command: Vec<String>,
    /// Status file written by `karb-offsite`; a missing file means "no offsite".
    #[serde(default = "default_offsite_status")]
    pub offsite_status: Option<PathBuf>,
    /// Filesystem whose free space is reported.
    #[serde(default = "default_disk_path")]
    pub disk_path: PathBuf,
    /// Where lifecycle verbs write job files for the root job runner.
    #[serde(default = "default_spool_dir")]
    pub spool_dir: PathBuf,
    /// Where the job runner writes one state file per job.
    #[serde(default = "default_state_dir")]
    pub state_dir: PathBuf,
    /// Where the job runner leaves a one-time setup token for `job`.
    #[serde(default = "default_result_dir")]
    pub result_dir: PathBuf,
}

fn default_allowed_verbs() -> Vec<String> {
    ["ping", "status", "capabilities"]
        .map(String::from)
        .to_vec()
}

fn default_ops_command() -> Vec<String> {
    ["sudo", "-n", "/usr/local/sbin/karb-agent-ops"]
        .map(String::from)
        .to_vec()
}

fn default_offsite_status() -> Option<PathBuf> {
    Some(PathBuf::from("/var/lib/karb-offsite/offsite-status.json"))
}

fn default_disk_path() -> PathBuf {
    PathBuf::from("/var/lib")
}

fn default_spool_dir() -> PathBuf {
    PathBuf::from("/var/lib/karb-agent/jobs")
}

fn default_state_dir() -> PathBuf {
    PathBuf::from("/var/lib/karb-agent/state")
}

fn default_result_dir() -> PathBuf {
    PathBuf::from("/var/lib/karb-agent/results")
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("host_id", &self.host_id)
            .field("listen", &self.listen)
            .field("trusted_keys", &self.trusted_keys.len())
            .field("allowed_verbs", &self.allowed_verbs)
            .field("ops_command", &self.ops_command)
            .field("offsite_status", &self.offsite_status)
            .field("disk_path", &self.disk_path)
            .field("spool_dir", &self.spool_dir)
            .field("state_dir", &self.state_dir)
            .field("result_dir", &self.result_dir)
            .finish()
    }
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Config> {
        let text = std::fs::read_to_string(path).context("cannot read the config file")?;
        Config::parse(&text)
    }

    pub fn parse(text: &str) -> anyhow::Result<Config> {
        let config: Config = toml::from_str(text).map_err(|e| {
            // The toml error text quotes the offending source line; keep the
            // position only.
            let line = e
                .span()
                .map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
            match line {
                Some(n) => anyhow::anyhow!("config is invalid near line {n}"),
                None => anyhow::anyhow!("config is invalid"),
            }
        })?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> anyhow::Result<()> {
        let id_ok = (1..=32).contains(&self.host_id.len())
            && self
                .host_id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if !id_ok {
            bail!("host_id must match ^[a-z0-9-]{{1,32}}$");
        }
        if self.trusted_keys.is_empty() {
            bail!("trusted_keys needs at least one key");
        }
        for (i, name) in self.allowed_verbs.iter().enumerate() {
            if verbs::find(name).is_none() {
                bail!("allowed_verbs entry {}: not a v1 verb", i + 1);
            }
        }
        if self.ops_command.first().is_none_or(|c| c.is_empty()) {
            bail!("ops_command must name a program");
        }
        Ok(())
    }

    /// Decode `trusted_keys`. The error names the entry, never its value.
    pub fn public_keys(&self) -> anyhow::Result<Vec<PublicKey>> {
        self.trusted_keys
            .iter()
            .enumerate()
            .map(|(i, k)| {
                PublicKey::from_base64(k).map_err(|_| {
                    anyhow::anyhow!(
                        "trusted_keys entry {}: not a base64 Ed25519 public key",
                        i + 1
                    )
                })
            })
            .collect()
    }
}

/// The agent must bind a tunnel address, never every interface.
pub fn check_listen(addr: &SocketAddr) -> anyhow::Result<()> {
    if addr.ip().to_canonical().is_unspecified() {
        bail!("listen must be a tunnel address, not a wildcard (0.0.0.0 or ::)");
    }
    Ok(())
}

/// `ops_command[0]` exists: a path as given, or a bare name on `PATH`.
pub fn check_program(program: &str) -> anyhow::Result<PathBuf> {
    let found = if program.contains('/') {
        let p = PathBuf::from(program);
        p.is_file().then_some(p)
    } else {
        std::env::var_os("PATH").and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|d| d.join(program))
                .find(|p| p.is_file())
        })
    };
    found.ok_or_else(|| anyhow::anyhow!("ops_command program not found: {program}"))
}
