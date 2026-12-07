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
    /// Behind a reverse proxy: take the client address from the last
    /// `X-Forwarded-For` entry (the one our proxy appended) instead of the
    /// TCP peer. Off by default: the header is client-controlled.
    #[serde(default)]
    pub trust_proxy: bool,
}

/// `[bale]`. Deserialized by hand from a raw TOML value so that no error
/// about this section can quote what was written in it (the token).
#[derive(Clone)]
pub struct BaleConfig {
    /// Secret: never logged, never shown by `Debug` or in config errors.
    pub token: String,
    pub api_base: url::Url,
}

impl<'de> Deserialize<'de> for BaleConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<BaleConfig, D::Error> {
        use serde::de::Error;
        // Any well-formed TOML value deserializes into `Value`, so the errors
        // below are the only ones this section can raise, and none of them
        // includes a value.
        let toml::Value::Table(t) = toml::Value::deserialize(d)? else {
            return Err(D::Error::custom("[bale] must be a table"));
        };
        if let Some(k) = t
            .keys()
            .find(|k| !matches!(k.as_str(), "token" | "api_base"))
        {
            let k: String = k.chars().take(32).collect();
            return Err(D::Error::custom(format!(
                "unknown key `{k}` in [bale]; expected `token` or `api_base`"
            )));
        }
        let token = match t.get("token") {
            Some(toml::Value::String(s)) if !s.trim().is_empty() => s.clone(),
            Some(toml::Value::String(_)) => return Err(D::Error::custom("[bale] token is empty")),
            Some(_) => return Err(D::Error::custom("[bale] token must be a string")),
            None => return Err(D::Error::custom("[bale] token is missing")),
        };
        let api_base = match t.get("api_base") {
            None => default_bale_api_base(),
            Some(toml::Value::String(s)) => url::Url::parse(s).map_err(|e| {
                D::Error::custom(format!("[bale] api_base is not a valid url: {e}"))
            })?,
            Some(_) => return Err(D::Error::custom("[bale] api_base must be a string")),
        };
        Ok(BaleConfig { token, api_base })
    }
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
        // toml's `Display` quotes the offending source lines, which may hold
        // the Bale token: report the message and the line number only.
        let config: Config = toml::from_str(&text).map_err(|e| {
            let line = e
                .span()
                .map(|r| text[..r.start.min(text.len())].matches('\n').count() + 1);
            match line {
                Some(n) => anyhow::anyhow!(
                    "parsing config {}: line {n}: {}",
                    path.display(),
                    e.message()
                ),
                None => anyhow::anyhow!("parsing config {}: {}", path.display(), e.message()),
            }
        })?;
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
