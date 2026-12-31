//! Per-site configuration, loaded from a TOML file. Nothing here is global:
//! every path, address and URL comes from the file, so several sites can run
//! side by side from the same binary.

use anyhow::Context;
use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

pub use crate::lane::Lane;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub data_dir: PathBuf,
    /// `lane = "iran"` (the default) or `"foreign"` (ADR 0029). Read today
    /// only where the brand is chosen: a foreign site without a `brand/`
    /// folder shows no brand.
    #[serde(default)]
    pub lane: Lane,
    pub bind: SocketAddr,
    pub base_url: url::Url,
    /// IANA zone name for rendering local time; storage stays UTC.
    #[serde(default = "default_tz")]
    pub timezone: String,
    /// Whose phone numbers a bare number is read as: `IR` (the default) or
    /// `PT`. Its own key, not the lane. It is chosen when the site is made:
    /// changing it on a site that already has records is not supported.
    #[serde(default)]
    pub country: crate::types::phone::Country,
    /// The site's currency (ADR 0609): the key a site that is not rial must
    /// carry. Absent: keep the stored one (rial while there is none). Only
    /// `IRR` is open for now; reading the key refuses the rest.
    #[serde(default, deserialize_with = "open_currency")]
    pub currency: Option<crate::money::Currency>,
    /// The dashboard languages this site offers its people, from `fa`, `en` and `pt`. Absent: the
    /// default rule (Persian and English, and Portuguese on a Portuguese site). A person keeps
    /// a language they already chose.
    #[serde(default)]
    pub dashboard_languages: Option<Vec<String>>,
    /// The Bale bot (bring-your-own token, ruling S1-R4). Absent: no
    /// messenger capability, and outbox rows for Bale wait.
    #[serde(default)]
    pub bale: Option<BaleConfig>,
    /// `[[ai]]`: OpenAI-compatible providers (AvalAI, a local model). Order
    /// is failover order. Empty: no ai capability.
    #[serde(default)]
    pub ai: Vec<AiConfig>,
    /// `[[sms]]`: SMS providers (`provider = "kavenegar"`). Order is failover
    /// order. Empty: no sms capability.
    #[serde(default)]
    pub sms: Vec<SmsConfig>,
    /// Behind a reverse proxy: take the client address from the last
    /// `X-Forwarded-For` entry (the one our proxy appended) instead of the
    /// TCP peer. Off by default: the header is client-controlled.
    #[serde(default)]
    pub trust_proxy: bool,
    /// `[zibal]`: the payment gateway for wallet top-ups. Absent: no
    /// payments capability, and top-up is refused.
    #[serde(default)]
    pub zibal: Option<ZibalConfig>,
    /// `[zarinpal]`: ZarinPal as the payment gateway instead of Zibal. A site
    /// has ONE payment provider: setting both is a startup error.
    #[serde(default)]
    pub zarinpal: Option<ZarinpalConfig>,
    /// `[ifthenpay]`: MB WAY and Multibanco (euro). A foreign-lane site only, and it
    /// counts as the site's ONE payment provider. Keys are key-file references.
    #[serde(default)]
    pub ifthenpay: Option<IfthenpayConfig>,
    /// `[stripe]`: Stripe Checkout. A foreign-lane site only, and the site's ONE
    /// payment provider. Keys are key-file references.
    #[serde(default)]
    pub stripe: Option<StripeConfig>,
    /// `[resend]`: e-mail through Resend. A foreign-lane site only. Today its one use is
    /// the owner's setup link (`karb user create-owner --email`).
    #[serde(default)]
    pub resend: Option<ResendConfig>,
    /// `[wallet]`: operator settings for the prepaid wallet (#59).
    #[serde(default)]
    pub wallet: Option<WalletConfig>,
    /// `[operator]`: who runs this site for its owner (box 2, FD-24). The
    /// engine never names an operator itself; dashboard copy reads this.
    #[serde(default)]
    pub operator: OperatorConfig,
    /// `[storage]`: file storage (#90). Absent: files on the local disk.
    #[serde(default)]
    pub storage: crate::storage_config::StorageConfig,
    /// `[end_users]`: SMS-code sign-in for the site's own members (#91).
    /// Absent: the `/u/` pages answer 404.
    #[serde(default)]
    pub end_users: Option<EndUsersConfig>,
    /// `[appointments]`: limits for the public booking flow. Absent: the
    /// defaults.
    #[serde(default)]
    pub appointments: AppointmentsConfig,
    /// `[bot]`: the chat link for an external chat client. Absent: the
    /// defaults (wallet required, prefix from `base_url`).
    #[serde(default)]
    pub bot: BotConfig,
    /// `[control_room]`: this site is the control room and polls the host
    /// agents listed here (#190). Absent on every other site: no poller.
    #[serde(default)]
    pub control_room: Option<ControlRoomConfig>,
    /// `[auth]`: dashboard sign-in limits (#192). Absent: the defaults.
    #[serde(default)]
    pub auth: AuthConfig,
    /// `[apps]`: module id to the directory of its built browser app (ADR
    /// 0027). Absent: nothing is served and nothing new is allowed.
    #[serde(default)]
    pub apps: std::collections::BTreeMap<String, PathBuf>,
}

/// `[auth]`. Sign-in codes go out through the `[[sms]]` providers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthConfig {
    /// Site-wide cap on dashboard sign-in codes sent per day (an SMS costs
    /// money).
    #[serde(default = "default_sign_in_codes_per_day")]
    pub sign_in_codes_per_day: u32,
}

fn default_sign_in_codes_per_day() -> u32 {
    100
}

impl Default for AuthConfig {
    fn default() -> Self {
        AuthConfig {
            sign_in_codes_per_day: default_sign_in_codes_per_day(),
        }
    }
}

/// `[control_room]`: the host agents this site polls over a private tunnel
/// with Ed25519-signed requests. No secret lives here: the private key is in
/// `signing_key_file`, read once at startup.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlRoomConfig {
    /// PKCS#8 DER Ed25519 private key. A bare file name resolves like
    /// `[[sms]] key_file` (see [`resolve_key_file`]).
    pub signing_key_file: PathBuf,
    /// Seconds between polls; at least [`ControlRoomConfig::MIN_POLL_SECS`].
    #[serde(default = "default_poll_secs")]
    pub poll_secs: u64,
    /// A host whose last good report is older than this is stale; at least
    /// `poll_secs`.
    #[serde(default = "default_stale_after_secs")]
    pub stale_after_secs: u64,
    /// `[[control_room.hosts]]`.
    #[serde(default)]
    pub hosts: Vec<FleetHost>,
}

/// One `[[control_room.hosts]]` entry.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetHost {
    /// The agent's `host_id`.
    pub id: String,
    /// The agent's tunnel address, e.g. `http://10.77.0.2:7700/`: path `/`
    /// only, no user or password.
    pub base_url: url::Url,
    /// Only `"http"` in v1 (the default).
    #[serde(default = "default_transport")]
    pub transport: String,
}

fn default_poll_secs() -> u64 {
    300
}

fn default_stale_after_secs() -> u64 {
    900
}

fn default_transport() -> String {
    "http".to_owned()
}

impl ControlRoomConfig {
    pub const MIN_POLL_SECS: u64 = 30;

    /// `stale_after_secs` when the section leaves it out.
    pub fn default_stale_after_secs() -> u64 {
        default_stale_after_secs()
    }

    /// Checks limits and transports. Errors name the setting or the host id,
    /// never a value written for it.
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.poll_secs < Self::MIN_POLL_SECS {
            anyhow::bail!(
                "[control_room] poll_secs must be at least {}",
                Self::MIN_POLL_SECS
            );
        }
        if self.stale_after_secs == 0 {
            anyhow::bail!("[control_room] stale_after_secs must be positive");
        }
        if self.stale_after_secs < self.poll_secs {
            anyhow::bail!(
                "[control_room] stale_after_secs must be at least poll_secs (a host would go stale between polls)"
            );
        }
        let mut seen = std::collections::HashSet::new();
        for h in &self.hosts {
            let spaced = |c: char| c.is_whitespace() || c.is_control();
            if h.id.is_empty() || h.id.len() > 100 || h.id.contains(spaced) {
                anyhow::bail!("[[control_room.hosts]] id must be 1 to 100 characters, no spaces");
            }
            if !seen.insert(h.id.as_str()) {
                anyhow::bail!("[[control_room.hosts]] host `{}` is listed twice", h.id);
            }
            if h.base_url.scheme() != "http" {
                anyhow::bail!(
                    "[[control_room.hosts]] host `{}`: base_url must be an http:// url",
                    h.id
                );
            }
            if !h.base_url.username().is_empty() || h.base_url.password().is_some() {
                anyhow::bail!(
                    "[[control_room.hosts]] host `{}`: base_url must not carry a user or password",
                    h.id
                );
            }
            // The transport signs the agent's own route path (`/v1/status`),
            // so a path prefix in base_url would break every signature.
            if h.base_url.path() != "/"
                || h.base_url.query().is_some()
                || h.base_url.fragment().is_some()
            {
                anyhow::bail!(
                    "[[control_room.hosts]] host `{}`: base_url must have the path \"/\" only (http://<tunnel ip>:<port>/)",
                    h.id
                );
            }
            if h.transport != "http" {
                anyhow::bail!(
                    "[[control_room.hosts]] host `{}`: unsupported transport (v1 supports only \"http\")",
                    h.id
                );
            }
        }
        Ok(())
    }
}

/// `[bot]`. Hand-deserialized like `[zibal]`: no error quotes a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotConfig {
    /// Chat turns need a wallet row, so the spending cap cannot be silently
    /// absent. Default true.
    pub require_wallet: bool,
    /// The `<prefix>-<digits>` link code prefix: ASCII letters and digits.
    /// Absent: derived from `base_url` (see [`Config::bot_site_prefix`]).
    pub site_prefix: Option<String>,
}

impl Default for BotConfig {
    fn default() -> Self {
        BotConfig {
            require_wallet: true,
            site_prefix: None,
        }
    }
}

impl<'de> Deserialize<'de> for BotConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<BotConfig, D::Error> {
        use serde::de::Error;
        let toml::Value::Table(t) = toml::Value::deserialize(d)? else {
            return Err(D::Error::custom("[bot] must be a table"));
        };
        if let Some(k) = t
            .keys()
            .find(|k| !matches!(k.as_str(), "require_wallet" | "site_prefix"))
        {
            let k: String = k.chars().take(32).collect();
            return Err(D::Error::custom(format!(
                "unknown key `{k}` in [bot]; expected `require_wallet` or `site_prefix`"
            )));
        }
        let require_wallet = match t.get("require_wallet") {
            None => true,
            Some(toml::Value::Boolean(b)) => *b,
            Some(_) => {
                return Err(D::Error::custom(
                    "[bot] require_wallet must be true or false",
                ));
            }
        };
        let site_prefix = match t.get("site_prefix") {
            None => None,
            Some(toml::Value::String(s))
                if !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric()) =>
            {
                Some(s.clone())
            }
            Some(_) => {
                return Err(D::Error::custom(
                    "[bot] site_prefix must be a non-empty string of ASCII letters and digits",
                ));
            }
        };
        Ok(BotConfig {
            require_wallet,
            site_prefix,
        })
    }
}

/// `[end_users]`. Sign-in also needs an `[[sms]]` provider.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndUsersConfig {
    /// Site-wide cap on sign-in codes sent per hour (an SMS costs money).
    #[serde(default = "default_codes_per_hour")]
    pub codes_per_hour: u32,
}

fn default_codes_per_hour() -> u32 {
    100
}

impl Default for EndUsersConfig {
    fn default() -> Self {
        EndUsersConfig {
            codes_per_hour: default_codes_per_hour(),
        }
    }
}

/// `[appointments]`. Booking codes also need an `[[sms]]` provider.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppointmentsConfig {
    /// Site-wide cap on booking codes sent by SMS per hour (an SMS costs
    /// money); separate from `[end_users] codes_per_hour`.
    #[serde(default = "default_booking_codes_per_hour")]
    pub codes_per_hour: u32,
}

fn default_booking_codes_per_hour() -> u32 {
    30
}

impl Default for AppointmentsConfig {
    fn default() -> Self {
        AppointmentsConfig {
            codes_per_hour: default_booking_codes_per_hour(),
        }
    }
}

/// `[operator]`: the company that hosts and bills this site. Absent: a
/// neutral name, so the engine itself never names one (FD-24, S2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperatorConfig {
    /// Shown to the site owner, e.g. in "prices are set by <name>".
    #[serde(default = "default_operator_name")]
    pub name: String,
}

/// The neutral default: "the service provider".
pub const DEFAULT_OPERATOR_NAME: &str = "ارائه‌دهندهٔ سرویس";

fn default_operator_name() -> String {
    DEFAULT_OPERATOR_NAME.to_owned()
}

impl Default for OperatorConfig {
    fn default() -> Self {
        OperatorConfig {
            name: default_operator_name(),
        }
    }
}

/// `[zibal]`. Hand-deserialized like `BaleConfig`: no error quotes a value,
/// so the merchant id cannot leak through a config error.
#[derive(Clone)]
pub struct ZibalConfig {
    /// Secret: never logged or shown. `zibal` is the shared sandbox.
    pub merchant: String,
    /// Default `https://gateway.zibal.ir/`.
    pub api_base: Option<url::Url>,
    pub timeout_secs: u64,
}

impl<'de> Deserialize<'de> for ZibalConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<ZibalConfig, D::Error> {
        use serde::de::Error;
        let toml::Value::Table(t) = toml::Value::deserialize(d)? else {
            return Err(D::Error::custom("[zibal] must be a table"));
        };
        if let Some(k) = t
            .keys()
            .find(|k| !matches!(k.as_str(), "merchant" | "api_base" | "timeout_secs"))
        {
            let k: String = k.chars().take(32).collect();
            return Err(D::Error::custom(format!(
                "unknown key `{k}` in [zibal]; expected `merchant`, `api_base` or `timeout_secs`"
            )));
        }
        let merchant = match t.get("merchant") {
            Some(toml::Value::String(s)) if !s.trim().is_empty() => s.clone(),
            Some(toml::Value::String(_)) => {
                return Err(D::Error::custom("[zibal] merchant is empty"));
            }
            Some(_) => return Err(D::Error::custom("[zibal] merchant must be a string")),
            None => return Err(D::Error::custom("[zibal] merchant is missing")),
        };
        let api_base = match t.get("api_base") {
            None => None,
            Some(toml::Value::String(s)) => Some(url::Url::parse(s).map_err(|e| {
                D::Error::custom(format!("[zibal] api_base is not a valid url: {e}"))
            })?),
            Some(_) => return Err(D::Error::custom("[zibal] api_base must be a string")),
        };
        let timeout_secs = match t.get("timeout_secs") {
            None => 20,
            Some(toml::Value::Integer(n)) if *n > 0 => *n as u64,
            Some(_) => {
                return Err(D::Error::custom(
                    "[zibal] timeout_secs must be a positive integer",
                ));
            }
        };
        Ok(ZibalConfig {
            merchant,
            api_base,
            timeout_secs,
        })
    }
}

impl std::fmt::Debug for ZibalConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZibalConfig")
            .field("merchant", &"[redacted]")
            .field("api_base", &self.api_base.as_ref().map(|u| u.as_str()))
            .field("timeout_secs", &self.timeout_secs)
            .finish()
    }
}

/// `[zarinpal]`. Hand-deserialized like `BaleConfig`: no error quotes a value,
/// so the merchant id cannot leak through a config error.
#[derive(Clone)]
pub struct ZarinpalConfig {
    /// Secret: never logged or shown. Fake ids work on the sandbox api_base.
    pub merchant: String,
    /// Default `https://payment.zarinpal.com/ (sandbox: https://sandbox.zarinpal.com/)`.
    pub api_base: Option<url::Url>,
    pub timeout_secs: u64,
}

impl<'de> Deserialize<'de> for ZarinpalConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<ZarinpalConfig, D::Error> {
        use serde::de::Error;
        let toml::Value::Table(t) = toml::Value::deserialize(d)? else {
            return Err(D::Error::custom("[zarinpal] must be a table"));
        };
        if let Some(k) = t
            .keys()
            .find(|k| !matches!(k.as_str(), "merchant" | "api_base" | "timeout_secs"))
        {
            let k: String = k.chars().take(32).collect();
            return Err(D::Error::custom(format!(
                "unknown key `{k}` in [zarinpal]; expected `merchant`, `api_base` or `timeout_secs`"
            )));
        }
        let merchant = match t.get("merchant") {
            Some(toml::Value::String(s)) if !s.trim().is_empty() => s.clone(),
            Some(toml::Value::String(_)) => {
                return Err(D::Error::custom("[zarinpal] merchant is empty"));
            }
            Some(_) => return Err(D::Error::custom("[zarinpal] merchant must be a string")),
            None => return Err(D::Error::custom("[zarinpal] merchant is missing")),
        };
        let api_base = match t.get("api_base") {
            None => None,
            Some(toml::Value::String(s)) => Some(url::Url::parse(s).map_err(|e| {
                D::Error::custom(format!("[zarinpal] api_base is not a valid url: {e}"))
            })?),
            Some(_) => return Err(D::Error::custom("[zarinpal] api_base must be a string")),
        };
        let timeout_secs = match t.get("timeout_secs") {
            None => 20,
            Some(toml::Value::Integer(n)) if *n > 0 => *n as u64,
            Some(_) => {
                return Err(D::Error::custom(
                    "[zarinpal] timeout_secs must be a positive integer",
                ));
            }
        };
        Ok(ZarinpalConfig {
            merchant,
            api_base,
            timeout_secs,
        })
    }
}

impl std::fmt::Debug for ZarinpalConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZarinpalConfig")
            .field("merchant", &"[redacted]")
            .field("api_base", &self.api_base.as_ref().map(|u| u.as_str()))
            .field("timeout_secs", &self.timeout_secs)
            .finish()
    }
}

/// What the foreign payment blocks share: a table, only the keys it knows, and no error
/// that quotes a value (a key name or a number is fine, a file name or a key is not).
struct Block<'a> {
    name: &'static str,
    table: &'a toml::Table,
}

impl<'a> Block<'a> {
    fn open<E: serde::de::Error>(
        name: &'static str,
        v: toml::Value,
        known: &[&str],
    ) -> Result<toml::Table, E> {
        let toml::Value::Table(t) = v else {
            return Err(E::custom(format!("[{name}] must be a table")));
        };
        if let Some(k) = t.keys().find(|k| !known.contains(&k.as_str())) {
            let k: String = k.chars().take(32).collect();
            return Err(E::custom(format!(
                "unknown key `{k}` in [{name}]; expected {}",
                known
                    .iter()
                    .map(|k| format!("`{k}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        Ok(t)
    }

    fn string<E: serde::de::Error>(&self, key: &str, required: bool) -> Result<Option<String>, E> {
        match self.table.get(key) {
            Some(toml::Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.clone())),
            Some(toml::Value::String(_)) => {
                Err(E::custom(format!("[{}] {key} is empty", self.name)))
            }
            Some(_) => Err(E::custom(format!("[{}] {key} must be a string", self.name))),
            None if required => Err(E::custom(format!("[{}] {key} is missing", self.name))),
            None => Ok(None),
        }
    }

    fn path<E: serde::de::Error>(&self, key: &str, required: bool) -> Result<Option<PathBuf>, E> {
        Ok(self.string(key, required)?.map(PathBuf::from))
    }

    fn url<E: serde::de::Error>(&self, key: &str) -> Result<Option<url::Url>, E> {
        self.string::<E>(key, false)?
            .map(|s| {
                url::Url::parse(&s)
                    .map_err(|_| E::custom(format!("[{}] {key} is not a valid url", self.name)))
            })
            .transpose()
    }

    fn timeout<E: serde::de::Error>(&self) -> Result<u64, E> {
        match self.table.get("timeout_secs") {
            None => Ok(20),
            Some(toml::Value::Integer(n)) if *n > 0 => Ok(*n as u64),
            Some(_) => Err(E::custom(format!(
                "[{}] timeout_secs must be a positive integer",
                self.name
            ))),
        }
    }
}

/// `[ifthenpay]` (MB WAY, Multibanco). Every key is a key-file reference, resolved like
/// `[[sms]] key_file`; at least one of `mbway_key_file` and `multibanco_key_file` is needed.
#[derive(Clone, Debug)]
pub struct IfthenpayConfig {
    pub mbway_key_file: Option<PathBuf>,
    pub multibanco_key_file: Option<PathBuf>,
    pub backoffice_key_file: Option<PathBuf>,
    pub callback_key_file: Option<PathBuf>,
    pub api_base: Option<url::Url>,
    pub refund_base: Option<url::Url>,
    pub timeout_secs: u64,
}

impl<'de> Deserialize<'de> for IfthenpayConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<IfthenpayConfig, D::Error> {
        use serde::de::Error;
        const KEYS: [&str; 7] = [
            "mbway_key_file",
            "multibanco_key_file",
            "backoffice_key_file",
            "callback_key_file",
            "api_base",
            "refund_base",
            "timeout_secs",
        ];
        let table = Block::open("ifthenpay", toml::Value::deserialize(d)?, &KEYS)?;
        let b = Block {
            name: "ifthenpay",
            table: &table,
        };
        let c = IfthenpayConfig {
            mbway_key_file: b.path("mbway_key_file", false)?,
            multibanco_key_file: b.path("multibanco_key_file", false)?,
            backoffice_key_file: b.path("backoffice_key_file", false)?,
            callback_key_file: b.path("callback_key_file", false)?,
            api_base: b.url("api_base")?,
            refund_base: b.url("refund_base")?,
            timeout_secs: b.timeout()?,
        };
        if c.mbway_key_file.is_none() && c.multibanco_key_file.is_none() {
            return Err(D::Error::custom(
                "[ifthenpay] needs `mbway_key_file` or `multibanco_key_file`",
            ));
        }
        Ok(c)
    }
}

/// `[stripe]` (Stripe Checkout). The keys are key-file references. `api_version` has no
/// default: it must match the version the webhook endpoint was made with. A live key is
/// refused unless `allow_live` is true.
#[derive(Clone, Debug)]
pub struct StripeConfig {
    pub secret_key_file: PathBuf,
    pub webhook_secret_file: Option<PathBuf>,
    pub api_version: String,
    pub allow_live: bool,
    pub api_base: Option<url::Url>,
    pub timeout_secs: u64,
}

impl<'de> Deserialize<'de> for StripeConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<StripeConfig, D::Error> {
        use serde::de::Error;
        const KEYS: [&str; 6] = [
            "secret_key_file",
            "webhook_secret_file",
            "api_version",
            "allow_live",
            "api_base",
            "timeout_secs",
        ];
        let table = Block::open("stripe", toml::Value::deserialize(d)?, &KEYS)?;
        let b = Block {
            name: "stripe",
            table: &table,
        };
        let allow_live = match table.get("allow_live") {
            None => false,
            Some(toml::Value::Boolean(v)) => *v,
            Some(_) => {
                return Err(D::Error::custom(
                    "[stripe] allow_live must be true or false",
                ));
            }
        };
        Ok(StripeConfig {
            secret_key_file: b.path("secret_key_file", true)?.expect("required"),
            webhook_secret_file: b.path("webhook_secret_file", false)?,
            api_version: b.string("api_version", true)?.expect("required"),
            allow_live,
            api_base: b.url("api_base")?,
            timeout_secs: b.timeout()?,
        })
    }
}

/// `[resend]`. The key is a key-file reference. `from` is `a@b.pt` or `Name <a@b.pt>` on a
/// domain verified at Resend.
#[derive(Clone, Debug)]
pub struct ResendConfig {
    pub key_file: PathBuf,
    pub from: String,
    pub api_base: Option<url::Url>,
    pub timeout_secs: u64,
}

impl<'de> Deserialize<'de> for ResendConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<ResendConfig, D::Error> {
        const KEYS: [&str; 4] = ["key_file", "from", "api_base", "timeout_secs"];
        let table = Block::open("resend", toml::Value::deserialize(d)?, &KEYS)?;
        let b = Block {
            name: "resend",
            table: &table,
        };
        Ok(ResendConfig {
            key_file: b.path("key_file", true)?.expect("required"),
            from: b.string("from", true)?.expect("required"),
            api_base: b.url("api_base")?,
            timeout_secs: b.timeout()?,
        })
    }
}

/// `[wallet]` in the site config file. Owned by the operator (`[operator]`),
/// never editable from the dashboard.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WalletConfig {
    /// `[wallet.prices]`: overrides any list stored with
    /// `karb wallet prices set`.
    #[serde(default)]
    pub prices: Option<crate::wallet::PriceList>,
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

/// One `[[ai]]` entry. Hand-deserialized like `BaleConfig`: no error quotes a
/// value, so the token cannot leak through a config error.
#[derive(Clone)]
pub struct AiConfig {
    pub id: String,
    pub api_base: url::Url,
    pub model: String,
    /// Secret: absent for a local model. Never logged or shown.
    pub token: Option<String>,
    pub timeout_secs: u64,
    /// The model runs on the site's own machines, so a site set to
    /// `local_only` may reach it. The operator vouches for it; default false.
    pub local: bool,
}

impl<'de> Deserialize<'de> for AiConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<AiConfig, D::Error> {
        use serde::de::Error;
        let toml::Value::Table(t) = toml::Value::deserialize(d)? else {
            return Err(D::Error::custom("[[ai]] entry must be a table"));
        };
        if let Some(k) = t.keys().find(|k| {
            !matches!(
                k.as_str(),
                "id" | "api_base" | "model" | "token" | "timeout_secs" | "local"
            )
        }) {
            let k: String = k.chars().take(32).collect();
            return Err(D::Error::custom(format!(
                "unknown key `{k}` in [[ai]]; expected `id`, `api_base`, `model`, `token`, `timeout_secs` or `local`"
            )));
        }
        let string = |key: &str| -> Result<Option<String>, D::Error> {
            match t.get(key) {
                None => Ok(None),
                Some(toml::Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.clone())),
                Some(toml::Value::String(_)) => {
                    Err(D::Error::custom(format!("[[ai]] {key} is empty")))
                }
                Some(_) => Err(D::Error::custom(format!("[[ai]] {key} must be a string"))),
            }
        };
        let id = string("id")?.ok_or_else(|| D::Error::custom("[[ai]] id is missing"))?;
        let model = string("model")?.ok_or_else(|| D::Error::custom("[[ai]] model is missing"))?;
        let token = string("token")?;
        let api_base =
            string("api_base")?.ok_or_else(|| D::Error::custom("[[ai]] api_base is missing"))?;
        let api_base = url::Url::parse(&api_base)
            .map_err(|e| D::Error::custom(format!("[[ai]] api_base is not a valid url: {e}")))?;
        let timeout_secs = match t.get("timeout_secs") {
            None => 60,
            Some(toml::Value::Integer(n)) if *n > 0 => *n as u64,
            Some(_) => {
                return Err(D::Error::custom(
                    "[[ai]] timeout_secs must be a positive integer",
                ));
            }
        };
        let local = match t.get("local") {
            None => false,
            Some(toml::Value::Boolean(b)) => *b,
            Some(_) => return Err(D::Error::custom("[[ai]] local must be true or false")),
        };
        Ok(AiConfig {
            id,
            api_base,
            model,
            token,
            timeout_secs,
            local,
        })
    }
}

impl std::fmt::Debug for AiConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiConfig")
            .field("id", &self.id)
            .field("api_base", &self.api_base.as_str())
            .field("model", &self.model)
            .field("token", &self.token.as_ref().map(|_| "[redacted]"))
            .field("timeout_secs", &self.timeout_secs)
            .field("local", &self.local)
            .finish()
    }
}

/// One `[[sms]]` entry. The secret (Kavenegar's API key, SMSGate's
/// password) is never in the config: `key_file` names a file holding it.
/// Hand-deserialized so no error quotes a value.
#[derive(Clone)]
pub struct SmsConfig {
    /// `"kavenegar"`, `"mellipayamak"` or `"smsgate"` (a phone running
    /// SMSGate's local server).
    pub provider: String,
    /// File holding the provider secret. A bare file name is a per-site
    /// key file (see [`resolve_key_file`]); `Config::load` stores the
    /// resolved path here.
    pub key_file: PathBuf,
    /// Required for smsgate (the phone's address, e.g. `http://<ip>:8080`).
    pub api_base: Option<url::Url>,
    /// Sender line number. Kavenegar: absent means the account default;
    /// mellipayamak: the private line, required.
    pub sender: Option<String>,
    /// Required for smsgate (the Basic-auth user) and mellipayamak (the panel login).
    pub user: Option<String>,
    /// smsgate only: messages per day (provider default 20).
    pub daily_cap: Option<u32>,
    /// smsgate only: seconds the phone is skipped after a failure (default 600).
    pub cooldown_secs: Option<u64>,
    /// The provider's approved OTP template, for one-time codes: a name for
    /// kavenegar (`verify/lookup`; needs no sender line); reserved for
    /// mellipayamak's pattern id later. Refused for providers without a
    /// template route today (smsgate, mellipayamak).
    pub template: Option<String>,
    /// Default 10 for kavenegar, 15 for smsgate (a sleeping phone needs a
    /// few seconds to wake, #355).
    pub timeout_secs: u64,
}

impl<'de> Deserialize<'de> for SmsConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<SmsConfig, D::Error> {
        use serde::de::Error;
        const KEYS: &str = "`provider`, `key_file`, `api_base`, `sender`, `user`, \
                            `daily_cap`, `cooldown_secs`, `template` or `timeout_secs`";
        let toml::Value::Table(t) = toml::Value::deserialize(d)? else {
            return Err(D::Error::custom("[[sms]] entry must be a table"));
        };
        if let Some(k) = t.keys().find(|k| {
            !matches!(
                k.as_str(),
                "provider"
                    | "key_file"
                    | "api_base"
                    | "sender"
                    | "user"
                    | "daily_cap"
                    | "cooldown_secs"
                    | "template"
                    | "timeout_secs"
            )
        }) {
            let k: String = k.chars().take(32).collect();
            return Err(D::Error::custom(format!(
                "unknown key `{k}` in [[sms]]; expected {KEYS}"
            )));
        }
        let string = |key: &str| -> Result<Option<String>, D::Error> {
            match t.get(key) {
                None => Ok(None),
                Some(toml::Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.clone())),
                Some(toml::Value::String(_)) => {
                    Err(D::Error::custom(format!("[[sms]] {key} is empty")))
                }
                Some(_) => Err(D::Error::custom(format!("[[sms]] {key} must be a string"))),
            }
        };
        // `min` is 0 or 1; never quotes the value.
        let int = |key: &str, min: i64| -> Result<Option<u64>, D::Error> {
            match t.get(key) {
                None => Ok(None),
                Some(toml::Value::Integer(n)) if *n >= min => Ok(Some(*n as u64)),
                Some(_) => Err(D::Error::custom(format!(
                    "[[sms]] {key} must be an integer of at least {min}"
                ))),
            }
        };
        let provider =
            string("provider")?.ok_or_else(|| D::Error::custom("[[sms]] provider is missing"))?;
        let (gate, melli) = match provider.as_str() {
            "kavenegar" => (false, false),
            "smsgate" => (true, false),
            "mellipayamak" => (false, true),
            _ => {
                return Err(D::Error::custom(
                    "[[sms]] provider is not supported; expected `kavenegar`, `smsgate` or \
                     `mellipayamak`",
                ));
            }
        };
        let only = |key: &str, ok: bool, names: &str| -> Result<(), D::Error> {
            if t.contains_key(key) && !ok {
                return Err(D::Error::custom(format!(
                    "[[sms]] {key} applies only to provider {names}"
                )));
            }
            Ok(())
        };
        only("user", gate || melli, "`smsgate` or `mellipayamak`")?;
        for k in ["daily_cap", "cooldown_secs"] {
            only(k, gate, "`smsgate`")?;
        }
        only("sender", !gate, "`kavenegar` or `mellipayamak`")?;
        only("template", provider == "kavenegar", "`kavenegar`")?;
        let template = string("template")?;
        if template.as_deref().is_some_and(|s| {
            s.len() > 64 || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }) {
            return Err(D::Error::custom(
                "[[sms]] template must be 1 to 64 letters, digits or `-`",
            ));
        }
        let key_file =
            string("key_file")?.ok_or_else(|| D::Error::custom("[[sms]] key_file is missing"))?;
        let api_base = string("api_base")?
            .map(|s| url::Url::parse(&s))
            .transpose()
            .map_err(|e| D::Error::custom(format!("[[sms]] api_base is not a valid url: {e}")))?;
        let user = string("user")?;
        if gate && (api_base.is_none() || user.is_none()) {
            return Err(D::Error::custom(
                "[[sms]] provider `smsgate` needs `api_base` and `user`",
            ));
        }
        if melli && user.is_none() {
            return Err(D::Error::custom(
                "[[sms]] provider `mellipayamak` needs `user`",
            ));
        }
        let daily_cap = int("daily_cap", 1)?
            .map(|n| {
                u32::try_from(n).map_err(|_| D::Error::custom("[[sms]] daily_cap is too large"))
            })
            .transpose()?;
        Ok(SmsConfig {
            provider,
            key_file: PathBuf::from(key_file),
            api_base,
            sender: string("sender")?,
            user,
            daily_cap,
            cooldown_secs: int("cooldown_secs", 0)?,
            template,
            timeout_secs: int("timeout_secs", 1)?.unwrap_or(if gate { 15 } else { 10 }),
        })
    }
}

impl std::fmt::Debug for SmsConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SmsConfig")
            .field("provider", &self.provider)
            .field("key_file", &self.key_file)
            .field("api_base", &self.api_base.as_ref().map(|u| u.as_str()))
            .field("sender", &self.sender)
            .field("user", &self.user)
            .field("daily_cap", &self.daily_cap)
            .field("cooldown_secs", &self.cooldown_secs)
            .field("template", &self.template)
            .field("timeout_secs", &self.timeout_secs)
            .finish()
    }
}

/// The systemd credential ID under which the site's key directory
/// (`/etc/karb/<site>.d`) is loaded: `LoadCredential=keys:/etc/karb/%i.d`.
/// systemd names each file in it `keys_<file name>`.
pub const KEY_CREDENTIAL: &str = "keys";

/// Where a provider key file (`[[sms]] key_file`, `[storage.s3]
/// secret_key_file`) lives (#128).
///
/// - An absolute path is used as is (containers, development).
/// - A bare file name, e.g. `kavenegar.key`, is a per-site key kept
///   root-only in `<config dir>/<config stem>.d/` on the host. Under systemd
///   (`credentials_dir` set) that directory arrives as credentials, so the
///   file is `$CREDENTIALS_DIRECTORY/keys_<name>`; without it the host path
///   is read directly.
///
/// Anything else (`a/b`, `..`) is refused: a key name never leaves its
/// directory. The error names the setting, never a file's content.
pub fn resolve_key_file(
    raw: &Path,
    config_path: &Path,
    credentials_dir: Option<&Path>,
) -> anyhow::Result<PathBuf> {
    if raw.is_absolute() {
        return Ok(raw.to_path_buf());
    }
    let name = match raw.to_str() {
        Some(n)
            if !n.is_empty()
                && n != "."
                && n != ".."
                && !n.contains(['/', '\\'])
                && n.len() <= 200 =>
        {
            n
        }
        _ => anyhow::bail!(
            "must be an absolute path or a bare file name in the site's key directory, not {}",
            raw.display()
        ),
    };
    if let Some(dir) = credentials_dir {
        return Ok(dir.join(format!("{KEY_CREDENTIAL}_{name}")));
    }
    let stem = config_path
        .file_stem()
        .ok_or_else(|| anyhow::anyhow!("config path {} has no file name", config_path.display()))?;
    let mut d = stem.to_os_string();
    d.push(".d");
    Ok(config_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(d)
        .join(name))
}

fn default_bale_api_base() -> url::Url {
    url::Url::parse("https://tapi.bale.ai/").expect("static url")
}

/// The `currency` key: only `"IRR"` is open for now, and the message names the
/// key and says so (the last money step opens the rest).
fn open_currency<'de, D>(d: D) -> Result<Option<crate::money::Currency>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let Some(code) = Option::<String>::deserialize(d)? else {
        return Ok(None);
    };
    match code.parse::<crate::money::Currency>() {
        Ok(c) if c == crate::money::Currency::IRR => Ok(Some(c)),
        _ => Err(serde::de::Error::custom(format!(
            "the currency key takes \"IRR\" only for now: {code:?} is not open yet"
        ))),
    }
}

fn default_tz() -> String {
    "Asia/Tehran".to_owned()
}

impl Config {
    /// Every optional section empty: no providers, no proxy, Tehran time,
    /// bound to a free loopback port. For tests and tools, which set only
    /// what they need: `Config { trust_proxy: true, ..Config::minimal(dir) }`.
    ///
    /// Built by deserializing the three required keys, so every optional
    /// field takes its `#[serde(default)]`: a new optional section needs no
    /// edit here (the seam that keeps parallel lanes off this function).
    pub fn minimal(data_dir: impl Into<PathBuf>) -> Config {
        let data_dir: PathBuf = data_dir.into();
        let mut table = toml::Table::new();
        table.insert(
            "data_dir".into(),
            toml::Value::String(data_dir.to_string_lossy().into_owned()),
        );
        table.insert("bind".into(), toml::Value::String("127.0.0.1:0".into()));
        table.insert(
            "base_url".into(),
            toml::Value::String("http://127.0.0.1/".into()),
        );
        let mut config: Config = toml::Value::Table(table)
            .try_into()
            .expect("the minimal config deserializes");
        // A non-UTF-8 path survives the round trip unchanged.
        config.data_dir = data_dir;
        config
    }

    /// Loads the site config. A bare `key_file` name is resolved against
    /// `$CREDENTIALS_DIRECTORY` when systemd set it (see [`resolve_key_file`]).
    pub fn load(path: &Path) -> anyhow::Result<Config> {
        let creds = std::env::var_os("CREDENTIALS_DIRECTORY")
            .filter(|d| !d.is_empty())
            .map(PathBuf::from);
        Config::load_with_credentials(path, creds.as_deref())
    }

    /// [`Config::load`] with the credentials directory given explicitly.
    pub fn load_with_credentials(
        path: &Path,
        credentials_dir: Option<&Path>,
    ) -> anyhow::Result<Config> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading config {}", path.display()))?;
        // FD-15: the top-level `key_file` was parsed but never used. Say so
        // plainly instead of the generic "unknown field".
        if let Ok(t) = text.parse::<toml::Table>()
            && t.contains_key("key_file")
        {
            anyhow::bail!(
                "config {}: `key_file` was removed (FD-15): secrets are stored as plaintext in this \
                 file, which must be mode 0600 and is handed to the service as a systemd \
                 credential (see deploy/README.md); delete the `key_file` line",
                path.display()
            );
        }
        // toml's `Display` quotes the offending source lines, which may hold
        // the Bale token: report the message and the line number only.
        let mut config: Config = toml::from_str(&text).map_err(|e| {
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
        if let Some(p) = config.wallet.as_ref().and_then(|w| w.prices.as_ref()) {
            p.validate()
                .with_context(|| format!("[wallet.prices] in config {}", path.display()))?;
        }
        if let Some(list) = &config.dashboard_languages {
            let ok = !list.is_empty()
                && list
                    .iter()
                    .all(|l| matches!(l.as_str(), "fa" | "en" | "pt"))
                && list.iter().enumerate().all(|(i, l)| !list[..i].contains(l));
            anyhow::ensure!(
                ok,
                "dashboard_languages in config {} must list `fa`, `en` or `pt`, each once",
                path.display()
            );
        }
        for s in &mut config.sms {
            s.key_file =
                resolve_key_file(&s.key_file, path, credentials_dir).context("[[sms]] key_file")?;
        }
        // The foreign blocks exist only on a foreign-lane site (ADR 0029).
        for (block, set) in [
            ("ifthenpay", config.ifthenpay.is_some()),
            ("stripe", config.stripe.is_some()),
            ("resend", config.resend.is_some()),
        ] {
            if set && config.lane != Lane::Foreign {
                anyhow::bail!(
                    "[{block}] in config {} is for a foreign-lane site, and this site's lane is not foreign",
                    path.display()
                );
            }
        }
        if let Some(i) = config.ifthenpay.as_mut() {
            for (k, f) in [
                ("mbway_key_file", &mut i.mbway_key_file),
                ("multibanco_key_file", &mut i.multibanco_key_file),
                ("backoffice_key_file", &mut i.backoffice_key_file),
                ("callback_key_file", &mut i.callback_key_file),
            ] {
                if let Some(p) = f {
                    *p = resolve_key_file(p, path, credentials_dir)
                        .with_context(|| format!("[ifthenpay] {k}"))?;
                }
            }
        }
        if let Some(st) = config.stripe.as_mut() {
            st.secret_key_file = resolve_key_file(&st.secret_key_file, path, credentials_dir)
                .context("[stripe] secret_key_file")?;
            if let Some(w) = st.webhook_secret_file.as_mut() {
                *w = resolve_key_file(w, path, credentials_dir)
                    .context("[stripe] webhook_secret_file")?;
            }
        }
        if let Some(r) = config.resend.as_mut() {
            r.key_file = resolve_key_file(&r.key_file, path, credentials_dir)
                .context("[resend] key_file")?;
        }
        if let Some(s3) = config.storage.s3.as_mut() {
            s3.secret_key_file = resolve_key_file(&s3.secret_key_file, path, credentials_dir)
                .context("[storage.s3] secret_key_file")?;
        }
        if let Some(cr) = config.control_room.as_mut() {
            cr.validate()
                .with_context(|| format!("config {}", path.display()))?;
            cr.signing_key_file = resolve_key_file(&cr.signing_key_file, path, credentials_dir)
                .context("[control_room] signing_key_file")?;
        }
        Ok(config)
    }

    /// The link code prefix: `[bot] site_prefix`, else the first DNS label
    /// of `base_url`'s host reduced to lowercase ASCII letters and digits,
    /// else `site`.
    pub fn bot_site_prefix(&self) -> String {
        if let Some(p) = &self.bot.site_prefix {
            return p.clone();
        }
        let label: String = self
            .base_url
            .host_str()
            .and_then(|h| h.split('.').next())
            .unwrap_or_default()
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if label.is_empty() {
            "site".to_owned()
        } else {
            label
        }
    }

    /// The site's time zone; validated by `load`.
    pub fn tz(&self) -> chrono_tz::Tz {
        self.timezone.parse().unwrap_or(chrono_tz::Asia::Tehran)
    }
}

#[cfg(test)]
mod ai_tests {
    use super::*;

    const HEAD: &str = "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\n";

    fn load(extra: &str) -> anyhow::Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("site.toml");
        std::fs::write(&p, format!("{HEAD}{extra}")).unwrap();
        Config::load(&p)
    }

    #[test]
    fn dashboard_languages_are_a_short_checked_list() {
        assert_eq!(load("").unwrap().dashboard_languages, None);
        assert_eq!(
            load("dashboard_languages = [\"pt\", \"en\"]\n")
                .unwrap()
                .dashboard_languages,
            Some(vec!["pt".to_owned(), "en".to_owned()])
        );
        for bad in ["[]", "[\"de\"]", "[\"pt\", \"pt\"]", "\"pt\""] {
            assert!(
                load(&format!("dashboard_languages = {bad}\n")).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_site_without_a_lane_is_iran_and_an_unknown_lane_is_refused() {
        assert_eq!(load("").unwrap().lane, Lane::Iran);
        assert_eq!(load("lane = \"foreign\"\n").unwrap().lane, Lane::Foreign);
        let error = format!("{:#}", load("lane = \"abroad\"\n").unwrap_err());
        assert!(
            error.ends_with("line 4: lane must be \"iran\" or \"foreign\""),
            "{error}"
        );
    }

    #[test]
    fn ai_config_error_never_echoes_token() {
        let e = load(
            "[[ai]]\nid = \"a\"\napi_base = \"http://h/v1\"\nmodel = \"m\"\ntoken = \"sk-SECRET\"\nbogus = 1\n",
        )
        .unwrap_err();
        let shown = format!("{e} {e:?} {e:#}");
        assert!(!shown.contains("SECRET"), "{shown}");
        assert!(shown.contains("bogus"), "{shown}");
        let e = load("[[ai]]\nid = \"a\"\napi_base = 5\nmodel = \"m\"\ntoken = \"sk-SECRET\"\n")
            .unwrap_err();
        assert!(!format!("{e:#}").contains("SECRET"));
    }

    #[test]
    fn ai_order_preserved() {
        let c = load(
            "[[ai]]\nid = \"avalai\"\napi_base = \"https://api.avalai.ir/v1\"\nmodel = \"m1\"\ntoken = \"t\"\n\
             [[ai]]\nid = \"local\"\napi_base = \"http://127.0.0.1:8080/v1\"\nmodel = \"m2\"\ntimeout_secs = 5\n",
        )
        .unwrap();
        let ids: Vec<_> = c.ai.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["avalai", "local"]);
        assert_eq!(c.ai[0].timeout_secs, 60);
        assert_eq!(c.ai[1].timeout_secs, 5);
        assert!(c.ai[1].token.is_none());
        assert!(!format!("{:?}", c.ai[0]).contains("\"t\""));
    }

    #[test]
    fn an_ai_entry_is_local_only_when_it_says_so() {
        let entry = |extra: &str| {
            load(&format!(
                "[[ai]]\nid = \"local\"\napi_base = \"http://127.0.0.1:8080/v1\"\nmodel = \"m\"\n{extra}"
            ))
        };
        assert!(!entry("").unwrap().ai[0].local);
        assert!(entry("local = true\n").unwrap().ai[0].local);
        assert!(!entry("local = false\n").unwrap().ai[0].local);
        let e = format!("{:#}", entry("local = \"yes\"\n").err().unwrap());
        assert!(e.contains("local must be true or false"), "{e}");
    }

    #[test]
    fn sms_entries_parse_and_reject_bad_input() {
        let c =
            load("[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k/kv\"\nsender = \"1000\"\n")
                .unwrap();
        assert_eq!(c.sms.len(), 1);
        assert_eq!(c.sms[0].timeout_secs, 10);
        assert_eq!(c.sms[0].sender.as_deref(), Some("1000"));
        assert!(load("").unwrap().sms.is_empty());
        let e = load("[[sms]]\nprovider = \"nope\"\nkey_file = \"/k\"\n").unwrap_err();
        assert!(format!("{e:#}").contains("not supported"));
        assert!(load("[[sms]]\nprovider = \"kavenegar\"\n").is_err());
        assert!(load("[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k\"\nbogus = 1\n").is_err());
    }

    #[test]
    fn smsgate_entries_parse_and_reject_bad_input() {
        const GATE: &str = "[[sms]]\nprovider = \"smsgate\"\nkey_file = \"/k/sg\"\n\
                            api_base = \"http://10.0.0.2:8080\"\nuser = \"u\"\n";
        let c = load(&format!(
            "{GATE}[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k/kv\"\n"
        ))
        .unwrap();
        let ids: Vec<_> = c.sms.iter().map(|s| s.provider.as_str()).collect();
        assert_eq!(
            ids,
            ["smsgate", "kavenegar"],
            "file order is failover order"
        );
        let g = &c.sms[0];
        assert_eq!(g.user.as_deref(), Some("u"));
        assert_eq!(
            (g.timeout_secs, g.daily_cap, g.cooldown_secs),
            (15, None, None)
        );
        assert_eq!(c.sms[1].timeout_secs, 10);
        let c = load(&format!(
            "{GATE}daily_cap = 5\ncooldown_secs = 60\ntimeout_secs = 3\n"
        ))
        .unwrap();
        let g = &c.sms[0];
        assert_eq!(
            (g.timeout_secs, g.daily_cap, g.cooldown_secs),
            (3, Some(5), Some(60))
        );
        assert!(load(&format!("{GATE}cooldown_secs = 0\n")).is_ok());
        for bad in [
            "daily_cap = 0\n",
            "daily_cap = \"x-secret\"\n",
            "cooldown_secs = -1\n",
            "sender = \"1000\"\n",
        ] {
            let e = load(&format!("{GATE}{bad}")).unwrap_err();
            assert!(!format!("{e:#}").contains("secret"), "{e:#}");
        }
        // smsgate needs its address and user; kavenegar takes neither user nor cap
        let no_base = "[[sms]]\nprovider = \"smsgate\"\nkey_file = \"/k\"\nuser = \"u\"\n";
        assert!(load(no_base).is_err());
        let no_user =
            "[[sms]]\nprovider = \"smsgate\"\nkey_file = \"/k\"\napi_base = \"http://h\"\n";
        assert!(load(no_user).is_err());
        let kv = "[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k\"\n";
        assert!(load(&format!("{kv}user = \"u\"\n")).is_err());
        assert!(load(&format!("{kv}daily_cap = 3\n")).is_err());
    }

    #[test]
    fn ai_defaults_to_empty() {
        assert!(load("").unwrap().ai.is_empty());
    }
}

#[cfg(test)]
mod zibal_tests {
    use super::*;

    const HEAD: &str = "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\n";

    fn load(extra: &str) -> anyhow::Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("site.toml");
        std::fs::write(&p, format!("{HEAD}{extra}")).unwrap();
        Config::load(&p)
    }

    #[test]
    fn zibal_is_optional_and_parsed() {
        assert!(load("").unwrap().zibal.is_none());
        let c = load("[zibal]\nmerchant = \"m-SECRET\"\n").unwrap();
        let z = c.zibal.unwrap();
        assert_eq!(z.merchant, "m-SECRET");
        assert!(z.api_base.is_none());
        assert_eq!(z.timeout_secs, 20);
        assert!(!format!("{z:?}").contains("SECRET"));
    }

    #[test]
    fn zibal_config_error_never_echoes_merchant() {
        let e = load("[zibal]\nmerchant = \"m-SECRET\"\nbogus = 1\n").unwrap_err();
        let shown = format!("{e} {e:?} {e:#}");
        assert!(!shown.contains("SECRET"), "{shown}");
        assert!(shown.contains("bogus"), "{shown}");
        let e = load("[zibal]\nmerchant = \"m-SECRET\"\napi_base = 5\n").unwrap_err();
        assert!(!format!("{e:#}").contains("SECRET"));
        assert!(load("[zibal]\nmerchant = \" \"\n").is_err());
    }
}

#[cfg(test)]
mod operator_tests {
    use super::*;

    const HEAD: &str = "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\n";

    fn load(extra: &str) -> anyhow::Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("site.toml");
        std::fs::write(&p, format!("{HEAD}{extra}")).unwrap();
        Config::load(&p)
    }

    #[test]
    fn operator_defaults_to_a_neutral_name() {
        assert_eq!(load("").unwrap().operator.name, DEFAULT_OPERATOR_NAME);
        assert_eq!(
            Config::minimal("/tmp/x").operator,
            OperatorConfig::default()
        );
        let c = load("[operator]\nname = \"Example Hosting\"\n").unwrap();
        assert_eq!(c.operator.name, "Example Hosting");
        assert!(load("[operator]\nbogus = 1\n").is_err());
    }

    #[test]
    fn minimal_matches_a_file_with_only_the_required_keys() {
        let m = Config::minimal("/d");
        let f = load("").unwrap();
        assert_eq!(m.data_dir, f.data_dir);
        assert_eq!(m.timezone, f.timezone);
        assert_eq!(m.trust_proxy, f.trust_proxy);
        assert!(m.ai.is_empty() && m.sms.is_empty() && m.bale.is_none());
        assert!(m.zibal.is_none() && m.wallet.is_none());
        assert_eq!(m.bind.port(), 0);
        assert_eq!(m.appointments, f.appointments);
    }

    #[test]
    fn auth_sign_in_codes_per_day_defaults_to_100() {
        assert_eq!(Config::minimal("/d").auth.sign_in_codes_per_day, 100);
        let c = load("[auth]\nsign_in_codes_per_day = 7\n").unwrap();
        assert_eq!(c.auth.sign_in_codes_per_day, 7);
        assert!(load("[auth]\nnope = 1\n").is_err());
    }

    #[test]
    fn appointments_codes_per_hour_defaults_to_30() {
        assert_eq!(Config::minimal("/d").appointments.codes_per_hour, 30);
        assert_eq!(
            load("[appointments]\n")
                .unwrap()
                .appointments
                .codes_per_hour,
            30
        );
        let c = load("[appointments]\ncodes_per_hour = 5\n").unwrap();
        assert_eq!(c.appointments.codes_per_hour, 5);
        assert!(load("[appointments]\nbogus = 1\n").is_err());
    }

    #[test]
    fn the_removed_key_file_option_is_refused_with_guidance() {
        let e = load("key_file = \"/k\"\n").unwrap_err();
        let shown = format!("{e:#}");
        assert!(
            shown.contains("removed") && shown.contains("0600") && shown.contains("credential"),
            "{shown}"
        );
        // The per-provider `[[sms]] key_file` is a different, live option.
        assert!(load("[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k\"\n").is_ok());
    }
}

#[cfg(test)]
mod key_file_tests {
    use super::*;

    const HEAD: &str = "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\n";
    const KEYS: &str = "[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"kavenegar.key\"\n\
         [storage]\nbackend = \"s3\"\n[storage.s3]\nendpoint = \"https://s3.example/\"\n\
         bucket = \"b\"\naccess_key = \"AK\"\nsecret_key_file = \"s3.secret\"\n";

    fn load(extra: &str, creds: Option<&Path>) -> (tempfile::TempDir, anyhow::Result<Config>) {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("shoma.toml");
        std::fs::write(&p, format!("{HEAD}{extra}")).unwrap();
        let c = Config::load_with_credentials(&p, creds);
        (dir, c)
    }

    #[test]
    fn bare_names_resolve_into_the_credentials_directory_under_systemd() {
        let (_d, c) = load(KEYS, Some(Path::new("/run/credentials/karb@shoma.service")));
        let c = c.unwrap();
        assert_eq!(
            c.sms[0].key_file,
            Path::new("/run/credentials/karb@shoma.service/keys_kavenegar.key")
        );
        assert_eq!(
            c.storage.s3.unwrap().secret_key_file,
            Path::new("/run/credentials/karb@shoma.service/keys_s3.secret")
        );
    }

    #[test]
    fn bare_names_resolve_into_the_site_key_directory_without_systemd() {
        let (d, c) = load(KEYS, None);
        let c = c.unwrap();
        assert_eq!(c.sms[0].key_file, d.path().join("shoma.d/kavenegar.key"));
        assert_eq!(
            c.storage.s3.unwrap().secret_key_file,
            d.path().join("shoma.d/s3.secret")
        );
    }

    #[test]
    fn absolute_paths_are_kept_with_or_without_systemd() {
        let abs = "[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k/kv\"\n";
        for creds in [None, Some(Path::new("/run/credentials/x"))] {
            let (_d, c) = load(abs, creds);
            assert_eq!(c.unwrap().sms[0].key_file, Path::new("/k/kv"));
        }
    }

    #[test]
    fn a_key_name_never_leaves_its_directory() {
        for bad in ["../etc/shadow", "a/b", "..", "."] {
            let extra = format!("[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"{bad}\"\n");
            for creds in [None, Some(Path::new("/run/credentials/x"))] {
                let (_d, c) = load(&extra, creds);
                let e = format!("{:#}", c.unwrap_err());
                assert!(
                    e.contains("key_file") && e.contains("bare file name"),
                    "{e}"
                );
            }
        }
    }
}

#[cfg(test)]
mod wallet_tests {
    use super::*;

    const HEAD: &str = "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"http://x/\"\n";

    fn load(extra: &str) -> anyhow::Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("site.toml");
        std::fs::write(&p, format!("{HEAD}{extra}")).unwrap();
        Config::load(&p)
    }

    #[test]
    fn wallet_prices_load_from_the_config_file() {
        let c = load(
            "[wallet.prices]\nai_markup_percent = 20\nmin_charge_rial = 500\n\
             [[wallet.prices.ai_models]]\nmodel = \"*\"\nprompt_per_1k_rial = 100\n\
             completion_per_1k_rial = 400\n",
        )
        .unwrap();
        let p = c.wallet.unwrap().prices.unwrap();
        assert_eq!((p.ai_markup_percent, p.min_charge_rial), (20, 500));
        assert_eq!(p.ai_hold_rial, 50_000);
        assert_eq!(p.ai_models[0].completion_per_1k_rial, 400);
        assert!(load("").unwrap().wallet.is_none());
    }

    #[test]
    fn invalid_wallet_prices_are_refused() {
        assert!(load("[wallet.prices]\nai_markup_percent = 5000\n").is_err());
        assert!(load("[wallet.prices]\nnope = 1\n").is_err());
    }
}

#[cfg(test)]
mod bot_tests {
    use super::*;

    fn load_with(base_url: &str, extra: &str) -> anyhow::Result<Config> {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("site.toml");
        std::fs::write(
            &p,
            format!(
                "data_dir = \"/d\"\nbind = \"127.0.0.1:1\"\nbase_url = \"{base_url}\"\n{extra}"
            ),
        )
        .unwrap();
        Config::load(&p)
    }

    #[test]
    fn bot_defaults_require_a_wallet_and_derive_the_prefix() {
        let c = load_with("https://Shop-One.example.ir/", "").unwrap();
        assert_eq!(c.bot, BotConfig::default());
        assert!(c.bot.require_wallet);
        assert_eq!(c.bot_site_prefix(), "shopone");
        assert_eq!(Config::minimal("/d").bot, BotConfig::default());
        let c = load_with("http://---.example.ir/", "").unwrap();
        assert_eq!(c.bot_site_prefix(), "site");
    }

    #[test]
    fn bot_section_is_parsed_and_validated() {
        let c = load_with(
            "https://a.example.ir/",
            "[bot]\nrequire_wallet = false\nsite_prefix = \"Shop2\"\n",
        )
        .unwrap();
        assert!(!c.bot.require_wallet);
        assert_eq!(c.bot_site_prefix(), "Shop2");
        for bad in [
            "[bot]\nsite_prefix = \"\"\n",
            "[bot]\nsite_prefix = \"a-b\"\n",
            "[bot]\nsite_prefix = \"شاپ\"\n",
            "[bot]\nrequire_wallet = \"yes\"\n",
            "[bot]\nbogus = 1\n",
        ] {
            assert!(load_with("https://a.example.ir/", bad).is_err(), "{bad}");
        }
    }
}
