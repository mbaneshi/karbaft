//! Hub configuration: a TOML file (mode 0600 in production).
//!
//! Errors here never echo file contents or values, so a misplaced secret
//! cannot leak through a log line.

use anyhow::{Context, bail};
use serde::Deserialize;
use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};
use url::{Host, Url};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub db_path: PathBuf,
    /// File holding the Bale bot token; never the token itself.
    pub bale_token_file: PathBuf,
    /// Override of the Bale API base (tests, mirrors).
    pub bale_api_base: Option<Url>,
    pub sites: Vec<SiteEntry>,
    /// Bale user ids (decimal digits) the hub answers. Empty (the default):
    /// everyone. Non-empty: anyone else gets one fixed "private bot" text and
    /// never reaches a site. Never logged.
    #[serde(default)]
    pub allowed_users: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct SiteEntry {
    /// `^[a-z0-9]{1,32}$`. Must equal the site's link code prefix (its
    /// `[bot] site_prefix`, else the first label of its public `base_url`
    /// host): codes are `<prefix>-<6 digits>` and the hub routes a code to
    /// the site whose id is that prefix.
    pub id: String,
    /// Loopback only: sites run on the same host as the hub.
    pub base_url: Url,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("db_path", &self.db_path)
            .field("bale_token_file", &"<redacted>")
            .field("bale_api_base", &self.bale_api_base)
            .field("sites", &self.sites)
            .field("allowed_users", &self.allowed_users.len())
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
        if self.sites.is_empty() {
            bail!("config needs at least one [[sites]] entry");
        }
        let mut seen = HashSet::new();
        for (i, site) in self.sites.iter().enumerate() {
            let n = i + 1;
            let id_ok = (1..=32).contains(&site.id.len())
                && site
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
            if !id_ok {
                bail!("site {n}: id must match ^[a-z0-9]{{1,32}}$");
            }
            if !seen.insert(site.id.as_str()) {
                bail!("site {n}: duplicate site id");
            }
            let u = &site.base_url;
            if !matches!(u.scheme(), "http" | "https") {
                bail!("site {n}: base_url must be http or https");
            }
            if !u.username().is_empty() || u.password().is_some() {
                bail!("site {n}: base_url must not carry credentials");
            }
            let loopback = match u.host() {
                Some(Host::Domain(d)) => d.eq_ignore_ascii_case("localhost"),
                Some(Host::Ipv4(ip)) => ip.is_loopback(),
                Some(Host::Ipv6(ip)) => ip.is_loopback(),
                None => false,
            };
            if !loopback {
                bail!("site {n}: base_url host must be loopback (127.0.0.1, ::1 or localhost)");
            }
        }
        for (i, user) in self.allowed_users.iter().enumerate() {
            let ok = (1..=32).contains(&user.len()) && user.bytes().all(|b| b.is_ascii_digit());
            if !ok {
                bail!(
                    "allowed_users entry {}: must be a Bale user id of 1 to 32 ASCII digits",
                    i + 1
                );
            }
        }
        Ok(())
    }
}
