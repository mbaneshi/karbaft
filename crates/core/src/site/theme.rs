//! The site theme: the kernel settings group `theme` (v2, Rangnameh R1).
//!
//! It stores only the owner's choices; every token is derived from them by
//! [`crate::theme::derive`] at render time, at the pinned
//! `derivation_version`. v1 values (`primary`, `accent`, `radius`, `scale`)
//! are upgraded on read and on write ([`ThemeSettings::upgrade`]); migration
//! 0015 rewrites stored rows.

use crate::command::FieldErrors;
use crate::settings::SettingsGroup;
use crate::theme::{
    self, CURRENT_DERIVATION, Density, DeriveError, Derived, Input, Motion, Rgb, Roundness,
    TypePair,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A built-in palette, or the owner's own pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline)]
pub enum BrandPreset {
    #[default]
    Orosi,
    Firouzeh,
    Anar,
    Zafaran,
    Sang,
    // `primary` and `accent` as the owner set them.
    Custom,
}

impl BrandPreset {
    pub fn id(self) -> &'static str {
        match self {
            BrandPreset::Orosi => "orosi",
            BrandPreset::Firouzeh => "firouzeh",
            BrandPreset::Anar => "anar",
            BrandPreset::Zafaran => "zafaran",
            BrandPreset::Sang => "sang",
            BrandPreset::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ThemeSettings {
    #[schemars(extend("x-label" = "رنگ‌های برند"))]
    pub preset: BrandPreset,
    /// Used when `preset` is `custom`.
    #[schemars(
        regex(pattern = "^#[0-9A-Fa-f]{6}$"),
        extend("x-label" = "رنگ اصلی (برند سفارشی)", "x-widget" = "color")
    )]
    pub primary: String,
    /// Used when `preset` is `custom`.
    #[schemars(
        regex(pattern = "^#[0-9A-Fa-f]{6}$"),
        extend("x-label" = "رنگ تأکید (برند سفارشی)", "x-widget" = "color")
    )]
    pub accent: String,
    #[schemars(extend("x-label" = "جفت قلم"))]
    pub type_pair: TypePairChoice,
    #[schemars(extend("x-label" = "گردی گوشه‌ها"))]
    pub roundness: RoundnessChoice,
    #[schemars(extend("x-label" = "تراکم"))]
    pub density: DensityChoice,
    #[schemars(extend("x-label" = "حرکت"))]
    pub motion: MotionChoice,
    /// The derivation this site is pinned to (a platform update that
    /// changes derivation never changes a published look by itself).
    #[schemars(range(min = 1), extend("x-label" = "نسخهٔ طراحی"))]
    pub derivation_version: u32,
}

/// The settings-facing copies of the derivation's choice enums: inlined in
/// the JSON Schema so the generic settings form shows a select.
macro_rules! choice {
    ($name:ident, $inner:ty, $($variant:ident = $id:literal),+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        #[schemars(inline)]
        pub enum $name {
            $(#[serde(rename = $id)] $variant,)+
        }
        impl From<$name> for $inner {
            fn from(c: $name) -> $inner {
                match c { $($name::$variant => <$inner>::$variant,)+ }
            }
        }
        impl From<$inner> for $name {
            fn from(c: $inner) -> $name {
                match c { $(<$inner>::$variant => $name::$variant,)+ }
            }
        }
    };
}

choice!(
    TypePairChoice,
    TypePair,
    Vazirmatn = "vazirmatn",
    VazirmatnDisplay = "vazirmatn-display",
    VazirmatnSystem = "vazirmatn-system"
);
choice!(
    RoundnessChoice,
    Roundness,
    Sharp = "sharp",
    Soft = "soft",
    Round = "round"
);
choice!(
    DensityChoice,
    Density,
    Compact = "compact",
    Comfortable = "comfortable"
);
choice!(
    MotionChoice,
    Motion,
    None = "none",
    Subtle = "subtle",
    Expressive = "expressive"
);

// Defaults follow the derivation's (`#[default]` cannot sit in a macro arm).
impl Default for TypePairChoice {
    fn default() -> Self {
        TypePair::default().into()
    }
}
impl Default for RoundnessChoice {
    fn default() -> Self {
        Roundness::default().into()
    }
}
impl Default for DensityChoice {
    fn default() -> Self {
        Density::default().into()
    }
}
impl Default for MotionChoice {
    fn default() -> Self {
        Motion::default().into()
    }
}

impl Default for ThemeSettings {
    fn default() -> Self {
        ThemeSettings {
            preset: BrandPreset::Orosi,
            primary: "#16235A".into(),
            accent: "#C8553D".into(),
            type_pair: TypePairChoice::default(),
            roundness: RoundnessChoice::default(),
            density: DensityChoice::default(),
            motion: MotionChoice::default(),
            derivation_version: CURRENT_DERIVATION,
        }
    }
}

impl ThemeSettings {
    /// The colours the derivation uses: the preset's, or the custom pair.
    pub fn colors(&self) -> Option<(Rgb, Rgb)> {
        match self.preset {
            BrandPreset::Custom => Some((Rgb::parse(&self.primary)?, Rgb::parse(&self.accent)?)),
            p => theme::preset(p.id()).map(|p| (p.primary, p.accent)),
        }
    }

    pub fn input(&self) -> Option<Input> {
        let (primary, accent) = self.colors()?;
        Some(Input {
            primary,
            accent,
            type_pair: self.type_pair.into(),
            roundness: self.roundness.into(),
            density: self.density.into(),
            motion: self.motion.into(),
            version: self.derivation_version,
        })
    }

    pub fn derive(&self) -> Result<Derived, DeriveError> {
        let input = self.input().ok_or(DeriveError::UnknownVersion(0))?;
        theme::derive(&input)
    }

    /// Derives, falling back to the platform defaults (never fails): what
    /// the renderer uses, so a bad stored value can't take a site down.
    pub fn derive_or_default(&self) -> Derived {
        self.derive().unwrap_or_else(|_| {
            ThemeSettings::default()
                .derive()
                .expect("the default theme derives")
        })
    }

    /// v1 → v2 (Rangnameh Part 1): `primary`/`accent` → a custom brand,
    /// `radius` → the nearest roundness step, `scale` dropped (text size is
    /// a visitor preference). Anything else is returned unchanged.
    pub fn upgrade_value(v: Value) -> Value {
        let Value::Object(o) = &v else { return v };
        let v1 = !o.contains_key("preset")
            && (o.contains_key("radius") || o.contains_key("scale"))
            && o.contains_key("primary");
        if !v1 {
            return v;
        }
        let d = ThemeSettings::default();
        let radius = o.get("radius").and_then(Value::as_f64).unwrap_or(8.0);
        json!({
            "preset": "custom",
            "primary": o.get("primary").cloned().unwrap_or(json!(d.primary)),
            "accent": o.get("accent").cloned().unwrap_or(json!(d.accent)),
            "type_pair": d.type_pair,
            "roundness": RoundnessChoice::from(Roundness::nearest(radius)),
            "density": d.density,
            "motion": d.motion,
            "derivation_version": 1,
        })
    }
}

impl SettingsGroup for ThemeSettings {
    const GROUP: &'static str = "theme";
    const LABEL: &'static str = "پوسته";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "preset",
        "primary",
        "accent",
        "type_pair",
        "roundness",
        "density",
        "motion",
        "derivation_version",
    ];

    fn upgrade(value: Value) -> Value {
        ThemeSettings::upgrade_value(value)
    }

    /// Refuses a theme the derivation refuses (naming the pair, the ratio
    /// and the nearest passing colour) or a derivation version this build
    /// does not have.
    fn check(&self) -> Result<(), FieldErrors> {
        let mut errors = FieldErrors::default();
        if self.derivation_version > CURRENT_DERIVATION {
            errors.insert(
                "/derivation_version".to_owned(),
                "maximum".to_owned(),
                format!("this build derives versions 1 to {CURRENT_DERIVATION}"),
            );
            return Err(errors);
        }
        match self.derive() {
            Ok(_) => Ok(()),
            Err(DeriveError::Refused(r)) => {
                errors.insert(
                    format!("/{}", r.field),
                    "contrast".to_owned(),
                    r.to_string(),
                );
                Err(errors)
            }
            Err(e) => {
                errors.insert(String::new(), "invalid".to_owned(), e.to_string());
                Err(errors)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_derives_and_is_current() {
        let d = ThemeSettings::default();
        assert_eq!(d.derivation_version, CURRENT_DERIVATION);
        assert!(d.derive().unwrap().all_pass());
        assert!(d.check().is_ok());
    }

    #[test]
    fn every_brand_preset_has_a_palette() {
        for p in [
            BrandPreset::Orosi,
            BrandPreset::Firouzeh,
            BrandPreset::Anar,
            BrandPreset::Zafaran,
            BrandPreset::Sang,
        ] {
            assert!(theme::preset(p.id()).is_some(), "{}", p.id());
            let t = ThemeSettings {
                preset: p,
                ..Default::default()
            };
            assert!(t.derive().unwrap().all_pass(), "{}", p.id());
        }
        assert_eq!(theme::PRESETS.len(), 5);
    }

    #[test]
    fn upgrades_v1() {
        let v1 = json!({"primary": "#17323A", "accent": "#006B70", "radius": 6, "scale": 1.0});
        let v2: ThemeSettings = serde_json::from_value(ThemeSettings::upgrade_value(v1)).unwrap();
        assert_eq!(v2.preset, BrandPreset::Custom);
        assert_eq!(v2.primary, "#17323A");
        assert_eq!(v2.accent, "#006B70");
        assert_eq!(v2.roundness, RoundnessChoice::Soft);
        assert_eq!(v2.derivation_version, 1);
        for (r, want) in [
            (0, RoundnessChoice::Sharp),
            (16, RoundnessChoice::Soft),
            (32, RoundnessChoice::Round),
        ] {
            let v = json!({"primary": "#000000", "accent": "#ffffff", "radius": r, "scale": 1.0});
            let t: ThemeSettings = serde_json::from_value(ThemeSettings::upgrade_value(v)).unwrap();
            assert_eq!(t.roundness, want, "{r}");
        }
        // v2 passes through untouched.
        let v2 = serde_json::to_value(ThemeSettings::default()).unwrap();
        assert_eq!(ThemeSettings::upgrade_value(v2.clone()), v2);
    }

    #[test]
    fn rejects_a_future_derivation_version() {
        let t = ThemeSettings {
            derivation_version: CURRENT_DERIVATION + 1,
            ..Default::default()
        };
        let e = t.check().unwrap_err();
        assert_eq!(
            e.codes.get("/derivation_version").map(String::as_str),
            Some("maximum")
        );
    }

    #[test]
    fn schema_inlines_the_choice_enums() {
        let s = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
        for f in ["preset", "type_pair", "roundness", "density", "motion"] {
            assert!(
                s["properties"][f]["enum"].is_array(),
                "{f}: {}",
                s["properties"][f]
            );
        }
    }
}
