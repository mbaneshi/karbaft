//! Derivation version 1. Released versions never change their output
//! (a published site pins its version); a new look is a new version.

use super::Input;
use super::color::{Oklch, Rgb, contrast, shown};
use super::scale::Scales;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    Light,
    Dark,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Light, Mode::Dark];

    pub const fn name(self) -> &'static str {
        match self {
            Mode::Light => "light",
            Mode::Dark => "dark",
        }
    }
}

// The derivation's view: a complete, checked set of surface, text, accent
// and border roles that re-maps the semantic variables inside the band, so
// blocks never pick raw colours. The doc comment below is the page schema's.
/// A section's colour scheme: one of the band schemes the theme derives
/// (`[data-band]`), so every band stays readable in both modes.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
#[schemars(extend("x-labels" = ["روشن", "ملایم", "رنگ برند", "معکوس"]))]
pub enum Band {
    Light,
    Muted,
    Brand,
    Inverse,
}

impl Band {
    pub const ALL: [Band; 4] = [Band::Light, Band::Muted, Band::Brand, Band::Inverse];

    pub const fn name(self) -> &'static str {
        match self {
            Band::Light => "light",
            Band::Muted => "muted",
            Band::Brand => "brand",
            Band::Inverse => "inverse",
        }
    }
}

/// The colour tokens of one mode or band (`color.*` names), plus the
/// non-opaque values that are not contrast-checked (`extra`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModeTokens {
    pub colors: BTreeMap<&'static str, Rgb>,
    pub extra: BTreeMap<&'static str, String>,
}

/// Every text/surface pair the gate checks, with its WCAG AA minimum:
/// 4.5:1 for text, 3:1 for UI edges and focus. A pair whose tokens a
/// scheme does not define is skipped (bands carry a subset).
pub const PAIRS: &[(&str, &str, f64)] = &[
    ("color.text.default", "color.surface.page", 4.5),
    ("color.text.default", "color.surface.raised", 4.5),
    ("color.text.default", "color.surface.sunken", 4.5),
    ("color.text.default", "color.surface.hover", 4.5),
    ("color.text.default", "color.surface.selected", 4.5),
    ("color.text.muted", "color.surface.page", 4.5),
    ("color.text.muted", "color.surface.raised", 4.5),
    ("color.text.muted", "color.surface.sunken", 4.5),
    ("color.text.brand", "color.surface.page", 4.5),
    ("color.text.brand", "color.surface.raised", 4.5),
    ("color.text.brand", "color.surface.sunken", 4.5),
    ("color.text.on-inverse", "color.surface.inverse", 4.5),
    ("color.accent.on-accent", "color.accent.default", 4.5),
    ("color.accent.edge", "color.surface.page", 3.0),
    ("color.accent.edge", "color.surface.raised", 3.0),
    ("color.border.strong", "color.surface.page", 3.0),
    ("color.border.strong", "color.surface.raised", 3.0),
    ("color.state.danger", "color.surface.page", 4.5),
    ("color.state.danger", "color.surface.raised", 4.5),
    ("color.state.success", "color.surface.page", 4.5),
    ("color.state.success", "color.surface.raised", 4.5),
    ("color.state.warning", "color.surface.page", 4.5),
    ("color.state.warning", "color.surface.raised", 4.5),
    ("color.state.info", "color.surface.page", 4.5),
    ("color.state.info", "color.surface.raised", 4.5),
    ("color.text.on-state", "color.state.danger", 4.5),
    ("color.text.on-state", "color.state.success", 4.5),
    ("color.text.on-state", "color.state.warning", 4.5),
    ("color.text.on-state", "color.state.info", 4.5),
    ("color.focus.ring", "color.surface.page", 3.0),
    ("color.focus.ring", "color.surface.raised", 3.0),
];

/// One measured pair. `adjusted` is true when the platform moved the text
/// colour away from its starting shade to pass.
#[derive(Debug, Clone, PartialEq)]
pub struct Check {
    /// `light`, `dark`, or `band <name> <mode>`.
    pub scope: String,
    pub text: &'static str,
    pub surface: &'static str,
    pub ratio: f64,
    pub min: f64,
    pub adjusted: bool,
}

impl Check {
    pub fn pass(&self) -> bool {
        self.ratio >= self.min
    }
}

/// An exact colour that cannot serve its role.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal {
    /// The choice at fault: `primary` or `accent`.
    pub field: &'static str,
    pub scope: String,
    pub text: &'static str,
    pub surface: &'static str,
    pub ratio: f64,
    pub min: f64,
    /// The nearest colour (same hue and chroma, other lightness) that passes.
    pub suggestion: Rgb,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "این رنگ خوانا نمی‌شود: {} روی {} ({}) نسبت {:.2} است و دست‌کم {:.1} لازم است؛ نزدیک‌ترین رنگ قابل‌قبول {}",
            self.text,
            self.surface,
            self.scope,
            shown(self.ratio),
            self.min,
            self.suggestion
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeriveError {
    Refused(Refusal),
    UnknownVersion(u32),
}

impl fmt::Display for DeriveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeriveError::Refused(r) => r.fmt(f),
            DeriveError::UnknownVersion(v) => write!(f, "unknown derivation version {v}"),
        }
    }
}

impl From<Refusal> for DeriveError {
    fn from(r: Refusal) -> DeriveError {
        DeriveError::Refused(r)
    }
}

/// The derived theme: colours per mode and per band, the non-colour
/// tokens, and the contrast verdict over every pair.
#[derive(Debug, Clone, PartialEq)]
pub struct Derived {
    pub derivation_version: u32,
    pub modes: BTreeMap<Mode, ModeTokens>,
    pub bands: BTreeMap<(Band, Mode), ModeTokens>,
    /// `radius.*`, `space.*`, `font.*`, `motion.*` as CSS values.
    pub statics: BTreeMap<&'static str, String>,
    pub checks: Vec<Check>,
}

/// Theme choices → every semantic token, at the input's version.
pub fn derive(input: &Input) -> Result<Derived, DeriveError> {
    match input.version {
        1 => Ok(v1(input)?),
        v => Err(DeriveError::UnknownVersion(v)),
    }
}

// ---------------------------------------------------------------- v1

const TEXT: f64 = 4.5;
const UI: f64 = 3.0;

fn passes(c: Rgb, surfaces: &[Rgb], min: f64) -> bool {
    surfaces.iter().all(|s| contrast(c, *s) >= min)
}

fn worst(c: Rgb, surfaces: &[Rgb]) -> f64 {
    surfaces
        .iter()
        .map(|s| contrast(c, *s))
        .fold(f64::INFINITY, f64::min)
}

/// Light surfaces push a colour darker, dark ones lighter.
fn surfaces_are_light(surfaces: &[Rgb]) -> bool {
    let avg = surfaces.iter().map(|s| s.luminance()).sum::<f64>() / surfaces.len() as f64;
    // The luminance where black and white text contrast equally.
    avg > 0.179
}

/// `start`, or the first shade of it (lightness moved away from the
/// surfaces) that reaches `min` against every surface; pure black or white
/// as the last resort. The flag says whether it moved.
fn ensure(start: Oklch, surfaces: &[Rgb], min: f64) -> Option<(Rgb, bool)> {
    let first = start.to_rgb();
    if passes(first, surfaces, min) {
        return Some((first, false));
    }
    let darker = surfaces_are_light(surfaces);
    let step = if darker { -0.005 } else { 0.005 };
    let mut l = start.l;
    while (0.0..=1.0).contains(&(l + step)) {
        l += step;
        let c = start.with_l(l).to_rgb();
        if passes(c, surfaces, min) {
            return Some((c, true));
        }
    }
    let end = if darker { Rgb::BLACK } else { Rgb::WHITE };
    passes(end, surfaces, min).then_some((end, true))
}

/// Text that reads on every one of `fills`: a near-white or near-black
/// tinted with the brand hue, else pure white or black.
pub(super) fn text_on(fills: &[Rgb], hue: f64) -> Option<Rgb> {
    let light = Oklch::new(0.985, 0.012, hue).to_rgb();
    let dark = Oklch::new(0.2, 0.03, hue).to_rgb();
    let (first, pure_first, second, pure_second) = if worst(light, fills) >= worst(dark, fills) {
        (light, Rgb::WHITE, dark, Rgb::BLACK)
    } else {
        (dark, Rgb::BLACK, light, Rgb::WHITE)
    };
    [first, pure_first, second, pure_second]
        .into_iter()
        .find(|c| passes(*c, fills, TEXT))
}

/// The nearest lightness of `fill` that some text reads on.
fn nearest_fill(fill: Rgb, others: &[Rgb], hue: f64) -> Rgb {
    let o = fill.to_oklch();
    for k in 1..=200 {
        for dir in [-1.0, 1.0] {
            let l = o.l + dir * f64::from(k) * 0.005;
            if !(0.0..=1.0).contains(&l) {
                continue;
            }
            let c = o.with_l(l).to_rgb();
            let mut fills = vec![c];
            fills.extend_from_slice(others);
            if text_on(&fills, hue).is_some() {
                return c;
            }
        }
    }
    fill
}

/// Text on an exact brand fill, or the refusal naming the pair.
#[allow(clippy::too_many_arguments)]
fn text_on_fill(
    field: &'static str,
    scope: &str,
    text: &'static str,
    surface: &'static str,
    fill: Rgb,
    others: &[Rgb],
    hue: f64,
) -> Result<Rgb, Refusal> {
    let mut fills = vec![fill];
    fills.extend_from_slice(others);
    text_on(&fills, hue).ok_or_else(|| {
        let best = worst(Rgb::WHITE, &fills).max(worst(Rgb::BLACK, &fills));
        Refusal {
            field,
            scope: scope.to_owned(),
            text,
            surface,
            ratio: best,
            min: TEXT,
            suggestion: nearest_fill(fill, others, hue),
        }
    })
}

struct Builder {
    colors: BTreeMap<&'static str, Rgb>,
    extra: BTreeMap<&'static str, String>,
    adjusted: BTreeSet<&'static str>,
}

impl Builder {
    fn new() -> Builder {
        Builder {
            colors: BTreeMap::new(),
            extra: BTreeMap::new(),
            adjusted: BTreeSet::new(),
        }
    }

    fn set(&mut self, name: &'static str, c: Rgb) -> Rgb {
        self.colors.insert(name, c);
        c
    }

    fn get(&self, name: &str) -> Rgb {
        self.colors[name]
    }

    /// Sets `name` to `start` adjusted against `surfaces`; when no shade
    /// passes (it cannot for single-polarity surfaces) `fallback` is used.
    fn ensure(
        &mut self,
        name: &'static str,
        start: Oklch,
        surfaces: &[&str],
        min: f64,
        fallback: Rgb,
    ) -> Rgb {
        let s: Vec<Rgb> = surfaces.iter().map(|n| self.get(n)).collect();
        self.ensure_on(name, start, &s, min, fallback)
    }

    /// [`Builder::ensure`] against colours given as such.
    fn ensure_on(
        &mut self,
        name: &'static str,
        start: Oklch,
        s: &[Rgb],
        min: f64,
        fallback: Rgb,
    ) -> Rgb {
        let (c, moved) = ensure(start, s, min).unwrap_or((fallback, true));
        if moved {
            self.adjusted.insert(name);
        }
        self.set(name, c)
    }

    fn finish(self) -> (ModeTokens, BTreeSet<&'static str>) {
        (
            ModeTokens {
                colors: self.colors,
                extra: self.extra,
            },
            self.adjusted,
        )
    }
}

const STATES: [(&str, f64, f64); 4] = [
    ("color.state.danger", 27.0, 0.17),
    ("color.state.success", 150.0, 0.13),
    ("color.state.warning", 70.0, 0.12),
    ("color.state.info", 250.0, 0.13),
];

/// Lightness, chroma and hue of the brand primary, and the small chroma
/// neutrals are tinted with.
pub(super) struct Hue {
    p: Oklch,
    pub(super) h: f64,
    nc: f64,
}

pub(super) fn hue(input: &Input) -> Hue {
    let p = input.primary.to_oklch();
    Hue {
        p,
        h: p.h,
        nc: (p.c * 0.15).min(0.012),
    }
}

impl Hue {
    fn n(&self, l: f64, k: f64) -> Oklch {
        Oklch::new(l, self.nc * k, self.h)
    }

    /// A tint of the brand hue with chroma `share` of the primary's, capped.
    fn t(&self, l: f64, share: f64, cap: f64) -> Oklch {
        Oklch::new(l, (self.p.c * share).min(cap), self.h)
    }
}

fn mode_tokens(
    input: &Input,
    hue: &Hue,
    mode: Mode,
) -> Result<(ModeTokens, BTreeSet<&'static str>), Refusal> {
    let mut b = Builder::new();
    let light = mode == Mode::Light;
    let scope = mode.name();
    let ink = if light { Rgb::BLACK } else { Rgb::WHITE };
    let all = [
        "color.surface.page",
        "color.surface.raised",
        "color.surface.sunken",
        "color.surface.hover",
        "color.surface.selected",
    ];
    let three = &all[..3];
    let two = &all[..2];
    if light {
        // The site's own ground, when it is inside the paper range.
        let page = super::palette::ground(input);
        b.set(
            "color.surface.page",
            page.unwrap_or_else(|| hue.n(0.985, 0.5).to_rgb()),
        );
        b.set("color.surface.raised", Rgb::WHITE);
        b.set("color.surface.sunken", hue.n(0.955, 1.0).to_rgb());
        b.set("color.surface.hover", hue.t(0.95, 0.25, 0.03).to_rgb());
        b.set("color.surface.selected", hue.t(0.915, 0.4, 0.05).to_rgb());
        // The owner's exact primary is the inverse fill in light mode.
        b.set("color.surface.inverse", input.primary);
    } else {
        b.set("color.surface.page", hue.n(0.17, 1.5).to_rgb());
        b.set("color.surface.raised", hue.n(0.21, 1.5).to_rgb());
        b.set("color.surface.sunken", hue.n(0.14, 1.0).to_rgb());
        b.set("color.surface.hover", hue.t(0.26, 0.3, 0.04).to_rgb());
        b.set("color.surface.selected", hue.t(0.3, 0.45, 0.06).to_rgb());
        b.set("color.surface.inverse", hue.t(0.86, 1.0, 0.1).to_rgb());
    }
    let (text_l, muted_l, border_l, strong_l) = if light {
        (0.25, 0.48, 0.9, 0.62)
    } else {
        (0.93, 0.74, 0.32, 0.55)
    };
    b.ensure("color.text.default", hue.n(text_l, 2.0), &all, TEXT, ink);
    b.ensure("color.text.muted", hue.n(muted_l, 2.0), three, TEXT, ink);
    let brand_start = if light { hue.p } else { hue.t(0.8, 1.0, 0.12) };
    b.ensure("color.text.brand", brand_start, three, TEXT, ink);
    let inverse = b.get("color.surface.inverse");
    let on_inverse = text_on_fill(
        "primary",
        scope,
        "color.text.on-inverse",
        "color.surface.inverse",
        inverse,
        &[],
        hue.h,
    )?;
    b.set("color.text.on-inverse", on_inverse);
    // The owner's exact accent is the call-to-action fill in both modes;
    // the text on it and its edge are derived.
    b.set("color.accent.default", input.accent);
    let on_accent = text_on_fill(
        "accent",
        scope,
        "color.accent.on-accent",
        "color.accent.default",
        input.accent,
        &[],
        hue.h,
    )?;
    b.set("color.accent.on-accent", on_accent);
    b.ensure("color.accent.edge", input.accent.to_oklch(), two, UI, ink);
    b.set("color.border.default", hue.n(border_l, 1.0).to_rgb());
    b.ensure("color.border.strong", hue.n(strong_l, 1.0), two, UI, ink);
    let state_l = if light { 0.5 } else { 0.8 };
    for (name, h, c) in STATES {
        b.ensure(name, Oklch::new(state_l, c, h), two, TEXT, ink);
    }
    let states: Vec<Rgb> = STATES.iter().map(|(n, ..)| b.get(n)).collect();
    let on_state = text_on_fill(
        "primary",
        scope,
        "color.text.on-state",
        "color.state.danger",
        states[0],
        &states[1..],
        hue.h,
    )?;
    b.set("color.text.on-state", on_state);
    b.ensure("color.focus.ring", brand_start, two, UI, ink);
    let shadow = hue.n(0.15, 1.0).to_rgb();
    if light {
        b.extra
            .insert("color.overlay.scrim", shadow.with_alpha(0.45));
        b.extra.insert(
            "shadow.overlay",
            format!(
                "0 0.5rem 1.5rem {}, 0 0.1rem 0.3rem {}",
                shadow.with_alpha(0.18),
                shadow.with_alpha(0.12)
            ),
        );
    } else {
        b.extra
            .insert("color.overlay.scrim", Rgb::BLACK.with_alpha(0.6));
        b.extra.insert(
            "shadow.overlay",
            format!("0 0.5rem 1.5rem {}", Rgb::BLACK.with_alpha(0.5)),
        );
    }
    Ok(b.finish())
}

/// The tokens a band re-maps.
const BAND_TOKENS: &[&str] = &[
    "color.surface.page",
    "color.surface.raised",
    "color.text.default",
    "color.text.muted",
    "color.text.brand",
    "color.accent.default",
    "color.accent.on-accent",
    "color.accent.edge",
    "color.border.default",
    "color.border.strong",
    "color.state.danger",
    "color.focus.ring",
];

#[allow(clippy::too_many_arguments)]
fn band_tokens(
    input: &Input,
    hue: &Hue,
    band: Band,
    mode: Mode,
    page: Rgb,
    raised: Rgb,
    brand_start: Option<Oklch>,
) -> Result<(ModeTokens, BTreeSet<&'static str>), Refusal> {
    let scope = format!("band {} {}", band.name(), mode.name());
    let field = if band == Band::Brand {
        "primary"
    } else {
        "accent"
    };
    scheme_tokens(input, hue, &scope, field, page, raised, &[], brand_start)
}

/// The twelve tokens of one scheme: a band, or a step of the site's
/// palette. `more` are further colours the scheme's surface shows (a
/// blend's lightest and darkest point); every token passes against them too.
#[allow(clippy::too_many_arguments)]
pub(super) fn scheme_tokens(
    input: &Input,
    hue: &Hue,
    scope: &str,
    field: &'static str,
    page: Rgb,
    raised: Rgb,
    more: &[Rgb],
    brand_start: Option<Oklch>,
) -> Result<(ModeTokens, BTreeSet<&'static str>), Refusal> {
    let mut b = Builder::new();
    b.set("color.surface.page", page);
    b.set("color.surface.raised", raised);
    let on: Vec<Rgb> = [raised].into_iter().chain(more.iter().copied()).collect();
    let text = text_on_fill(
        field,
        scope,
        "color.text.default",
        "color.surface.page",
        page,
        &on,
        hue.h,
    )?;
    b.set("color.text.default", text);
    let two: Vec<Rgb> = [page].into_iter().chain(on).collect();
    let (pl, tl) = (page.to_oklch().l, text.to_oklch().l);
    let lerp = |k: f64| hue.n(pl + (tl - pl) * k, 2.0);
    b.ensure_on("color.text.muted", lerp(0.7), &two, TEXT, text);
    match brand_start {
        Some(s) => b.ensure_on("color.text.brand", s, &two, TEXT, text),
        None => b.set("color.text.brand", text),
    };
    b.set("color.accent.default", input.accent);
    let on_accent = text_on_fill(
        "accent",
        scope,
        "color.accent.on-accent",
        "color.accent.default",
        input.accent,
        &[],
        hue.h,
    )?;
    b.set("color.accent.on-accent", on_accent);
    b.ensure_on("color.accent.edge", input.accent.to_oklch(), &two, UI, text);
    b.set("color.border.default", lerp(0.18).to_rgb());
    b.ensure_on("color.border.strong", lerp(0.45), &two, UI, text);
    let dark_page = !surfaces_are_light(&two);
    let danger = Oklch::new(if dark_page { 0.8 } else { 0.5 }, 0.17, 27.0);
    b.ensure_on("color.state.danger", danger, &two, TEXT, text);
    b.set("color.focus.ring", b.get("color.text.brand"));
    Ok(b.finish())
}

/// A card on a band: the band's surface moved a little away from the text
/// that reads on it, so the card never costs the text contrast.
pub(super) fn lift(c: Rgb, hue: f64) -> Rgb {
    let o = c.to_oklch();
    let text_is_light = text_on(&[c], hue).is_some_and(|t| t.luminance() > c.luminance());
    let d = if text_is_light { -0.04 } else { 0.04 };
    o.with_l((o.l + d).clamp(0.0, 1.0)).to_rgb()
}

pub(super) fn checks(scope: &str, t: &ModeTokens, adjusted: &BTreeSet<&'static str>) -> Vec<Check> {
    PAIRS
        .iter()
        .filter_map(|(text, surface, min)| {
            let (a, b) = (t.colors.get(text)?, t.colors.get(surface)?);
            Some(Check {
                scope: scope.to_owned(),
                text,
                surface,
                ratio: contrast(*a, *b),
                min: *min,
                adjusted: adjusted.contains(text),
            })
        })
        .collect()
}

fn v1(input: &Input) -> Result<Derived, Refusal> {
    let hue = hue(input);
    let p = hue.p;
    let mut out = Derived {
        derivation_version: 1,
        modes: BTreeMap::new(),
        bands: BTreeMap::new(),
        statics: Scales::of(input).statics(),
        checks: vec![],
    };
    for mode in Mode::ALL {
        let light = mode == Mode::Light;
        let (tokens, adjusted) = mode_tokens(input, &hue, mode)?;
        out.checks.extend(checks(mode.name(), &tokens, &adjusted));
        for band in Band::ALL {
            let scope = format!("band {} {}", band.name(), mode.name());
            let (bt, adj) = match band {
                Band::Light => {
                    let mut t = ModeTokens::default();
                    for name in BAND_TOKENS {
                        t.colors.insert(name, tokens.colors[name]);
                    }
                    let adj = adjusted
                        .iter()
                        .copied()
                        .filter(|n| BAND_TOKENS.contains(n))
                        .collect();
                    (t, adj)
                }
                Band::Muted => {
                    let (page, raised) = if light {
                        (hue.t(0.95, 0.2, 0.025).to_rgb(), Rgb::WHITE)
                    } else {
                        (
                            hue.t(0.23, 0.25, 0.03).to_rgb(),
                            hue.t(0.27, 0.25, 0.03).to_rgb(),
                        )
                    };
                    let brand = if light { p } else { hue.t(0.8, 1.0, 0.12) };
                    band_tokens(input, &hue, band, mode, page, raised, Some(brand))?
                }
                Band::Brand => {
                    // The owner's exact primary, in both modes.
                    let page = input.primary;
                    band_tokens(input, &hue, band, mode, page, lift(page, hue.h), None)?
                }
                Band::Inverse => {
                    let page = if light {
                        hue.t(0.22, 0.5, 0.05).to_rgb()
                    } else {
                        hue.t(0.94, 0.2, 0.02).to_rgb()
                    };
                    let brand = if light {
                        hue.t(0.82, 1.0, 0.12)
                    } else {
                        hue.t(0.42, 1.0, 0.16)
                    };
                    band_tokens(
                        input,
                        &hue,
                        band,
                        mode,
                        page,
                        lift(page, hue.h),
                        Some(brand),
                    )?
                }
            };
            out.checks.extend(checks(&scope, &bt, &adj));
            out.bands.insert((band, mode), bt);
        }
        out.modes.insert(mode, tokens);
    }
    Ok(out)
}

// ---------------------------------------------------------------- output

/// `color.text.default` → `--color-text-default`.
pub fn css_name(token: &str) -> String {
    format!("--{}", token.replace('.', "-"))
}

fn decls(out: &mut String, t: &ModeTokens) {
    for (k, v) in &t.colors {
        out.push_str(&format!("{}:{v};", css_name(k)));
    }
    for (k, v) in &t.extra {
        out.push_str(&format!("{}:{v};", css_name(k)));
    }
}

impl Derived {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(Check::pass)
    }

    /// The site's CSS custom properties: light by default, dark under
    /// `prefers-color-scheme: dark` unless `[data-color-mode='light']`, and
    /// either forced by `[data-color-mode]` on `<html>`. Bands re-map the
    /// semantic variables under `[data-band='<name>']`. Motion drops to none
    /// under `prefers-reduced-motion`.
    pub fn css(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "/* Rangnameh derivation v{} */\n:root{{color-scheme:light;",
            self.derivation_version
        ));
        for (k, v) in &self.statics {
            out.push_str(&format!("{}:{v};", css_name(k)));
        }
        decls(&mut out, &self.modes[&Mode::Light]);
        out.push_str("}\n");
        for band in Band::ALL {
            out.push_str(&format!("[data-band='{}']{{", band.name()));
            decls(&mut out, &self.bands[&(band, Mode::Light)]);
            out.push_str("}\n");
        }
        let mut dark = String::from("{color-scheme:dark;");
        decls(&mut dark, &self.modes[&Mode::Dark]);
        dark.push('}');
        let dark_bands: Vec<(Band, String)> = Band::ALL
            .iter()
            .map(|band| {
                let mut s = String::from("{");
                decls(&mut s, &self.bands[&(*band, Mode::Dark)]);
                s.push('}');
                (*band, s)
            })
            .collect();
        out.push_str("@media (prefers-color-scheme: dark){\n");
        out.push_str(&format!(":root:not([data-color-mode='light']){dark}\n"));
        for (band, s) in &dark_bands {
            out.push_str(&format!(
                ":root:not([data-color-mode='light']) [data-band='{}']{s}\n",
                band.name()
            ));
        }
        out.push_str("}\n");
        out.push_str(&format!(":root[data-color-mode='dark']{dark}\n"));
        for (band, s) in &dark_bands {
            out.push_str(&format!(
                ":root[data-color-mode='dark'] [data-band='{}']{s}\n",
                band.name()
            ));
        }
        out.push_str(
            "@media (prefers-reduced-motion: reduce){:root{--motion-fast:0ms;--motion-base:0ms;--motion-distance:0px;}}\n",
        );
        out
    }

    /// The tokens and verdict as JSON, for the dashboard's live verdict.
    pub fn to_json(&self) -> Value {
        let tokens = |t: &ModeTokens| {
            let mut m = Map::new();
            for (k, v) in &t.colors {
                m.insert((*k).to_owned(), json!(v.to_string()));
            }
            for (k, v) in &t.extra {
                m.insert((*k).to_owned(), json!(v));
            }
            Value::Object(m)
        };
        let mut modes = Map::new();
        for (m, t) in &self.modes {
            modes.insert(m.name().to_owned(), tokens(t));
        }
        let mut bands = Map::new();
        for band in Band::ALL {
            let mut per = Map::new();
            for mode in Mode::ALL {
                per.insert(mode.name().to_owned(), tokens(&self.bands[&(band, mode)]));
            }
            bands.insert(band.name().to_owned(), Value::Object(per));
        }
        let checks: Vec<Value> = self
            .checks
            .iter()
            .map(|c| {
                json!({
                    "scope": c.scope,
                    "text": c.text,
                    "surface": c.surface,
                    "ratio": shown(c.ratio),
                    "min": c.min,
                    "pass": c.pass(),
                    "adjusted": c.adjusted,
                })
            })
            .collect();
        json!({
            "derivation_version": self.derivation_version,
            "modes": modes,
            "bands": bands,
            "statics": self.statics,
            "verdict": {
                "pass": self.all_pass(),
                "adjusted": self.checks.iter().filter(|c| c.adjusted).count(),
                "checks": checks,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{PRESETS, Roundness, TypePair, presets::Preset};
    use super::*;

    fn input(p: &Preset) -> Input {
        Input::with_colors(p.primary, p.accent)
    }

    /// The CI contrast gate: every preset, every choice, both modes, every
    /// band, every pair.
    #[test]
    fn every_preset_passes_every_pair() {
        for p in PRESETS {
            for roundness in [Roundness::Sharp, Roundness::Soft, Roundness::Round] {
                let i = Input {
                    roundness,
                    ..input(p)
                };
                let d = derive(&i).unwrap_or_else(|e| panic!("{}: {e}", p.id));
                for c in &d.checks {
                    assert!(
                        c.pass(),
                        "{} {}: {} on {} = {:.2} < {}",
                        p.id,
                        c.scope,
                        c.text,
                        c.surface,
                        c.ratio,
                        c.min
                    );
                }
                // 31 mode pairs minus none, ×2 modes, plus bands.
                assert!(d.checks.len() > 100, "{}", d.checks.len());
            }
        }
    }

    /// The colours of [`PAIRS`] that a band (and a palette step, which has
    /// the same set) does not re-map, and why. With [`BAND_TOKENS`] this is
    /// the whole smaller set: a colour is in one of the two or the test below
    /// is red. Inside a band these keep the page mode's value, and no pair
    /// measures them against the band's own colours.
    const BAND_LEAVES_OUT: &[(&str, &str)] = &[
        (
            "color.surface.sunken",
            "a band has a ground and a card only",
        ),
        ("color.surface.hover", "a band has a ground and a card only"),
        (
            "color.surface.selected",
            "a band has a ground and a card only",
        ),
        (
            "color.surface.inverse",
            "the inverse scheme is a band itself",
        ),
        (
            "color.text.on-inverse",
            "the inverse scheme is a band itself",
        ),
        (
            "color.state.success",
            "a band re-maps only the form's error state",
        ),
        (
            "color.state.warning",
            "a band re-maps only the form's error state",
        ),
        (
            "color.state.info",
            "a band re-maps only the form's error state",
        ),
        (
            "color.text.on-state",
            "a band re-maps only the form's error state",
        ),
    ];

    /// [`checks`] skips a pair whose colour a scheme lacks, so a colour that
    /// went missing would turn nothing red. This names what each scheme must
    /// hold, and that every pair of those colours is measured.
    #[test]
    fn no_scheme_loses_a_colour_of_a_pair() {
        use super::super::palette::{self, Surface};
        use super::super::scale::Tone;

        let named: BTreeSet<&str> = PAIRS.iter().flat_map(|(t, s, _)| [*t, *s]).collect();
        let left_out: BTreeSet<&str> = BAND_LEAVES_OUT.iter().map(|(n, _)| *n).collect();
        assert!(
            left_out.is_subset(&named),
            "BAND_LEAVES_OUT names a colour of no pair"
        );
        let smaller: BTreeSet<&str> = named.difference(&left_out).copied().collect();
        let remapped: BTreeSet<&str> = BAND_TOKENS
            .iter()
            .copied()
            .filter(|n| named.contains(n))
            .collect();
        assert_eq!(
            remapped, smaller,
            "BAND_TOKENS and BAND_LEAVES_OUT do not add up to PAIRS"
        );

        let holds = |scope: &str, t: &ModeTokens, must: &BTreeSet<&str>, got: &[Check]| {
            let missing: Vec<&&str> = must
                .iter()
                .filter(|n| !t.colors.contains_key(**n))
                .collect();
            assert!(missing.is_empty(), "{scope} lacks {missing:?}");
            let pairs = PAIRS
                .iter()
                .filter(|(t, s, _)| must.contains(t) && must.contains(s))
                .count();
            let measured = got.iter().filter(|c| c.scope == scope).count();
            assert_eq!(measured, pairs, "{scope}: pairs measured");
        };
        for p in PRESETS {
            let i = input(p);
            let d = derive(&i).unwrap_or_else(|e| panic!("{}: {e}", p.id));
            for mode in Mode::ALL {
                holds(mode.name(), &d.modes[&mode], &named, &d.checks);
                for band in Band::ALL {
                    let scope = format!("band {} {}", band.name(), mode.name());
                    holds(&scope, &d.bands[&(band, mode)], &smaller, &d.checks);
                }
            }
            for tone in Tone::ALL {
                let step = Surface::Tone(tone);
                // A default tone of some preset may be refused: not this test's.
                if let Ok(Some(s)) = palette::scheme(&i, step) {
                    holds(step.name(), &s.tokens, &smaller, &s.checks);
                }
            }
        }
    }

    /// Every pair of the cube's corners and a coarse sweep derive and pass:
    /// adjustment, not refusal, is the normal path.
    #[test]
    fn a_colour_sweep_derives_and_passes() {
        let steps = [0u8, 51, 102, 153, 204, 255];
        let mut colours = vec![];
        for r in steps {
            for g in steps {
                for b in steps {
                    colours.push(Rgb(r, g, b));
                }
            }
        }
        for (i, p) in colours.iter().enumerate().step_by(2) {
            let a = colours[(i * 31 + 5) % colours.len()];
            let d = derive(&Input::with_colors(*p, a)).unwrap_or_else(|e| panic!("{p} {a}: {e}"));
            assert!(
                d.all_pass(),
                "{p} {a}: {:?}",
                d.checks.iter().find(|c| !c.pass())
            );
        }
    }

    #[test]
    fn exact_brand_fills_are_kept() {
        let p = &PRESETS[0];
        let d = derive(&input(p)).unwrap();
        let light = &d.modes[&Mode::Light].colors;
        assert_eq!(light["color.surface.inverse"], p.primary);
        assert_eq!(light["color.accent.default"], p.accent);
        assert_eq!(
            d.modes[&Mode::Dark].colors["color.accent.default"],
            p.accent
        );
        for mode in Mode::ALL {
            assert_eq!(
                d.bands[&(Band::Brand, mode)].colors["color.surface.page"],
                p.primary
            );
        }
    }

    #[test]
    fn text_on_accent_is_derived_not_white() {
        // A light accent gets dark text.
        let d = derive(&Input::with_colors(
            Rgb(0x1f, 0x3a, 0x5f),
            Rgb(0xf5, 0xd5, 0x47),
        ))
        .unwrap();
        let on = d.modes[&Mode::Light].colors["color.accent.on-accent"];
        assert!(on.luminance() < 0.1, "{on}");
        // Its edge is darkened to show the button against a light page.
        let edge = d.modes[&Mode::Light].colors["color.accent.edge"];
        assert_ne!(edge, Rgb(0xf5, 0xd5, 0x47));
        assert!(d.checks.iter().any(|c| c.adjusted));
    }

    #[test]
    fn a_light_primary_gets_a_darker_text_shade() {
        let pale = Rgb(0xa8, 0xd8, 0xea);
        let d = derive(&Input::with_colors(pale, Rgb(0xc8, 0x55, 0x3d))).unwrap();
        let brand = d.modes[&Mode::Light].colors["color.text.brand"];
        assert_ne!(brand, pale);
        assert!(contrast(brand, Rgb::WHITE) >= 4.5);
        // Same hue family.
        assert!((brand.to_oklch().h - pale.to_oklch().h).abs() < 15.0);
    }

    #[test]
    fn refusal_names_pair_ratio_and_a_passing_colour() {
        // No sRGB colour fails both black and white at 4.5:1, so a refusal
        // needs two fills that want opposite text: a mid grey next to
        // itself lifted can still be served, but a fill set spanning both
        // polarities cannot.
        let r = text_on_fill(
            "primary",
            "test",
            "color.text.default",
            "color.surface.page",
            Rgb::WHITE,
            &[Rgb::BLACK],
            0.0,
        )
        .unwrap_err();
        assert_eq!(r.field, "primary");
        assert!(r.ratio < 4.5);
        let msg = r.to_string();
        assert!(msg.contains("color.text.default"), "{msg}");
        assert!(msg.contains("color.surface.page"), "{msg}");
        assert!(msg.contains('#'), "{msg}");
    }

    #[test]
    fn unknown_version_is_an_error() {
        let mut i = input(&PRESETS[0]);
        i.version = 99;
        assert_eq!(derive(&i), Err(DeriveError::UnknownVersion(99)));
    }

    #[test]
    fn derivation_v1_is_stable() {
        // Pinned outputs: a change here changes published sites (bump the
        // version instead).
        let d = derive(&input(&PRESETS[0])).unwrap();
        let l = &d.modes[&Mode::Light].colors;
        let snapshot: Vec<String> = [
            "color.surface.page",
            "color.text.default",
            "color.text.brand",
            "color.text.on-inverse",
            "color.accent.on-accent",
        ]
        .iter()
        .map(|n| format!("{n}={}", l[n]))
        .collect();
        insta_like(&snapshot.join(" "));
    }

    fn insta_like(got: &str) {
        let want = include_str!("v1_snapshot.txt").trim();
        assert_eq!(got, want, "derivation v1 output changed");
    }

    #[test]
    fn css_has_both_modes_bands_and_reduced_motion() {
        let css = derive(&input(&PRESETS[0])).unwrap().css();
        for needle in [
            ":root{color-scheme:light;",
            "@media (prefers-color-scheme: dark)",
            ":root:not([data-color-mode='light'])",
            ":root[data-color-mode='dark']{color-scheme:dark;",
            "[data-band='brand']",
            ":root[data-color-mode='dark'] [data-band='inverse']",
            "prefers-reduced-motion: reduce",
            "--color-accent-on-accent:",
            "--radius-control:0.5rem;",
            "--font-heading-weight:800;",
        ] {
            assert!(css.contains(needle), "{needle}");
        }
        assert!(!css.contains("</"), "no tag-breaking text in CSS");
    }

    #[test]
    fn each_type_pair_names_its_faces() {
        for (pair, body, heading, weight) in [
            (TypePair::Markazi, "Markazi Text", "Markazi Text", "700"),
            (TypePair::Estedad, "Estedad", "Estedad", "800"),
            (TypePair::LalezarVazirmatn, "Vazirmatn", "Lalezar", "400"),
        ] {
            let i = Input {
                type_pair: pair,
                ..input(&PRESETS[0])
            };
            let css = derive(&i).unwrap().css();
            assert!(css.contains(&format!("--font-body:'{body}',")), "{pair:?}");
            assert!(css.contains(&format!("--font-heading:'{heading}',")));
            assert!(css.contains(&format!("--font-heading-weight:{weight};")));
            // Every stack falls back to the vendored Vazirmatn, never a foreign font.
            assert!(css.contains("'Vazirmatn'"), "{pair:?}");
        }
    }
}
