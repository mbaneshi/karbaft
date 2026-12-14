//! `control_room` settings: what the control room needs that is not a
//! secret and may change without a restart. Registered only on a site with
//! `[control_room]` in its config, so no other site shows the group.
//!
//! It lives here, in the server, and not in `[control_room]` of the site
//! config, because that section is a kernel type (`karb_core::config`).

use karb_core::command::FieldErrors;
use karb_core::settings::SettingsGroup;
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
        match self.provision_zone.as_deref() {
            Some(z) if !valid_zone(z) => Err(FieldErrors::root(
                "pattern",
                "provision_zone: a lower-case domain such as karbaft.ir".into(),
            )),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::valid_zone;

    #[test]
    fn zones() {
        for ok in ["karbaft.ir", "demo.karbaft.ir", "a-1.b2.ir"] {
            assert!(valid_zone(ok), "{ok}");
        }
        for bad in [
            "ir",
            "",
            "Karbaft.ir",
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
