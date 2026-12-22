//! Node style on the public page (UI primitives stage 3b, ADR 0035): the
//! rules for exactly the style a page uses, sized by the site's scales.
//! Every part is a step name, a checked scale value or a block id
//! (`[a-z0-9-]`), so the result is safe inside a `<style>`. Logical
//! properties only, so right-to-left holds.

use karb_core::site::{Band, Style};
use karb_core::theme::scale::{
    Align, Columns, Css, Direction, HeightStep, Justify, RadiusStep, Responsive, Scales, Scrim,
    SpaceStep, Tracks,
};
use std::collections::BTreeSet;

/// One layout key at one screen: `(key, screen, step)`; `screen` is "" for
/// the base value, else "tablet" or "desktop".
pub type LayoutStep = (&'static str, &'static str, &'static str);

/// A container's own layout keys (UI primitives stage 5b), in `STYLE_KEYS`
/// order, each base before tablet before desktop.
pub fn layout_steps(st: &Style) -> Vec<LayoutStep> {
    fn by<T: Copy>(
        r: Option<Responsive<T>>,
        name: fn(T) -> &'static str,
    ) -> Vec<(&'static str, &'static str)> {
        let screens = r.map(|r| r.per_screen()).unwrap_or_default();
        screens.into_iter().map(|(s, v)| (s, name(v))).collect()
    }
    let one = |s: Option<&'static str>| s.map(|s| vec![("", s)]).unwrap_or_default();
    let keys = [
        ("surface", one(st.surface.map(Band::name))),
        ("gap", one(st.gap.map(SpaceStep::name))),
        ("direction", by(st.direction, Direction::name)),
        ("columns", by(st.columns, Columns::name)),
        ("tracks", one(st.tracks.map(Tracks::name))),
        ("align", by(st.align, Align::name)),
        ("justify", by(st.justify, Justify::name)),
        ("pad", by(st.pad, SpaceStep::name)),
        ("radius", one(st.radius.map(RadiusStep::name))),
        ("height", one(st.height.map(HeightStep::name))),
        ("scrim", one(st.scrim.map(Scrim::name))),
    ];
    let steps = keys.into_iter();
    steps
        .flat_map(|(k, v)| v.into_iter().map(move |(s, step)| (k, s, step)))
        .collect()
}

/// The attribute a layout key writes on its container: `data-band` for a
/// box's surface (so the derived per-band colours apply), else `data-<key>`,
/// with `-tablet` or `-desktop` for a screen.
pub fn layout_attr(key: &str, screen: &str) -> String {
    let key = if key == "surface" { "band" } else { key };
    match screen {
        "" => format!("data-{}", key.replace('_', "-")),
        s => format!("data-{}-{s}", key.replace('_', "-")),
    }
}

/// One use of a style key on a page: where it sits and the step it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleUse<'a> {
    Section {
        key: &'static str,
        step: &'static str,
    },
    Block {
        id: &'a str,
        key: &'static str,
        step: &'static str,
    },
    /// A block inside a container (stage 5b): `.l>.block[id="<id>"]`, so it
    /// wins over the shared `.l>.block` reset.
    Nested {
        id: &'a str,
        key: &'static str,
        step: &'static str,
    },
    /// A container's layout key at a screen ("" for the base): one rule
    /// shared by every node of the page that uses it.
    Layout {
        type_: &'static str,
        key: &'static str,
        screen: &'static str,
        step: &'static str,
    },
    /// The base rule of a primitive the page uses (`backdrop`: a box's
    /// background image), once.
    Primitive { type_: &'static str },
}

/// The base rules of a primitive the page uses.
fn primitive(type_: &str) -> &'static [&'static str] {
    const RESET: &str = ".l>.block{margin-block:0}";
    match type_ {
        "stack" => &[
            RESET,
            ".l-stack{display:flex;flex-direction:column;gap:var(--space-gap-stack)}",
        ],
        "grid" => &[
            RESET,
            ".l-grid{display:grid;grid-template-columns:minmax(0,1fr);gap:var(--space-gap-stack)}",
        ],
        "box" => &[
            RESET,
            ".l-box{display:flex;flex-direction:column;gap:var(--space-gap-stack);padding-block:var(--space-inset-card);padding-inline:var(--space-inset-card)}",
        ],
        "divider" => {
            &[".l-divider{border:0;border-block-start:1px solid var(--color-border-default)}"]
        }
        "paragraph" => &[".l-paragraph{margin:0}"],
        "backdrop" => &[".l-box[data-backdrop]{background-size:cover;background-position:center}"],
        _ => &[],
    }
}

/// The rules of one container key at one step, on selector `sel`.
fn layout_rules(scales: &Scales, key: &str, step: &str, sel: &str) -> Option<Vec<String>> {
    let space = |s: &str| scales.space.get(s).map(Css::as_str);
    let body = match (key, step) {
        ("direction", "row") => "flex-direction:row;flex-wrap:wrap".to_owned(),
        ("direction", "column") => "flex-direction:column".to_owned(),
        ("columns", "1" | "2" | "3" | "4" | "5" | "6") => {
            format!("grid-template-columns:repeat({step},minmax(0,1fr))")
        }
        ("tracks", "equal") => "grid-template-columns:minmax(0,1fr) minmax(0,1fr)".to_owned(),
        ("tracks", "start_wide") => "grid-template-columns:minmax(0,2fr) minmax(0,1fr)".to_owned(),
        ("tracks", "end_wide") => "grid-template-columns:minmax(0,1fr) minmax(0,2fr)".to_owned(),
        ("gap", s) => format!("gap:{}", space(s)?),
        ("align", "start") => "align-items:start;text-align:start".to_owned(),
        ("align", "center") => "align-items:center;text-align:center".to_owned(),
        ("align", "end") => "align-items:end;text-align:end".to_owned(),
        ("align", "stretch") => "align-items:stretch".to_owned(),
        ("justify", "start" | "center" | "end") => format!("justify-content:{step}"),
        ("justify", "between") => "justify-content:space-between".to_owned(),
        ("pad", s) => format!("padding-block:{0};padding-inline:{0}", space(s)?),
        ("radius", "none") => "border-radius:0".to_owned(),
        ("radius", "control" | "card" | "pill") => format!("border-radius:var(--radius-{step})"),
        ("height", "half") => "min-block-size:50svh".to_owned(),
        ("height", "tall") => "min-block-size:75svh".to_owned(),
        ("height", "screen") => "min-block-size:100svh".to_owned(),
        ("scrim", "soft" | "strong") => {
            let opacity = if step == "soft" { ".55" } else { ".75" };
            return Some(vec![
                format!("{sel}{{position:relative;isolation:isolate}}"),
                format!(
                    "{sel}::before{{content:\"\";position:absolute;inset:0;z-index:-1;background:var(--color-surface-page);opacity:{opacity}}}"
                ),
            ]);
        }
        _ => return None,
    };
    Some(vec![format!("{sel}{{{body}}}")])
}

/// The rules for exactly the uses given, deduplicated, section rules before
/// block rules (a block's own spacing wins over its section's gap), with
/// values from the site's scales; "" when there are none. An unknown key or
/// step writes nothing. Then, for layout (stage 5b): the primitives' base
/// rules, the layout rules at the base, from the tablet screen up, from the
/// desktop screen up, and last the nested blocks' own rules.
pub fn node_css(scales: &Scales, uses: &[StyleUse]) -> String {
    let screen = |step: &str| -> Option<&Css> {
        match step {
            "small" => Some(&scales.screen.small),
            "tablet" => Some(&scales.screen.tablet),
            "desktop" => Some(&scales.screen.desktop),
            _ => None,
        }
    };
    let id_ok = |id: &str| {
        id.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let rule = |sel: String, key: &str, step: &str| -> Option<String> {
        Some(match key {
            "gap" => format!(
                "{sel}>.block{{margin-block-end:{}}}",
                scales.space.get(step)?.as_str()
            ),
            "space_after" => format!(
                "{sel}{{margin-block-end:{}}}",
                scales.space.get(step)?.as_str()
            ),
            "width" if step == "narrow" => format!(
                "{sel}{{max-inline-size:{};margin-inline:auto}}",
                scales.width.narrow.as_str()
            ),
            "hide_below" => format!(
                "@media not all and (min-width:{}){{{sel}{{display:none}}}}",
                screen(step)?.as_str()
            ),
            "hide_from" => format!(
                "@media (min-width:{}){{{sel}{{display:none}}}}",
                screen(step)?.as_str()
            ),
            _ => return None,
        })
    };
    let mut sections = BTreeSet::new();
    let mut blocks = BTreeSet::new();
    let (mut prims, mut nested) = (BTreeSet::new(), BTreeSet::new());
    let (mut base, mut tablet, mut desktop) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for u in uses {
        match *u {
            StyleUse::Section { key, step } => {
                let attr = key.replace('_', "-");
                let sel = format!("section[data-{attr}=\"{step}\"]");
                sections.extend(rule(sel, key, step));
            }
            StyleUse::Block { id, key, step } if id_ok(id) => {
                let sel = format!("section>.block[id=\"{id}\"]");
                blocks.extend(rule(sel, key, step));
            }
            StyleUse::Block { .. } => {}
            StyleUse::Nested { id, key, step } if id_ok(id) => {
                let sel = format!(".l>.block[id=\"{id}\"]");
                nested.extend(rule(sel, key, step));
            }
            StyleUse::Nested { .. } => {}
            StyleUse::Primitive { type_ } => prims.extend(primitive(type_).iter().copied()),
            StyleUse::Layout {
                type_,
                key,
                screen,
                step,
            } => {
                if !["stack", "grid", "box"].contains(&type_) {
                    continue;
                }
                let on = if ["gap", "align", "justify"].contains(&key) {
                    ".l".to_owned()
                } else {
                    format!(".l-{type_}")
                };
                let sel = format!("{on}[{}=\"{step}\"]", layout_attr(key, screen));
                let group = match (key, screen) {
                    ("tracks", _) | (_, "tablet") => &mut tablet,
                    (_, "desktop") => &mut desktop,
                    _ => &mut base,
                };
                group.extend(layout_rules(scales, key, step, &sel).into_iter().flatten());
            }
        }
    }
    let media = |at: &Css, rules: BTreeSet<String>| -> String {
        if rules.is_empty() {
            return String::new();
        }
        let inner: String = rules.into_iter().collect();
        format!("@media (min-width:{}){{{inner}}}", at.as_str())
    };
    let mut out: String = sections.into_iter().chain(blocks).collect();
    out.extend(prims.into_iter().map(str::to_owned));
    out.extend(base);
    out += &media(&scales.screen.tablet, tablet);
    out += &media(&scales.screen.desktop, desktop);
    out.extend(nested);
    out
}
