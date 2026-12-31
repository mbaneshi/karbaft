//! Scale: the design values a site is drawn with, as named steps (map
//! primitive 4, ADR 0035). Derivation v1's values and presets are data
//! (`design/tokens/site-scales.json`); the looks are data
//! (`design/tokens/looks.json`). A changed default is a new derivation
//! version, never an edit of "v1".

use super::{Input, TypePair};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// A CSS value as the data writes it, kept verbatim so output stays
/// byte-identical. Refused: empty, over 64 bytes, any of `; { } < > " \`,
/// the text `/*`, unbalanced parentheses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Css(String);

impl Css {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Css {
    type Error = String;
    fn try_from(s: String) -> Result<Css, String> {
        let depth = s.chars().try_fold(0i32, |d, c| match c {
            '(' => Some(d + 1),
            ')' => (d > 0).then(|| d - 1),
            _ => Some(d),
        });
        let bad = s.is_empty()
            || s.len() > 64
            || s.contains([';', '{', '}', '<', '>', '"', '\\'])
            || s.contains("/*")
            || depth != Some(0);
        if bad {
            Err(format!("not a safe CSS value: {s:?}"))
        } else {
            Ok(Css(s))
        }
    }
}

impl From<Css> for String {
    fn from(c: Css) -> String {
        c.0
    }
}

pub const SPACE_STEPS: [&str; 9] = ["0", "2xs", "xs", "s", "m", "l", "xl", "2xl", "3xl"];

/// A step name as a node's style names it: the name is vocabulary (code),
/// its value is the site's (data). No `///` on the variants (see
/// `theme/mod.rs`): the schema stays an `enum` with `x-labels`.
macro_rules! steps {
    ($(#[$m:meta])* $name:ident { $($v:ident = $id:literal),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[derive(Serialize, Deserialize, schemars::JsonSchema)]
        $(#[$m])*
        pub enum $name { $(#[serde(rename = $id)] $v),* }
        impl $name {
            pub fn name(self) -> &'static str {
                match self { $($name::$v => $id),* }
            }
        }
    };
}

steps!(
    #[schemars(extend("x-labels" = ["صفر", "بسیار بسیار کم", "بسیار کم", "کم", "معمولی",
        "زیاد", "بسیار زیاد", "بسیار بسیار زیاد", "بیشترین"]))]
    SpaceStep { Zero = "0", Xxs = "2xs", Xs = "xs", S = "s", M = "m", L = "l", Xl = "xl",
        Xxl = "2xl", Xxxl = "3xl" }
);
// `full` (gap G1, ADR 0670): the section runs from edge to edge of the
// screen; a box placed directly in it does too, everything else in it keeps
// the page's measure.
steps!(
    #[schemars(extend("x-labels" = ["باریک، برای خواندن", "تمام پهنا، لبه تا لبه"]))]
    WidthStep { Narrow = "narrow", Full = "full" }
);
steps!(
    #[schemars(extend("x-labels" = ["گوشی کوچک", "تبلت", "رایانه"]))]
    Screen { Small = "small", Tablet = "tablet", Desktop = "desktop" }
);
steps!(
    #[schemars(extend("x-labels" = ["زیر هم", "کنار هم"]))]
    Direction { Column = "column", Row = "row" }
);
steps!(
    #[schemars(extend("x-labels" = ["یک ستون", "دو ستون", "سه ستون", "چهار ستون", "پنج ستون", "شش ستون"]))]
    Columns { One = "1", Two = "2", Three = "3", Four = "4", Five = "5", Six = "6" }
);
steps!(
    #[schemars(extend("x-labels" = ["برابر", "ستون آغاز پهن‌تر", "ستون پایان پهن‌تر"]))]
    Tracks { Equal = "equal", StartWide = "start_wide", EndWide = "end_wide" }
);
steps!(
    #[schemars(extend("x-labels" = ["از آغاز", "وسط", "در پایان", "کشیده"]))]
    Align { Start = "start", Center = "center", End = "end", Stretch = "stretch" }
);
steps!(
    #[schemars(extend("x-labels" = ["به ترتیب نوشته‌شده", "برعکس"]))]
    Flow { Normal = "normal", Reverse = "reverse" }
);
// Where a piece stands in its parent (kind `place`). `span`: how many of the grid's columns its
// cell covers; wider than the grid has on that screen is limited to the columns at render, never
// refused. `span_rows`: how many rows. `stay`: whether it stays in view while its parent scrolls.
steps!(
    #[schemars(extend("x-labels" = ["یک ستون", "دو ستون", "سه ستون", "چهار ستون", "تمام ردیف"]))]
    Span { One = "1", Two = "2", Three = "3", Four = "4", Full = "full" }
);
steps!(
    #[schemars(extend("x-labels" = ["یک ردیف", "دو ردیف"]))]
    SpanRows { One = "1", Two = "2" }
);
steps!(
    #[schemars(extend("x-labels" = ["جابه‌جا شود", "در دید بماند"]))]
    Stay { Off = "off", On = "on" }
);
steps!(
    #[schemars(extend("x-labels" = ["از آغاز", "وسط", "در پایان", "با فاصلهٔ برابر"]))]
    Justify { Start = "start", Center = "center", End = "end", Between = "between" }
);
steps!(
    #[schemars(extend("x-labels" = ["بی‌گردی", "مانند دکمه", "مانند کارت", "کاملاً گرد"]))]
    RadiusStep { None = "none", Control = "control", Card = "card", Pill = "pill" }
);
steps!(
    #[schemars(extend("x-labels" = ["به اندازهٔ محتوا", "نیم صفحه", "سه‌چهارم صفحه", "تمام صفحه"]))]
    HeightStep { Auto = "auto", Half = "half", Tall = "tall", Screen = "screen" }
);
steps!(
    #[schemars(extend("x-labels" = ["ملایم", "پررنگ"]))]
    Scrim { Soft = "soft", Strong = "strong" }
);
steps!(
    #[schemars(extend("x-labels" = ["پیدا شدن", "بالا آمدن", "بزرگ شدن"]))]
    Enter { Fade = "fade", Rise = "rise", Zoom = "zoom" }
);
steps!(
    #[schemars(extend("x-labels" = ["برخاستن", "درخشش", "بزرگ‌شدن", "خط زیر پیوند",
        "نوار زیر پیوند"]))]
    Hover { Lift = "lift", Glow = "glow", Grow = "grow", Underline = "underline", Bar = "bar" }
);
// A page block: it moves a little slower than the page while it crosses the screen
// (instead of `enter`, not with it).
// Pure (words): may move to the small pure crate later.
steps!(
    #[schemars(extend("x-labels" = ["آهسته‌تر از صفحه"]))]
    Scroll { Drift = "drift" }
);
// A box's shadow: `none` also removes the one a look gives it.
steps!(
    #[schemars(extend("x-labels" = ["بدون سایه", "ملایم", "عمیق", "سخت"]))]
    Shadow { None = "none", Soft = "soft", Deep = "deep", Hard = "hard" }
);
// How a painted block is filled; absent is `solid`. A word can be added later,
// not taken away.
steps!(
    #[schemars(extend("x-labels" = ["پر", "دورخط"]))]
    Fill { Solid = "solid", Outline = "outline" }
);
// A container: its blocks that carry `enter` come in one after another.
steps!(
    #[schemars(extend("x-labels" = ["تند", "آرام"]))]
    Sequence { Quick = "quick", Calm = "calm" }
);
// A text node's size (#670 package 1): the type steps, and `2xl` between
// `xl` and `display`.
steps!(
    #[schemars(extend("x-labels" = ["نوشتهٔ کوچک", "نوشتهٔ معمولی", "نوشتهٔ درشت", "عنوان میانی",
        "عنوان بزرگ", "بزرگ‌ترین عنوان"]))]
    SizeStep { Sm = "sm", Md = "md", Lg = "lg", Xl = "xl", Xxl = "2xl", Display = "display" }
);
// The site's palette (#670 package 1): six colours and three blends a
// section or a box may be painted with, named in a neutral order. Their
// labels are `palette::Surface`'s.
steps!(Tone { T1 = "tone-1", T2 = "tone-2", T3 = "tone-3", T4 = "tone-4", T5 = "tone-5",
    T6 = "tone-6" });
steps!(Blend { B1 = "blend-1", B2 = "blend-2", B3 = "blend-3" });
// What a blend's stop may name: a colour the site already has.
steps!(
    #[schemars(extend("x-labels" = ["رنگ اصلی", "رنگ تأکید", "رنگ ۱", "رنگ ۲", "رنگ ۳", "رنگ ۴",
        "رنگ ۵", "رنگ ۶"]))]
    Stop { Primary = "primary", Accent = "accent", T1 = "tone-1", T2 = "tone-2", T3 = "tone-3",
        T4 = "tone-4", T5 = "tone-5", T6 = "tone-6" }
);
impl Tone {
    pub const ALL: [Tone; 6] = [Tone::T1, Tone::T2, Tone::T3, Tone::T4, Tone::T5, Tone::T6];
}
impl Blend {
    pub const ALL: [Blend; 3] = [Blend::B1, Blend::B2, Blend::B3];
}
// A line joining a container's blocks.
steps!(
    #[schemars(extend("x-labels" = ["خط", "خط‌چین"]))]
    Connector { Line = "line", Dashed = "dashed" }
);

/// A style value that may change by screen: one step, or the step on phones
/// (`base`) and from the site's `tablet` and `desktop` screens up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(
    untagged,
    deny_unknown_fields,
    bound(deserialize = "T: Deserialize<'de>")
)]
#[schemars(rename = "Responsive_{T}")]
pub enum Responsive<T> {
    One(T),
    By {
        base: T,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tablet: Option<T>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        desktop: Option<T>,
    },
}

impl<T: Copy> Responsive<T> {
    /// (screen, step): ("", base), then ("tablet", t), ("desktop", d) when set.
    pub fn per_screen(&self) -> Vec<(&'static str, T)> {
        match *self {
            Responsive::One(t) => vec![("", t)],
            Responsive::By {
                base,
                tablet,
                desktop,
            } => [("", Some(base)), ("tablet", tablet), ("desktop", desktop)]
                .into_iter()
                .filter_map(|(s, v)| v.map(|v| (s, v)))
                .collect(),
        }
    }
}

/// The tokens a look may set, in the order its rule writes them.
pub const LOOK_TOKENS: [&str; 3] = ["radius.card", "radius.control", "font.heading-weight"];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Radius {
    pub control: Css,
    pub card: Css,
    pub pill: Css,
}

/// A roundness row: the control and card radius.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Corners {
    pub control: Css,
    pub card: Css,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TypeScale {
    #[serde(flatten)]
    pub steps: TypeSteps,
    /// The body face's stack.
    pub body: Css,
    /// The heading face's stack.
    pub heading: Css,
    pub heading_weight: Css,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Width {
    pub narrow: Css,
    pub page: Css,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screens {
    pub small: Css,
    pub tablet: Css,
    pub desktop: Css,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotionValues {
    pub fast: Css,
    pub base: Css,
    pub distance: Css,
}

/// A vendored face (`themes/default/static/FONTS.md`); `system` has no file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Face {
    #[serde(default)]
    pub id: String,
    /// Persian, for the heading and body face choice.
    pub label: String,
    pub family: Option<String>,
    pub file: Option<String>,
    pub weight: Option<String>,
    pub size_adjust: Option<String>,
    pub stack: Css,
}

/// A type pair's row: the faces it uses, its heading weight, the faces it preloads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pair {
    pub heading: String,
    pub body: String,
    pub weight: Css,
    pub preload: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypeSteps {
    pub sm: Css,
    pub md: Css,
    pub lg: Css,
    pub xl: Css,
    #[serde(rename = "2xl")]
    pub xxl: Css,
    pub display: Css,
}

/// The platform's numbers for the palette (`v1.palette`): a default tone's
/// lightness, chroma and turn of hue; how far a blend's shade is from its
/// stop; the paper range a page ground must be in.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaletteData {
    pub tone_lightness: f64,
    pub tone_chroma: f64,
    pub tone_turn: f64,
    pub shade: f64,
    pub ground_min_lightness: f64,
    pub ground_max_chroma: f64,
}

/// `site-scales.json`'s "v1": the steps and the rows each choice selects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Data {
    pub space: BTreeMap<String, Css>,
    pub density: BTreeMap<String, BTreeMap<String, String>>,
    pub roundness: BTreeMap<String, Corners>,
    pub radius_pill: Css,
    #[serde(rename = "type")]
    pub type_: TypeSteps,
    pub faces: BTreeMap<String, Face>,
    pub type_pairs: BTreeMap<String, Pair>,
    pub motion: BTreeMap<String, MotionValues>,
    pub width: Width,
    pub screen: Screens,
    pub palette: PaletteData,
    /// The steps a site may set itself (rung 2), in form order.
    pub ranges: Vec<Family>,
}

/// A family of steps a site may set (`v1.ranges`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Family {
    pub id: String,
    pub label: String,
    pub steps: Vec<Range>,
}

/// One step a site may set: its range, its unit, and for a unitless value
/// the multiple it moves by.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub id: String,
    pub label: String,
    pub min: f64,
    pub max: f64,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub step: Option<f64>,
}

/// The site's own step values (rung 2), in the map's shape:
/// `{"space": {"m": 1.125}, "screen": {"tablet": 42}}`; numbers in the
/// step's unit. An empty family reads as absent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "BTreeMap<String, BTreeMap<String, f64>>")]
#[serde(into = "BTreeMap<String, BTreeMap<String, f64>>")]
pub struct ScaleValues(pub BTreeMap<String, BTreeMap<String, f64>>);

impl ScaleValues {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, family: &str, step: &str) -> Option<f64> {
        self.0.get(family)?.get(step).copied()
    }
}

impl From<BTreeMap<String, BTreeMap<String, f64>>> for ScaleValues {
    fn from(mut m: BTreeMap<String, BTreeMap<String, f64>>) -> ScaleValues {
        m.retain(|_, steps| !steps.is_empty());
        ScaleValues(m)
    }
}

impl From<ScaleValues> for BTreeMap<String, BTreeMap<String, f64>> {
    fn from(v: ScaleValues) -> Self {
        v.0
    }
}

/// The JSON Schema of [`ScaleValues`], from `v1.ranges`: families of
/// optional numbers with their range, nothing else, in form order; `null`
/// is a step left to the platform (dropped on read, see
/// `ThemeSettings::upgrade_value`). Persian labels; a step's hint is its
/// range and unit.
pub fn values_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    use serde_json::{Map, json};
    let step = |r: &Range| {
        let unit = r.unit.as_deref().unwrap_or("");
        let hint = format!("{} تا {} {unit}", r.min, r.max);
        let mut s = json!({"type": ["number", "null"], "minimum": r.min, "maximum": r.max,
            "x-label": r.label, "x-hint": hint.trim_end()});
        if let Some(m) = r.step {
            s["multipleOf"] = json!(m);
        }
        (r.id.clone(), s)
    };
    let family = |f: &Family| {
        let order: Vec<&str> = f.steps.iter().map(|r| r.id.as_str()).collect();
        let steps: Map<String, serde_json::Value> = f.steps.iter().map(step).collect();
        let s = json!({"type": "object", "additionalProperties": false,
            "x-label": f.label, "x-order": order, "properties": steps});
        (f.id.clone(), s)
    };
    let order: Vec<&str> = DATA.ranges.iter().map(|f| f.id.as_str()).collect();
    let families: Map<String, serde_json::Value> = DATA.ranges.iter().map(family).collect();
    schemars::json_schema!({"type": "object", "additionalProperties": false,
        "x-order": order, "properties": families})
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub id: String,
    pub label: String,
    pub set: BTreeMap<String, Css>,
}

fn v1<T: serde::de::DeserializeOwned>(file: &str) -> T {
    let mut v: serde_json::Value = serde_json::from_str(file).expect("a design token file");
    serde_json::from_value(v["v1"].take()).expect("the v1 design values")
}

static DATA: LazyLock<Data> = LazyLock::new(|| {
    let mut d: Data = v1(include_str!("../../../../design/tokens/site-scales.json"));
    for (id, f) in &mut d.faces {
        f.id.clone_from(id);
    }
    d
});
static LOOKS: LazyLock<Vec<Look>> =
    LazyLock::new(|| v1(include_str!("../../../../design/tokens/looks.json")));

/// Derivation v1's steps and presets.
pub fn data() -> &'static Data {
    &DATA
}

pub fn face(id: &str) -> Option<&'static Face> {
    DATA.faces.get(id)
}

pub fn looks() -> &'static [Look] {
    &LOOKS
}

pub fn look(id: &str) -> Option<&'static Look> {
    LOOKS.iter().find(|l| l.id == id)
}

/// A choice's row id: its serde id (so no second id table is written).
pub fn row_id<T: Serialize>(choice: T) -> String {
    match serde_json::to_value(choice) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

fn row<V>(rows: &BTreeMap<String, V>, choice: impl Serialize) -> &V {
    let id = row_id(choice);
    rows.get(&id)
        .unwrap_or_else(|| panic!("no design row for {id:?}"))
}

fn pair(p: TypePair) -> &'static Pair {
    row(&DATA.type_pairs, p)
}

/// Everything a site is drawn with, resolved: steps and the roles that point at them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Scales {
    /// Every `SPACE_STEPS` key.
    pub space: BTreeMap<String, Css>,
    /// page, card, stack, inline, section: a space step each.
    pub space_roles: BTreeMap<String, String>,
    pub radius: Radius,
    #[serde(rename = "type")]
    pub type_: TypeScale,
    pub width: Width,
    pub screen: Screens,
    pub motion: MotionValues,
}

impl Scales {
    /// Derivation v1's values for these choices: the defaults with the
    /// density, roundness, type pair and motion rows applied. Never the
    /// look's values: those are emitted in the look's own rule.
    pub fn of(input: &Input) -> Scales {
        let d = &*DATA;
        let p = pair(input.type_pair);
        let stack = |id: &str| {
            face(id)
                .map(|f| f.stack.clone())
                .expect("a face of the pair")
        };
        let (heading, body) = faces_of(input.type_pair, &input.heading_face, &input.body_face);
        let mut s = Scales {
            space: d.space.clone(),
            space_roles: row(&d.density, input.density).clone(),
            radius: {
                let c = row(&d.roundness, input.roundness);
                let (control, card) = (c.control.clone(), c.card.clone());
                Radius {
                    control,
                    card,
                    pill: d.radius_pill.clone(),
                }
            },
            type_: TypeScale {
                steps: d.type_.clone(),
                body: stack(body),
                heading: stack(heading),
                heading_weight: p.weight.clone(),
            },
            width: d.width.clone(),
            screen: d.screen.clone(),
            motion: row(&d.motion, input.motion).clone(),
        };
        for (family, steps) in &input.scales.0 {
            for (step, v) in steps {
                s.set(family, step, *v);
            }
        }
        // Left to the platform, `2xl` is never drawn smaller than the site's
        // `xl`, nor larger than its `display`.
        let xl = num(&s.type_.steps.xl);
        let mut top = fluid_top(&s.type_.steps.xxl);
        if input.scales.get("type", "2xl").is_none() {
            top = top.min(fluid_top(&s.type_.steps.display)).max(xl);
        }
        // Its small end follows the site's `xl` too, so that on a narrow
        // screen, where a fluid size sits at its floor, `2xl` is still at
        // least `xl`. At the platform's `xl` this is the step's own floor.
        let floor = xl.max(XXL_FLOOR).min(top);
        if let Ok(css) = Css::try_from(format!("clamp({floor}rem, 4vw, {top}rem)")) {
            s.type_.steps.xxl = css;
        }
        s
    }

    /// Writes a site's own value into its step, in the step's unit; a step
    /// a site may not set is ignored (the schema refuses it on save).
    fn set(&mut self, family: &str, step: &str, v: f64) {
        let Some(r) = range(family, step) else { return };
        let css = match (family, step) {
            ("type", "display") => format!("clamp(2rem, 6vw, {v}rem)"),
            ("type", "2xl") => format!("clamp(1.5rem, 4vw, {v}rem)"),
            _ => format!("{v}{}", r.unit.as_deref().unwrap_or("")),
        };
        if let (Some(slot), Ok(css)) = (self.step(family, step), Css::try_from(css)) {
            *slot = css;
        }
    }

    /// A named step's value ("type"/"md" too, which a site cannot set).
    fn step(&mut self, family: &str, step: &str) -> Option<&mut Css> {
        let t = &mut self.type_;
        Some(match (family, step) {
            ("space", s) => self.space.get_mut(s)?,
            ("radius", "control") => &mut self.radius.control,
            ("radius", "card") => &mut self.radius.card,
            ("type", "sm") => &mut t.steps.sm,
            ("type", "md") => &mut t.steps.md,
            ("type", "lg") => &mut t.steps.lg,
            ("type", "xl") => &mut t.steps.xl,
            ("type", "2xl") => &mut t.steps.xxl,
            ("type", "display") => &mut t.steps.display,
            ("type", "heading_weight") => &mut t.heading_weight,
            ("width", "narrow") => &mut self.width.narrow,
            ("width", "page") => &mut self.width.page,
            ("screen", "small") => &mut self.screen.small,
            ("screen", "tablet") => &mut self.screen.tablet,
            ("screen", "desktop") => &mut self.screen.desktop,
            ("motion", "fast") => &mut self.motion.fast,
            ("motion", "base") => &mut self.motion.base,
            ("motion", "distance") => &mut self.motion.distance,
            _ => return None,
        })
    }

    fn role(&self, role: &str) -> String {
        let step = &self.space_roles[role];
        self.space[step].as_str().to_owned()
    }

    /// The derivation's non-colour tokens, with derivation v1's values. The
    /// type sizes are in the static `site.css`; one is written here only
    /// when the site set its own.
    pub fn statics(&self) -> BTreeMap<&'static str, String> {
        let s = |c: &Css| c.as_str().to_owned();
        let (mine, v1) = (&self.type_.steps, &DATA.type_);
        let sizes = [
            ("font.size.sm", &mine.sm, &v1.sm),
            ("font.size.lg", &mine.lg, &v1.lg),
            ("font.size.xl", &mine.xl, &v1.xl),
        ];
        let own = sizes.into_iter().filter(|(_, m, d)| m != d);
        let mut out = BTreeMap::from([
            ("radius.control", s(&self.radius.control)),
            ("radius.card", s(&self.radius.card)),
            ("radius.pill", s(&self.radius.pill)),
            ("space.inset.page", self.role("page")),
            ("space.inset.card", self.role("card")),
            ("space.gap.stack", self.role("stack")),
            ("space.gap.inline", self.role("inline")),
            ("space.gap.section", self.role("section")),
            ("font.body", s(&self.type_.body)),
            ("font.heading", s(&self.type_.heading)),
            ("font.heading-weight", s(&self.type_.heading_weight)),
            ("motion.fast", s(&self.motion.fast)),
            ("motion.base", s(&self.motion.base)),
            ("motion.distance", s(&self.motion.distance)),
        ]);
        out.extend(own.map(|(k, m, _)| (k, s(m))));
        out
    }
}

/// A site-settable step's range, if `family`/`step` is one.
pub fn range(family: &str, step: &str) -> Option<&'static Range> {
    let f = DATA.ranges.iter().find(|f| f.id == family)?;
    f.steps.iter().find(|r| r.id == step)
}

/// The number at the start of a CSS value ("1.25rem" is 1.25).
fn num(c: &Css) -> f64 {
    let s = c.as_str();
    let end = s
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-'))
        .unwrap_or(s.len());
    s[..end].parse().unwrap_or(0.0)
}

/// The smallest `2xl` the platform draws, in rem.
const XXL_FLOOR: f64 = 1.5;

/// The top of a fluid size: the last number of `clamp(a, b, <n>rem)`.
fn fluid_top(c: &Css) -> f64 {
    let s = c.as_str().trim_end_matches(')').trim_end_matches("rem");
    let start = s.rfind([' ', ',', '(']).map_or(0, |i| i + 1);
    s[start..].parse().unwrap_or(0.0)
}

/// The steps that must not shrink, in order, per family.
const ORDER: [(&str, &[&str]); 5] = [
    ("space", &["2xs", "xs", "s", "m", "l", "xl", "2xl", "3xl"]),
    ("type", &["sm", "md", "lg", "xl"]),
    ("screen", &["small", "tablet", "desktop"]),
    ("width", &["narrow", "page"]),
    ("motion", &["fast", "base"]),
];

/// Steps out of order, as (pointer "/scales/<family>/<step>", "scale.order"):
/// space ascending; type sm <= 1rem (`md`) <= lg <= xl; screen small <
/// tablet <= desktop; width narrow <= page; motion fast <= base. Compared on
/// resolved values; reported on the later step of a pair when the site set
/// it, else on the earlier one.
pub fn check_order(input: &Input) -> Vec<(String, String)> {
    let mut s = Scales::of(input);
    let mut out: Vec<(String, String)> = vec![];
    for (family, steps) in ORDER {
        let mut value = |step| s.step(family, step).map_or(0.0, |c| num(c));
        let values: Vec<f64> = steps.iter().map(|k| value(k)).collect();
        for (i, w) in values.windows(2).enumerate() {
            let (a, b) = (steps[i], steps[i + 1]);
            let strict = family == "space" || b == "tablet";
            if w[1] < w[0] || (strict && w[1] == w[0]) {
                let own = input.scales.get(family, b).is_some() || a == "md";
                let e = (
                    format!("/scales/{family}/{}", if own { b } else { a }),
                    "scale.order".to_owned(),
                );
                if !out.contains(&e) {
                    out.push(e);
                }
            }
        }
    }
    // A site's own `2xl` keeps its place between its `xl` and its `display`.
    if let Some(v) = input.scales.get("type", "2xl") {
        let t = &s.type_.steps;
        if v < num(&t.xl) || v > fluid_top(&t.display) {
            out.push(("/scales/type/2xl".to_owned(), "scale.order".to_owned()));
        }
    }
    out
}

/// The heading and body face ids: the site's own when set, else the pair's.
fn faces_of<'a>(
    pair: TypePair,
    heading: &'a Option<String>,
    body: &'a Option<String>,
) -> (&'a str, &'a str) {
    let p = self::pair(pair);
    let known = |f: &'a Option<String>| f.as_deref().filter(|id| face(id).is_some());
    (
        known(heading).unwrap_or(&p.heading),
        known(body).unwrap_or(&p.body),
    )
}

/// One `@font-face` a page declares.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FaceDecl {
    pub family: String,
    pub file: String,
    pub weight: String,
    pub size_adjust: Option<String>,
}

/// The faces a page loads.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fonts {
    /// Files to preload, in order (the pair's `preload`).
    pub preload: Vec<String>,
    /// `@font-face` blocks, in order: Vazirmatn always first (the fallback
    /// face), then every other face the pair uses, heading before body, no
    /// face twice, none without a file (`system`).
    pub faces: Vec<FaceDecl>,
}

/// The faces a page loads: the pair's, or the site's heading and body face
/// when set (then those two are preloaded, the heading first).
pub fn fonts_for(pair: TypePair, heading: Option<&str>, body: Option<&str>) -> Fonts {
    let p = self::pair(pair);
    let file = |id: &str| face(id).and_then(|f| f.file.clone());
    let own = (heading.map(str::to_owned), body.map(str::to_owned));
    let (h, b) = faces_of(pair, &own.0, &own.1);
    let preload: Vec<&str> = if (h, b) == (p.heading.as_str(), p.body.as_str()) {
        p.preload.iter().map(String::as_str).collect()
    } else {
        let mut v = vec![h];
        if b != h {
            v.push(b);
        }
        v
    };
    let mut ids: Vec<&str> = vec!["vazirmatn"];
    for id in [h, b] {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let faces = ids.into_iter().filter_map(face).filter_map(|f| {
        Some(FaceDecl {
            family: f.family.clone()?,
            file: f.file.clone()?,
            weight: f.weight.clone()?,
            size_adjust: f.size_adjust.clone(),
        })
    });
    Fonts {
        preload: preload.into_iter().filter_map(file).collect(),
        faces: faces.collect(),
    }
}
