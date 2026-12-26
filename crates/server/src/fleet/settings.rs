//! `control_room` settings: what the control room needs that is not a
//! secret and may change without a restart. Registered only on a site with
//! `[control_room]` in its config, so no other site shows the group.
//!
//! It lives here, in the server, and not in `[control_room]` of the site
//! config, because that section is a kernel type (`karb_core::config`).

use karb_core::command::FieldErrors;
use karb_core::settings::SettingsGroup;
use karb_fleet_proto::{PublicKey, valid_host_id};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["provision_zone"]))]
pub struct ControlRoomSettings {
    /// The domain new sites are made under: a site `demo` answers at
    /// `demo.<zone>`. Must equal the host's `PROVISION_ZONE` (root-owned
    /// `ctl.env`). Unset: no site is built (the setup link would have
    /// nowhere to point).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend(
        "x-label" = "دامنهٔ سایت‌های تازه",
        "x-widget" = "text",
        "x-hint" = "مثلاً karbaft.ir؛ باید با PROVISION_ZONE سرور یکی باشد"
    ))]
    pub provision_zone: Option<String>,
    /// Hosts that call the control room instead of being polled (the agent's
    /// outbound mode). Each entry registers the host's own public key;
    /// removing the entry revokes the host at its next check-in. Edited
    /// through the settings API, not the dashboard form.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outbound_hosts: Vec<OutboundHost>,
}

/// One host registered for outbound check-ins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutboundHost {
    /// The agent's `host_id`.
    pub id: String,
    /// The host's Ed25519 public key, base64 (printed once by the agent).
    pub public_key: String,
}

/// Lower-case DNS name of at least two labels: `[a-z0-9-]`, each label
/// 1–63 long and not starting or ending with `-`; 253 at most.
pub fn valid_zone(z: &str) -> bool {
    let labels: Vec<&str> = z.split('.').collect();
    z.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

impl SettingsGroup for ControlRoomSettings {
    const GROUP: &'static str = "control_room";
    const LABEL: &'static str = "اتاق کنترل";
    const AUDIT_VALUES: &'static [&'static str] = &["provision_zone"];

    fn check(&self) -> Result<(), FieldErrors> {
        if let Some(z) = self.provision_zone.as_deref()
            && !valid_zone(z)
        {
            return Err(FieldErrors::root(
                "pattern",
                "provision_zone: a lower-case domain such as karbaft.ir".into(),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for h in &self.outbound_hosts {
            if !valid_host_id(&h.id) || !seen.insert(h.id.as_str()) {
                return Err(FieldErrors::root(
                    "pattern",
                    "outbound_hosts: each id is a lower-case host id, once".into(),
                ));
            }
            if PublicKey::from_base64(&h.public_key).is_err() {
                return Err(FieldErrors::root(
                    "pattern",
                    "outbound_hosts: public_key is a base64 Ed25519 public key".into(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::valid_zone;

    #[test]
    fn zones() {
        for ok in ["example.ir", "demo.example.ir", "a-1.b2.ir"] {
            assert!(valid_zone(ok), "{ok}");
        }
        for bad in [
            "ir",
            "",
            "Example.ir",
            "a..ir",
            "-a.ir",
            "a-.ir",
            "a.ir/x",
            "a.ir.",
            "a_b.ir",
        ] {
            assert!(!valid_zone(bad), "{bad}");
        }
    }
}
