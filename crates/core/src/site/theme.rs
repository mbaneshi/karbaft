//! The site theme: the kernel settings group `theme` (v2, Rangnameh R1).
//!
//! It stores only the owner's choices; every token is derived from them by
//! [`crate::theme::derive`] at render time, at the pinned
//! `derivation_version`. v1 values (`primary`, `accent`, `radius`, `scale`)
//! are upgraded on read and on write ([`ThemeSettings::upgrade`]); migration
//! 0015 rewrites stored rows.

use crate::command::FieldErrors;
use crate::settings::SettingsGroup;
use crate::theme::palette::Palette;
use crate::theme::{
    self, CURRENT_DERIVATION, Density, DeriveError, Derived, Input, Motion, Rgb, Roundness,
    TypePair, scale,
};
use scale::{ScaleValues, Scales};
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

/// Theme keys a later binary writes, stripped on read. A theme denies
/// unknown keys, so without this a reverted binary would fall back to the
/// default theme and lose the brand colours. Empty: this binary reads every
/// key it knows (stage 3b's `scales`, `heading_face` and `body_face` were
/// listed here in 3a); the next stage that adds a theme key lists it in the
/// binary before it.
pub const LATER_KEYS: [&str; 0] = [];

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
    "preset", "primary", "accent", "look", "type_pair", "roundness", "density", "motion", "mode",
    "heading_face", "body_face", "scales", "palette"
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
    pub look: LookId,
    #[schemars(extend(
        "x-label" = "فونت",
        "x-hint" = "فونت عنوان‌ها و متن سایت."
    ))]
    pub type_pair: TypePair,
    #[schemars(extend(
        "x-label" = "گردی گوشه‌ها",
        "x-hint" = "گوشهٔ دکمه‌ها و کادرها تیز باشد یا گرد."
    ))]
    pub roundness: Roundness,
    #[schemars(extend(
        "x-label" = "فاصله‌ها",
        "x-hint" = "فاصلهٔ میان بخش‌ها و کادرهای صفحه: کم یا دلباز."
    ))]
    pub density: Density,
    #[schemars(extend(
        "x-label" = "پویانمایی",
        "x-hint" = "جلوه‌های حرکتی کوچک، مثل نرم باز شدن منو و دکمه‌ها."
    ))]
    pub motion: Motion,
    /// Light or dark: the visitor's to choose, or pinned by the site. It
    /// changes no derived value, only what the page's root carries.
    #[serde(default, skip_serializing_if = "ModeChoice::is_auto")]
    #[schemars(extend(
        "default" = "auto",
        "x-label" = "روشن یا تیره",
        "x-hint" = "بازدیدکننده خودش انتخاب کند، یا سایت همیشه روشن یا همیشه تیره باشد."
    ))]
    pub mode: ModeChoice,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "optional_face", extend(
        "x-label" = "فونت عنوان‌ها",
        "x-hint" = "به جای فونت عنوان‌های «فونت» بالا؛ خالی یعنی همان."
    ))]
    pub heading_face: Option<FaceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "optional_face", extend(
        "x-label" = "فونت متن",
        "x-hint" = "به جای فونت متن «فونت» بالا؛ خالی یعنی همان."
    ))]
    pub body_face: Option<FaceId>,
    /// The site's own step values (rung 2), within the platform's ranges.
    #[serde(default, skip_serializing_if = "ScaleValues::is_empty")]
    #[schemars(
        schema_with = "crate::theme::scale::values_schema",
        extend(
            "x-label" = "اندازه‌های خود سایت",
            "x-hint" = "فاصله‌ها، گوشه‌ها، اندازهٔ نوشته‌ها و پهناها به دلخواه شما؛ خالی یعنی اندازهٔ پیش‌فرض."
        )
    )]
    pub scales: ScaleValues,
    /// The site's palette (#670 package 1): the page's ground, six colours
    /// and three blends a section or a box may be painted with.
    #[serde(default, skip_serializing_if = "Palette::is_empty")]
    #[schemars(
        schema_with = "crate::theme::palette::schema",
        extend(
            "x-hint" = "رنگ‌هایی که یک بخش یا کادر می‌تواند با آن‌ها رنگ شود؛ خالی یعنی رنگ‌هایی که از رنگ برند شما ساخته می‌شود."
        )
    )]
    pub palette: Palette,
    /// The derivation this site is pinned to (a platform update that
    /// changes derivation never changes a published look by itself).
    #[schemars(range(min = 1), extend("x-label" = "نسخهٔ طراحی", "x-hidden" = true))]
    pub derivation_version: u32,
}

/// Which colour mode a site is shown in (`theme.mode`, #670).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(inline, extend("x-labels" = ["به انتخاب بازدیدکننده", "همیشه روشن", "همیشه تیره"]))]
pub enum ModeChoice {
    #[default]
    Auto,
    Light,
    Dark,
}

impl ModeChoice {
    pub fn is_auto(&self) -> bool {
        *self == ModeChoice::Auto
    }

    /// The `data-color-mode` a pinned page's root carries; `None` leaves it
    /// to the visitor.
    pub fn pinned(self) -> Option<&'static str> {
        match self {
            ModeChoice::Auto => None,
            ModeChoice::Light => Some("light"),
            ModeChoice::Dark => Some("dark"),
        }
    }
}

/// The look of the site (spec 2026-12-17-theme-engine-design.md): one of
/// [`scale::looks`], stored as its id; an unknown id is refused when read.
/// `classic` is how every site looked before looks existed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct LookId(String);

impl LookId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for LookId {
    fn default() -> Self {
        LookId("classic".into())
    }
}

impl TryFrom<String> for LookId {
    type Error = String;
    fn try_from(id: String) -> Result<LookId, String> {
        match scale::look(&id) {
            Some(_) => Ok(LookId(id)),
            None => Err(format!("unknown look {id:?}")),
        }
    }
}

impl From<LookId> for String {
    fn from(l: LookId) -> String {
        l.0
    }
}

/// Inlined, so the settings form shows a select: the ids in `looks.json`
/// order, one Persian label each (`x-labels`).
impl JsonSchema for LookId {
    fn inline_schema() -> bool {
        true
    }
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "LookId".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let (ids, labels): (Vec<&str>, Vec<&str>) = scale::looks()
            .iter()
            .map(|l| (l.id.as_str(), l.label.as_str()))
            .unzip();
        schemars::json_schema!({"type": "string", "enum": ids, "x-labels": labels})
    }
}

/// A vendored face (`scale::data().faces`), stored as its id; an unknown id
/// is refused when read. Inlined like [`LookId`]: the ids in id order, one
/// Persian label each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FaceId(String);

impl FaceId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for FaceId {
    type Error = String;
    fn try_from(id: String) -> Result<FaceId, String> {
        match scale::face(&id) {
            Some(_) => Ok(FaceId(id)),
            None => Err(format!("unknown face {id:?}")),
        }
    }
}

impl From<FaceId> for String {
    fn from(f: FaceId) -> String {
        f.0
    }
}

impl JsonSchema for FaceId {
    fn inline_schema() -> bool {
        true
    }
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "FaceId".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let faces = &scale::data().faces;
        let ids: Vec<&String> = faces.keys().collect();
        let labels: Vec<&String> = faces.values().map(|f| &f.label).collect();
        schemars::json_schema!({"type": "string", "enum": ids, "x-labels": labels})
    }
}

/// An optional face: [`FaceId`]'s choices plus `null`, labelled as the
/// type pair's own face, so the form's select can go back to it.
fn optional_face(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut s = FaceId::json_schema(g);
    s.insert("type".into(), json!(["string", "null"]));
    for (key, last) in [
        ("enum", Value::Null),
        ("x-labels", json!("همان فونتِ «فونت»")),
    ] {
        if let Some(Value::Array(a)) = s.get_mut(key) {
            a.push(last);
        }
    }
    s
}

impl Default for ThemeSettings {
    fn default() -> Self {
        ThemeSettings {
            preset: BrandPreset::Orosi,
            primary: "#16235A".into(),
            accent: "#C8553D".into(),
            look: LookId::default(),
            type_pair: TypePair::default(),
            roundness: Roundness::default(),
            density: Density::default(),
            motion: Motion::default(),
            mode: ModeChoice::default(),
            heading_face: None,
            body_face: None,
            scales: ScaleValues::default(),
            palette: Palette::default(),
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
        self.input_with(self.colors())
    }

    fn input_with(&self, colors: Option<(Rgb, Rgb)>) -> Option<Input> {
        let (primary, accent) = colors?;
        Some(Input {
            primary,
            accent,
            type_pair: self.type_pair,
            roundness: self.roundness,
            density: self.density,
            motion: self.motion,
            scales: self.scales.clone(),
            heading_face: self.heading_face.clone().map(String::from),
            body_face: self.body_face.clone().map(String::from),
            palette: self.palette.clone(),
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

    /// The resolved scales for this theme's choices. Scales never read a
    /// colour, so a theme whose colours do not parse still has them.
    pub fn scales(&self) -> Scales {
        Scales::of(&self.choices())
    }

    /// The derivation's input with placeholder colours: everything but colour.
    fn choices(&self) -> Input {
        let colors = Some((Rgb(0, 0, 0), Rgb(0, 0, 0)));
        self.input_with(colors).expect("colours given")
    }

    /// The faces a page loads: its type pair's, or its own heading and body face.
    pub fn fonts(&self) -> scale::Fonts {
        scale::fonts_for(
            self.type_pair,
            self.heading_face.as_ref().map(FaceId::as_str),
            self.body_face.as_ref().map(FaceId::as_str),
        )
    }

    /// The value part of the look's rule:
    /// `html[data-look="<id>"]{--radius-card:..;--radius-control:..}`, the
    /// look's values in `LOOK_TOKENS` order; "" for a look that sets none.
    pub fn look_css(&self) -> String {
        let Some(look) = scale::look(self.look.as_str()).filter(|l| !l.set.is_empty()) else {
            return String::new();
        };
        // A site's own value beats the look's (its step, as the derivation wrote it).
        let statics = self.scales().statics();
        let own = |token: &str| match token {
            "radius.card" => self.scales.get("radius", "card"),
            "radius.control" => self.scales.get("radius", "control"),
            _ => self.scales.get("type", "heading_weight"),
        };
        let values: Vec<String> = scale::LOOK_TOKENS
            .iter()
            .filter_map(|k| {
                let v = match own(k) {
                    Some(_) => statics.get(k)?.as_str(),
                    None => look.set.get(*k)?.as_str(),
                };
                look.set
                    .contains_key(*k)
                    .then(|| format!("{}:{v}", theme::css_name(k)))
            })
            .collect();
        format!("html[data-look=\"{}\"]{{{}}}", look.id, values.join(";"))
    }

    /// v1 → v2 (Rangnameh Part 1): `primary`/`accent` → a custom brand,
    /// `radius` → the nearest roundness step, `scale` dropped (text size is
    /// a visitor preference). Anything else is returned unchanged.
    pub fn upgrade_value(mut v: Value) -> Value {
        // A theme a later binary wrote (UI primitives stage 3b): read without
        // the site's own values, so that binary can be reverted to this one.
        if let Value::Object(o) = &mut v {
            let gone: Vec<&str> = LATER_KEYS
                .into_iter()
                .filter(|k| o.remove(*k).is_some())
                .collect();
            if !gone.is_empty() {
                tracing::warn!(keys = ?gone, "theme keys from a later version ignored");
            }
        }
        // The form sends every field: a face or a step left to the platform
        // is null. Absent means the same, so it is stored absent.
        if let Value::Object(o) = &mut v {
            o.retain(|k, x| !(x.is_null() && ["heading_face", "body_face"].contains(&k.as_str())));
            if let Some(Value::Object(scales)) = o.get_mut("scales") {
                for steps in scales.values_mut().filter_map(Value::as_object_mut) {
                    steps.retain(|_, x| !x.is_null());
                }
                scales.retain(|_, f| f.as_object().is_none_or(|s| !s.is_empty()));
            }
            if o.get("scales")
                .is_some_and(|s| s.as_object().is_some_and(|s| s.is_empty()))
            {
                o.remove("scales");
            }
            // The palette the same way: an emptied colour or stop is absent,
            // a blend without its first stop is no blend.
            if let Some(Value::Object(p)) = o.get_mut("palette") {
                if let Some(Value::Object(b)) = p.get_mut("blends") {
                    b.values_mut()
                        .filter_map(Value::as_object_mut)
                        .for_each(|s| s.retain(|_, x| !x.is_null()));
                    b.retain(|_, s| s.get("from").is_some());
                }
                if let Some(Value::Object(t)) = p.get_mut("tones") {
                    t.retain(|_, x| !x.is_null());
                }
                p.retain(|_, x| !x.is_null() && x.as_object().is_none_or(|g| !g.is_empty()));
            }
            if o.get("palette")
                .is_some_and(|p| p.as_object().is_some_and(|p| p.is_empty()))
            {
                o.remove("palette");
            }
        }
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
            "roundness": Roundness::nearest(radius),
            "density": d.density,
            "motion": d.motion,
            "derivation_version": 1,
        })
    }
}

impl SettingsGroup for ThemeSettings {
    const GROUP: &'static str = "theme";
    const LABEL: &'static str = "رنگ و فونت";
    const TOLERANT_READ: bool = true;
    const AUDIT_VALUES: &'static [&'static str] = &[
        "preset",
        "primary",
        "accent",
        "type_pair",
        "roundness",
        "density",
        "motion",
        "heading_face",
        "body_face",
        "scales",
        "palette",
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
        for (at, code) in scale::check_order(&self.choices()) {
            let why = "each step must be larger than the one before it";
            errors.insert(at, code, why.to_owned());
        }
        if !errors.codes.is_empty() {
            return Err(errors);
        }
        match self.derive() {
            Ok(_) => {
                let input = self.input().ok_or_else(|| errors.clone())?;
                for (at, code, why) in theme::palette::problems(&input) {
                    errors.insert(at, code, why);
                }
                if errors.codes.is_empty() {
                    Ok(())
                } else {
                    Err(errors)
                }
            }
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
        assert_eq!(v2.roundness, Roundness::Soft);
        assert_eq!(v2.derivation_version, 1);
        for (r, want) in [
            (0, Roundness::Sharp),
            (16, Roundness::Soft),
            (32, Roundness::Round),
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
