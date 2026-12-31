//! The site's palette (#670 package 1, ADR 0670): six colours and three
//! blends a section or a box may be painted with, and the page's ground.
//! A page names a step (`tone-3`, `blend-1`), never a colour; the colours
//! are the site's, set once in the theme. A tone or a blend is a scheme of
//! the same twelve tokens a band has, built by the band's own code, so text
//! on it is derived and checked the same way.

use super::derive::{self, Band, Check, ModeTokens, Refusal};
use super::scale::{self, Blend, Stop, Tone};
use super::{Input, Oklch, Rgb, contrast};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// What a section or a box is painted with: one of the four bands the
/// theme derives, or a step of the site's palette. Stored as its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Surface {
    Band(Band),
    Tone(Tone),
    Blend(Blend),
}

impl Surface {
    pub fn name(self) -> &'static str {
        match self {
            Surface::Band(b) => b.name(),
            Surface::Tone(t) => t.name(),
            Surface::Blend(b) => b.name(),
        }
    }

    /// Every surface, in form order: the bands, the tones, the blends.
    pub fn all() -> Vec<Surface> {
        let bands = Band::ALL.into_iter().map(Surface::Band);
        let tones = Tone::ALL.into_iter().map(Surface::Tone);
        bands
            .chain(tones)
            .chain(Blend::ALL.into_iter().map(Surface::Blend))
            .collect()
    }

    /// Whether this is a step of the site's palette, not a derived band.
    pub fn is_palette(self) -> bool {
        !matches!(self, Surface::Band(_))
    }
}

const LABELS: [&str; 13] = [
    "روشن",
    "ملایم",
    "رنگ برند",
    "معکوس",
    "رنگ ۱",
    "رنگ ۲",
    "رنگ ۳",
    "رنگ ۴",
    "رنگ ۵",
    "رنگ ۶",
    "آمیزهٔ ۱",
    "آمیزهٔ ۲",
    "آمیزهٔ ۳",
];

/// One flat `enum` with one label each, so the editor's select stays a select.
impl JsonSchema for Surface {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Surface".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let names: Vec<&str> = Surface::all().into_iter().map(Surface::name).collect();
        schemars::json_schema!({"type": "string", "enum": names, "x-labels": LABELS})
    }
}

/// A blend's two stops, each a colour the site already has. Without `to`
/// it runs to a shade of `from`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stops {
    pub from: Stop,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Stop>,
}

/// The site's own palette values, as the theme stores them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// The page's ground in light mode: `#RRGGBB` within the paper range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ground: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tones: BTreeMap<Tone, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blends: BTreeMap<Blend, Stops>,
}

impl Palette {
    pub fn is_empty(&self) -> bool {
        *self == Palette::default()
    }
}

/// The theme form's palette group, built from the step lists.
pub fn schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let colour = |label: &str| {
        json!({"type": ["string", "null"], "pattern": "^#[0-9A-Fa-f]{6}$",
        "x-label": label, "x-widget": "color"})
    };
    let group = |label: &str, order: Vec<&str>, props: Map<String, Value>| {
        json!({"type": "object",
        "additionalProperties": false, "x-label": label, "x-order": order, "properties": props})
    };
    let stops = serde_json::to_value(schemars::schema_for!(Stop)).expect("schema");
    let stop = |label: &str| {
        let mut s = json!({"type": ["string", "null"], "enum": stops["enum"],
            "x-labels": stops["x-labels"], "x-label": label});
        for (key, last) in [("enum", Value::Null), ("x-labels", json!("هیچ"))] {
            s[key].as_array_mut().expect("a list").push(last);
        }
        s
    };
    let label = |s: Surface| LABELS[Surface::all().iter().position(|x| *x == s).unwrap_or(0)];
    let tones = Tone::ALL.map(|t| (t.name().to_owned(), colour(label(Surface::Tone(t)))));
    let blends = Blend::ALL.map(|b| {
        let ends = [
            ("from".to_owned(), stop("از")),
            ("to".to_owned(), stop("تا")),
        ];
        let g = group(
            label(Surface::Blend(b)),
            vec!["from", "to"],
            ends.into_iter().collect(),
        );
        (b.name().to_owned(), g)
    });
    let names = |all: &[&'static str]| all.to_vec();
    let props = [
        ("ground".to_owned(), colour("زمینهٔ صفحه")),
        (
            "tones".to_owned(),
            group(
                "رنگ‌های سایت",
                names(&Tone::ALL.map(Tone::name)),
                tones.into_iter().collect(),
            ),
        ),
        (
            "blends".to_owned(),
            group(
                "آمیزه‌ها",
                names(&Blend::ALL.map(Blend::name)),
                blends.into_iter().collect(),
            ),
        ),
    ];
    let order = vec!["ground", "tones", "blends"];
    let s = group("رنگ‌های بیشتر", order, props.into_iter().collect());
    serde_json::from_value(s).expect("a schema")
}

/// A tone's colour: the site's, or the platform default from the site's own
/// brand (hues a fixed turn apart, starting at the accent's hue), so a page
/// that names a tone still renders after the owner changes brand colours.
pub fn tone(input: &Input, t: Tone) -> Rgb {
    let own = input.palette.tones.get(&t).and_then(|c| Rgb::parse(c));
    own.unwrap_or_else(|| {
        let d = &scale::data().palette;
        let i = Tone::ALL.iter().position(|x| *x == t).unwrap_or(0) as f64;
        let hue = (input.accent.to_oklch().h + d.tone_turn * i).rem_euclid(360.0);
        Oklch::new(d.tone_lightness, d.tone_chroma, hue).to_rgb()
    })
}

fn stop(input: &Input, s: Stop) -> Rgb {
    match s {
        Stop::Primary => input.primary,
        Stop::Accent => input.accent,
        s => Tone::ALL
            .into_iter()
            .find(|t| t.name() == s.name())
            .map_or(input.primary, |t| tone(input, t)),
    }
}

/// The site's ground when it is inside the paper range (light, hardly
/// tinted), where cards, tints and state colours keep their meaning.
pub fn ground(input: &Input) -> Option<Rgb> {
    let c = Rgb::parse(input.palette.ground.as_deref()?)?;
    (nearest_ground(c) == c).then_some(c)
}

/// The colour of the paper range nearest to `c` (`c` itself when inside).
pub fn nearest_ground(c: Rgb) -> Rgb {
    let (d, o) = (&scale::data().palette, c.to_oklch());
    if o.l >= d.ground_min_lightness && o.c <= d.ground_max_chroma {
        return c;
    }
    // A little inside the range, so the rounded colour is inside too.
    let l = o.l.max(d.ground_min_lightness + 0.005);
    o.with_l(l)
        .with_c(o.c.min(d.ground_max_chroma - 0.002))
        .to_rgb()
}

/// The lightest and the darkest colour a browser draws along a blend. Stops
/// are written as hex colours, so they are mixed channel by channel in sRGB
/// and rounded: every rounded colour on the way is looked at, once.
fn extremes(a: Rgb, b: Rgb) -> (Rgb, Rgb) {
    let ch = [(a.0, b.0), (a.1, b.1), (a.2, b.2)].map(|(x, y)| (f64::from(x), f64::from(y)));
    let mut cuts = vec![0.0, 1.0];
    for (x, y) in ch.into_iter().filter(|(x, y)| x != y) {
        let at = (0..255).map(|n| (f64::from(n) + 0.5 - x) / (y - x));
        cuts.extend(at.filter(|t| *t > 0.0 && *t < 1.0));
    }
    cuts.sort_by(f64::total_cmp);
    let mix = |t: f64| {
        let m = |(x, y): (f64, f64)| (x + (y - x) * t).round() as u8;
        Rgb(m(ch[0]), m(ch[1]), m(ch[2]))
    };
    let on_the_way = cuts.windows(2).map(|w| mix((w[0] + w[1]) / 2.0));
    let all: Vec<Rgb> = on_the_way.chain([a, b]).collect();
    let by = |x: &&Rgb, y: &&Rgb| x.luminance().total_cmp(&y.luminance());
    (
        *all.iter().max_by(by).unwrap_or(&a),
        *all.iter().min_by(by).unwrap_or(&a),
    )
}

/// A blend's two colours: its stops, or `from` and a shade of it (the same
/// hue and chroma, lighter under dark text, darker under light text).
fn ends(input: &Input, s: Stops, hue: f64) -> (Rgb, Rgb) {
    let from = stop(input, s.from);
    let to = s.to.map(|t| stop(input, t)).unwrap_or_else(|| {
        let o = from.to_oklch();
        let dark_text =
            derive::text_on(&[from], hue).is_some_and(|t| t.luminance() < from.luminance());
        let d = scale::data().palette.shade * if dark_text { 1.0 } else { -1.0 };
        o.with_l((o.l + d).clamp(0.0, 1.0)).to_rgb()
    });
    (from, to)
}

/// What large text needs against its ground (WCAG, 3 to 1).
const LARGE_TEXT: f64 = 3.0;

/// The two colours letters filled with blend `b` are drawn between, when
/// they read on `surface` at every point of the blend: each of the lightest
/// and the darkest colour along it reads at 3 to 1, and both lie on the same
/// side of the surface (a blend that crosses the surface's own lightness
/// would pass at its ends and vanish in the middle). `None` for a blend the
/// site did not set or one that fails; the page then draws solid text.
pub fn text_fill(input: &Input, b: Blend, surface: Rgb) -> Option<(Rgb, Rgb)> {
    let stops = *input.palette.blends.get(&b)?;
    let (from, to) = ends(input, stops, derive::hue(input).h);
    let (light, dark) = extremes(from, to);
    let above = |c: Rgb| c.luminance() > surface.luminance();
    let reads = |c: Rgb| contrast(c, surface) >= LARGE_TEXT;
    (above(light) == above(dark) && reads(light) && reads(dark)).then_some((from, to))
}

/// A palette step's scheme: the twelve tokens, the pairs measured, and for
/// a blend its two colours. The same in light and dark mode: a site's
/// colour is the site's.
#[derive(Debug, Clone, PartialEq)]
pub struct Scheme {
    pub tokens: ModeTokens,
    pub blend: Option<(Rgb, Rgb)>,
    pub checks: Vec<Check>,
}

/// The pointer of the theme field a palette step is set by.
fn field(s: Surface) -> &'static str {
    const TONES: [&str; 6] = [
        "palette/tones/tone-1",
        "palette/tones/tone-2",
        "palette/tones/tone-3",
        "palette/tones/tone-4",
        "palette/tones/tone-5",
        "palette/tones/tone-6",
    ];
    const BLENDS: [&str; 3] = [
        "palette/blends/blend-1/from",
        "palette/blends/blend-2/from",
        "palette/blends/blend-3/from",
    ];
    match s {
        Surface::Tone(t) => TONES[Tone::ALL.iter().position(|x| *x == t).unwrap_or(0)],
        Surface::Blend(b) => BLENDS[Blend::ALL.iter().position(|x| *x == b).unwrap_or(0)],
        Surface::Band(_) => "primary",
    }
}

/// The scheme of a palette step; `None` for a band (the derivation's own)
/// and for a blend the site did not set. Refused when no text colour reads
/// on the whole surface, naming the pair and the ratio.
pub fn scheme(input: &Input, s: Surface) -> Result<Option<Scheme>, Refusal> {
    let hue = derive::hue(input);
    let (page, blend) = match s {
        Surface::Band(_) => return Ok(None),
        Surface::Tone(t) => (tone(input, t), None),
        Surface::Blend(b) => match input.palette.blends.get(&b) {
            Some(stops) => {
                let e = ends(input, *stops, hue.h);
                (e.0, Some(e))
            }
            None => return Ok(None),
        },
    };
    let more = blend.map(|(a, b)| extremes(a, b));
    let more: Vec<Rgb> = more.into_iter().flat_map(|(l, d)| [l, d]).collect();
    let scope = match blend {
        Some((a, b)) => format!("{} {a} {b}", s.name()),
        None => s.name().to_owned(),
    };
    let raised = derive::lift(page, hue.h);
    let (tokens, adjusted) =
        derive::scheme_tokens(input, &hue, &scope, field(s), page, raised, &more, None)?;
    let checks = derive::checks(&scope, &tokens, &adjusted);
    Ok(Some(Scheme {
        tokens,
        blend,
        checks,
    }))
}

/// What a theme's palette holds that cannot be drawn, as (pointer, code,
/// message): a ground outside the paper range (`palette.ground`, naming the
/// nearest accepted colour) and a tone or a blend no text reads on
/// (`contrast`, naming the pair and the ratio).
pub fn problems(input: &Input) -> Vec<(String, String, String)> {
    let mut out = vec![];
    let p = &input.palette;
    if let Some(c) = p.ground.as_deref().and_then(Rgb::parse)
        && nearest_ground(c) != c
    {
        let why = format!(
            "زمینهٔ صفحه باید روشن و کم‌رنگ باشد؛ نزدیک‌ترین رنگ قابل‌قبول {}",
            nearest_ground(c)
        );
        out.push((
            "/palette/ground".to_owned(),
            "palette.ground".to_owned(),
            why,
        ));
    }
    let tones = p.tones.keys().map(|t| Surface::Tone(*t));
    for s in tones.chain(p.blends.keys().map(|b| Surface::Blend(*b))) {
        if let Err(r) = scheme(input, s) {
            let why = match s {
                Surface::Blend(_) => format!(
                    "این آمیزه خوانا نمی‌شود: هیچ رنگ نوشته‌ای روی سراسر آن ({}) خوانا نیست؛ بهترین نسبت {:.2} است و دست‌کم {:.1} لازم است",
                    r.scope,
                    super::shown_ratio(r.ratio),
                    r.min
                ),
                _ => r.to_string(),
            };
            // A blend's refusal is its own code, on its first stop: a field
            // the form draws, so the owner sees which blend it is.
            let code = match s {
                Surface::Blend(_) => "palette.blend",
                _ => "contrast",
            };
            out.push((format!("/{}", r.field), code.to_owned(), why));
        }
    }
    out
}
