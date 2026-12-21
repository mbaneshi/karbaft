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
    pub display: Css,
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
        Scales {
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
                body: stack(&p.body),
                heading: stack(&p.heading),
                heading_weight: p.weight.clone(),
            },
            width: d.width.clone(),
            screen: d.screen.clone(),
            motion: row(&d.motion, input.motion).clone(),
        }
    }

    fn role(&self, role: &str) -> String {
        let step = &self.space_roles[role];
        self.space[step].as_str().to_owned()
    }

    /// The derivation's non-colour tokens, with derivation v1's values.
    pub fn statics(&self) -> BTreeMap<&'static str, String> {
        let s = |c: &Css| c.as_str().to_owned();
        BTreeMap::from([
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
        ])
    }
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

pub fn fonts_for(pair: TypePair) -> Fonts {
    let p = self::pair(pair);
    let file = |id: &String| face(id).and_then(|f| f.file.clone());
    let mut ids: Vec<&str> = vec!["vazirmatn"];
    for id in [&p.heading, &p.body] {
        if !ids.contains(&id.as_str()) {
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
        preload: p.preload.iter().filter_map(file).collect(),
        faces: faces.collect(),
    }
}
