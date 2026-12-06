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
