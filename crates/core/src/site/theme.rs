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
// The form's Persian labels (`x-labels`) come from `theme::PRESETS`, so
// they are written once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline, transform = preset_labels)]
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

/// The label of the `custom` preset.
pub const CUSTOM_PRESET_LABEL: &str = "رنگ‌های خودم";

fn preset_labels(schema: &mut schemars::Schema) {
    let labels: Vec<Value> = schema
        .get("enum")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .map(|v| {
                    let id = v.as_str().unwrap_or_default();
                    json!(theme::preset(id).map_or(CUSTOM_PRESET_LABEL, |p| p.label))
                })
                .collect()
        })
        .unwrap_or_default();
    schema.insert("x-labels".to_owned(), Value::Array(labels));
}

// Form annotations (#107): `x-order` lists the fields in the order the
// form shows them, `x-labels` names each choice in Persian, `x-show-when`
// shows a field only while another field has a value, and `x-hidden`
// keeps an internal field off the form (its value is kept and saved).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "preset", "primary", "accent", "look", "type_pair", "roundness", "density", "motion"
]))]
pub struct ThemeSettings {
    #[schemars(extend(
        "x-label" = "رنگ‌های برند",
        "x-hint" = "رنگ دکمه‌ها، پیوندها و عنوان‌های سایت. «رنگ‌های خودم» را بزنید تا دو رنگ دلخواه بدهید."
    ))]
    pub preset: BrandPreset,
    /// Used when `preset` is `custom`.
    #[schemars(
        regex(pattern = "^#[0-9A-Fa-f]{6}$"),
        extend(
            "x-label" = "رنگ اصلی",
            "x-widget" = "color",
            "x-show-when" = { "preset": "custom" }
        )
    )]
    pub primary: String,
    /// Used when `preset` is `custom`.
    #[schemars(
        regex(pattern = "^#[0-9A-Fa-f]{6}$"),
        extend(
            "x-label" = "رنگ تأکید",
            "x-widget" = "color",
            "x-show-when" = { "preset": "custom" }
        )
    )]
    pub accent: String,
    /// Shape, depth, border and pattern: never a colour (the derivation owns
    /// those), so contrast holds for every look.
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "سبک",
        "x-hint" = "حال‌وهوای سایت: گوشه‌ها، سایه‌ها، کادرها و نقش. رنگ‌ها همان رنگ‌های برند شما می‌مانند."
    ))]
    pub look: LookChoice,
    #[schemars(extend(
        "x-label" = "فونت",
        "x-hint" = "فونت عنوان‌ها و متن سایت."
    ))]
    pub type_pair: TypePairChoice,
    #[schemars(extend(
        "x-label" = "گردی گوشه‌ها",
        "x-hint" = "گوشهٔ دکمه‌ها و کادرها تیز باشد یا گرد."
    ))]
    pub roundness: RoundnessChoice,
    #[schemars(extend(
        "x-label" = "فاصله‌ها",
        "x-hint" = "فاصلهٔ میان بخش‌ها و کادرهای صفحه: کم یا دلباز."
    ))]
    pub density: DensityChoice,
    #[schemars(extend(
        "x-label" = "پویانمایی",
        "x-hint" = "جلوه‌های حرکتی کوچک، مثل نرم باز شدن منو و دکمه‌ها."
    ))]
    pub motion: MotionChoice,
    /// The derivation this site is pinned to (a platform update that
    /// changes derivation never changes a published look by itself).
    #[schemars(range(min = 1), extend("x-label" = "نسخهٔ طراحی", "x-hidden" = true))]
    pub derivation_version: u32,
}

/// The settings-facing copies of the derivation's choice enums: inlined in
/// the JSON Schema so the generic settings form shows a select, with one
/// Persian label per value (`x-labels`, in `enum` order).
macro_rules! choice {
    ($name:ident, $inner:ty, $($variant:ident = $id:literal => $label:literal),+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
        #[schemars(inline, extend("x-labels" = [$($label),+]))]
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

/// The look of the site (spec 2026-12-17-theme-engine-design.md). `classic`
/// is how every site looked before looks existed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(inline, extend("x-labels" = [
    "کلاسیک", "نرم و مدرن", "مینیمال", "رسمی و ساده", "مجله‌ای", "بنتو",
    "نئوبروتالیسم", "طبیعی و خاکی", "کاشی هفت‌رنگ", "گره‌چینی", "ارسی"
]))]
pub enum LookChoice {
    #[default]
    #[serde(rename = "classic")]
    Classic,
    #[serde(rename = "soft")]
    Soft,
    #[serde(rename = "minimal")]
    Minimal,
    #[serde(rename = "civic")]
    Civic,
    #[serde(rename = "editorial")]
    Editorial,
    #[serde(rename = "bento")]
    Bento,
    #[serde(rename = "neo")]
    Neo,
    #[serde(rename = "nature")]
    Nature,
    #[serde(rename = "haft-rang")]
    HaftRang,
    #[serde(rename = "girih")]
    Girih,
    #[serde(rename = "orosi")]
    Orosi,
}

choice!(
    TypePairChoice,
    TypePair,
    Vazirmatn = "vazirmatn" => "وزیرمتن",
    VazirmatnDisplay = "vazirmatn-display" => "وزیرمتن با تیتر پررنگ",
    VazirmatnSystem = "vazirmatn-system" => "وزیرمتن با فونت دستگاه",
    Markazi = "markazi" => "مرکزی (نسخ، رسمی)",
    Estedad = "estedad" => "استعداد (ساده و امروزی)",
    LalezarVazirmatn = "lalezar-vazirmatn" => "تیتر لاله‌زار با متن وزیرمتن"
);
choice!(
    RoundnessChoice,
    Roundness,
    Sharp = "sharp" => "تیز",
    Soft = "soft" => "نرم",
    Round = "round" => "گرد"
);
choice!(
    DensityChoice,
    Density,
    Compact = "compact" => "جمع‌وجور",
    Comfortable = "comfortable" => "راحت"
);
choice!(
    MotionChoice,
    Motion,
    None = "none" => "بدون حرکت",
    Subtle = "subtle" => "ملایم",
    Expressive = "expressive" => "پرجنب‌وجوش"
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
            look: LookChoice::default(),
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
    const LABEL: &'static str = "رنگ و فونت";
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
    fn schema_labels_orders_and_hides() {
        let s = serde_json::to_value(schemars::schema_for!(ThemeSettings)).unwrap();
        let props = s["properties"].as_object().unwrap();
        for (name, field) in props {
            if let Some(values) = field["enum"].as_array() {
                let labels = field["x-labels"]
                    .as_array()
                    .unwrap_or_else(|| panic!("{name}"));
                assert_eq!(labels.len(), values.len(), "{name}");
                assert!(
                    labels
                        .iter()
                        .all(|l| l.as_str().is_some_and(|l| !l.is_empty()))
                );
            }
        }
        assert_eq!(
            s["properties"]["preset"]["x-labels"][0],
            "ارسی (سرمه‌ای و آجری)"
        );
        assert_eq!(
            s["properties"]["preset"]["x-labels"][5],
            CUSTOM_PRESET_LABEL
        );
        assert_eq!(s["properties"]["derivation_version"]["x-hidden"], true);
        assert_eq!(
            s["properties"]["primary"]["x-show-when"],
            json!({"preset": "custom"})
        );
        // Every visible field is ordered, exactly once.
        let mut order: Vec<&str> = s["x-order"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        order.sort_unstable();
        let mut visible: Vec<&str> = props
            .iter()
            .filter(|(_, f)| f["x-hidden"] != true)
            .map(|(k, _)| k.as_str())
            .collect();
        visible.sort_unstable();
        assert_eq!(order, visible);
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
