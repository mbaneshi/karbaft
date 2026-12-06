//! Per-site configuration, loaded from a TOML file. Nothing here is global:
//! every path, address and URL comes from the file, so several sites can run
//! side by side from the same binary.

use anyhow::Context;
use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub data_dir: PathBuf,
    pub bind: SocketAddr,
    pub base_url: url::Url,
    #[serde(default)]
    pub key_file: Option<PathBuf>,
    /// IANA zone name for rendering local time; storage stays UTC.
    #[serde(default = "default_tz")]
    pub timezone: String,
    /// The Bale bot (bring-your-own token, ruling S1-R4). Absent: no
    /// messenger capability, and outbox rows for Bale wait.
    #[serde(default)]
    pub bale: Option<BaleConfig>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaleConfig {
    /// Secret: never logged, never shown by `Debug`.
    pub token: String,
    #[serde(default = "default_bale_api_base")]
    pub api_base: url::Url,
}

impl std::fmt::Debug for BaleConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaleConfig")
            .field("token", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

fn default_bale_api_base() -> url::Url {
    url::Url::parse("https://tapi.bale.ai/").expect("static url")
}

fn default_tz() -> String {
    "Asia/Tehran".to_owned()
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Config> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading config {}", path.display()))?;
        let config: Config =
            toml::from_str(&text).with_context(|| format!("parsing config {}", path.display()))?;
        config.timezone.parse::<chrono_tz::Tz>().map_err(|e| {
            anyhow::anyhow!(
                "invalid timezone {:?} in config {}: {e}",
                config.timezone,
                path.display()
            )
        })?;
        Ok(config)
    }

    /// The site's time zone; validated by `load`.
    pub fn tz(&self) -> chrono_tz::Tz {
        self.timezone.parse().unwrap_or(chrono_tz::Asia::Tehran)
    }
}
