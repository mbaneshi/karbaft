//! Node style on the public page (UI primitives stage 3b, ADR 0035): the
//! rules for exactly the style a page uses, sized by the site's scales.
//! Every part is a step name, a checked scale value or a block id
//! (`[a-z0-9-]`), so the result is safe inside a `<style>`. Logical
//! properties only, so right-to-left holds. Motion steps (stage 6a, ADR
//! 0043) are pure CSS: an entrance is a scroll-driven animation and a hover
//! a transition, both gated by `prefers-reduced-motion:no-preference`, and
//! nothing at all is emitted when the site's motion base step is zero.

use karb_core::site::theme::ThemeSettings;
use karb_core::site::{Band, Section, Style, Surface};
use karb_core::theme::scale::{
    Align, Columns, Css, Direction, Enter, HeightStep, Hover, Justify, RadiusStep, Responsive,
    Scales, Screen, Scrim, SizeStep, SpaceStep, Tone, Tracks,
};
use karb_core::theme::{Derived, Mode, ModeTokens, css_name, palette};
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
        ("surface", one(st.surface.map(Surface::name))),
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

/// A page block's own keys with the step each names, in form order:
/// `space_after`, `hide_below`, `hide_from` (3b), then `enter`, `hover`
/// (6a), then `size` (#670 package 1).
pub fn block_steps(st: &Style) -> Vec<(&'static str, &'static str)> {
    let keys = [
        ("space_after", st.space_after.map(SpaceStep::name)),
        ("hide_below", st.hide_below.map(Screen::name)),
        ("hide_from", st.hide_from.map(Screen::name)),
        ("enter", st.enter.map(Enter::name)),
        ("hover", st.hover.map(Hover::name)),
        ("size", st.size.map(SizeStep::name)),
    ];
    keys.into_iter()
        .filter_map(|(k, step)| step.map(|s| (k, s)))
        .collect()
}

/// Whether the site moves at all: its resolved `motion.base` is not zero
/// (the choice «بدون حرکت», or the site's own value 0).
pub fn motion_on(scales: &Scales) -> bool {
    !matches!(scales.motion.base.as_str(), "0ms" | "0s" | "0")
}

/// Where a motion step's rules go: the keyframes it needs, its entrance rule
/// or its hover rule.
enum MotionRule {
    Enter(&'static str, String),
    Hover(String),
}

/// One motion step's rules on selector `sel`; `None` for an unknown step.
/// Durations and distances are the derived motion variables only, which the
/// derivation zeroes under reduced motion; the start state of an entrance
/// lives only in its keyframes, which run only where scroll-driven
/// animation is supported and motion is wanted, so nothing is ever hidden.
fn motion_rule(sel: &str, key: &str, step: &str) -> Option<MotionRule> {
    let keyframes = match (key, step) {
        ("enter", "fade") => "@keyframes karb-enter-fade{from{opacity:0}}",
        ("enter", "rise") => {
            "@keyframes karb-enter-rise{from{opacity:0;translate:0 calc(4 * var(--motion-distance))}}"
        }
        ("enter", "zoom") => "@keyframes karb-enter-zoom{from{opacity:0;scale:.94}}",
        ("hover", "lift") => {
            return Some(MotionRule::Hover(format!(
                "@media (hover:hover) and (prefers-reduced-motion:no-preference){{{sel}{{transition:transform var(--motion-fast) ease-out}}{sel}:hover{{transform:translateY(calc(-1 * var(--motion-distance)))}}}}"
            )));
        }
        ("hover", "glow") => {
            return Some(MotionRule::Hover(format!(
                "@media (hover:hover){{{sel}:hover{{box-shadow:0 0 0 2px var(--color-accent-edge)}}}}"
            )));
        }
        _ => return None,
    };
    Some(MotionRule::Enter(
        keyframes,
        format!(
            "@media (prefers-reduced-motion:no-preference){{@supports (animation-timeline:view()){{{sel}{{animation:karb-enter-{step} linear both;animation-timeline:view();animation-range:entry 0% entry 100%}}}}}}"
        ),
    ))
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
    /// A compact form standing inside a container, once per page.
    CompactFormInColumn,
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
        "rail" => &[
            RESET,
            ".l-rail{display:grid;grid-auto-flow:column;grid-auto-columns:min(80%,18rem);gap:var(--space-gap-stack);overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:inline mandatory;padding-block-end:var(--space-gap-inline)}",
            ".l-rail>.block{min-inline-size:0;scroll-snap-align:start}",
            // Each arrow is named for a screen reader in the page's language.
            ".l-rail::scroll-button(inline-start){content:\"‹\" / \"قبلی\"}",
            ".l-rail::scroll-button(inline-end){content:\"›\" / \"بعدی\"}",
            // Right to left the start is on the right: the arrows swap.
            ".l-rail:dir(rtl)::scroll-button(inline-start){content:\"›\" / \"قبلی\"}",
            ".l-rail:dir(rtl)::scroll-button(inline-end){content:\"‹\" / \"بعدی\"}",
            ".l-rail:lang(ar)::scroll-button(inline-start){content:\"›\" / \"السابق\"}",
            ".l-rail:lang(ar)::scroll-button(inline-end){content:\"‹\" / \"التالي\"}",
            ".l-rail:lang(en)::scroll-button(inline-start){content:\"‹\" / \"Previous\"}",
            ".l-rail:lang(en)::scroll-button(inline-end){content:\"›\" / \"Next\"}",
            // The buttons are boxes beside the row: inside a stack, a box or a
            // grid they would take places of their own, so only a rail that
            // stands directly in a section has them. A nested one still swipes.
            ".l>.block.l-rail::scroll-button(*){content:none}",
            // The row clips its overflow: a tile that takes focus itself draws
            // its ring inside.
            ".l-rail>.block:focus-visible{outline-offset:-3px}",
            ".l-rail::scroll-button(*){min-inline-size:var(--size-touch);min-block-size:var(--size-touch);padding:0;border:1px solid var(--color-border-strong);border-radius:var(--radius-pill);background:var(--color-surface-raised);color:var(--color-text-default);box-shadow:none;font-size:var(--font-size-lg)}",
            ".l-rail::scroll-button(*):disabled{opacity:.4}",
            // The buttons follow the row: the block gap moves to after them.
            // One tile is never a row to page through.
            ".l-rail:not(:has(>:nth-child(2)))::scroll-button(*){content:none}",
            "@supports selector(::scroll-button(*)){section>.block.l-rail{margin-block-end:var(--space-gap-inline)}.l-rail::scroll-button(*){margin-block-end:var(--space-gap-section)}}",
        ],
        "box" => &[
            RESET,
            ".l-box{display:flex;flex-direction:column;gap:var(--space-gap-stack);padding-block:var(--space-inset-card);padding-inline:var(--space-inset-card)}",
        ],
        "divider" => {
            &[".l-divider{border:0;border-block-start:1px solid var(--color-border-default)}"]
        }
        "paragraph" => &[".l-paragraph{margin:0}"],
        "drawing" => &[
            ".drawing{display:block;inline-size:100%;max-block-size:80svh;stroke-linecap:round;stroke-linejoin:round}\
.drawing .dr-line{stroke:var(--color-border-strong)}\
.drawing .dr-ink{stroke:var(--color-text-default);fill:var(--color-text-default)}\
.drawing .dr-accent{stroke:var(--color-accent-edge);fill:var(--color-accent-edge)}\
.drawing .dr-soft{fill:var(--color-surface-raised)}\
.drawing .dr-brand{stroke:var(--color-text-brand)}\
.drawing [fill=\"none\"]{fill:none}.drawing [stroke=\"none\"]{stroke:none}",
        ],
        // Swatches that repaint the page (`palettes`): shown only where the
        // browser can answer a checked radio with `:has()`.
        "palettes" => &[
            ".l-palettes{display:none;border:0;padding:0;min-inline-size:0;margin-block:0;margin-inline:0}",
            "@supports selector(:has(a)){.l-palettes{display:block}}",
            "@media print,(forced-colors:active){.l-palettes{display:none}}",
            ".l-palettes legend{padding:0;margin-block-end:var(--space-gap-inline);font-weight:600}",
            ".l-palettes .pal-row{display:flex;flex-wrap:wrap;gap:var(--space-gap-inline)}",
            ".l-palettes .pal{position:relative;display:inline-flex;align-items:center;gap:var(--space-gap-inline);min-block-size:var(--size-touch);padding-inline:var(--space-gap-stack);border:2px solid var(--color-border-strong);border-radius:var(--radius-pill);cursor:pointer}",
            ".l-palettes .pal input{position:absolute;opacity:0;inline-size:1px;block-size:1px}",
            ".l-palettes .pal:has(input:checked){border-color:var(--color-text-brand);font-weight:700}",
            ".l-palettes .pal:has(input:focus-visible){outline:2px solid var(--color-border-focus,currentColor);outline-offset:3px}",
            ".l-palettes .pal-sw{inline-size:1.5rem;block-size:1.5rem;border-radius:50%;border:1px solid var(--color-border-strong)}",
        ],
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

/// The rules of a page that holds a full-width section (gap G1, ADR 0670),
/// `full` being that section's selector. The page's measure moves from
/// `main` to its sections: `main` loses its max width and inline padding,
/// every section gets the gutter as inline margin (a narrow one the larger
/// of the gutter and its own), a full one none. What a full section holds
/// keeps the gutter, as margin, or as padding for a box, whose surface,
/// backdrop and veil so run from edge to edge while its content stays on
/// the measure. Every other section is exactly as wide as before. Only
/// percentages of the page's own box, never a viewport unit, so a visible
/// scrollbar cannot make the page scroll sideways.
fn full_width(scales: &Scales, full: &str) -> String {
    let (page, narrow) = (scales.width.page.as_str(), scales.width.narrow.as_str());
    format!(
        "main{{max-inline-size:none;padding-inline:0;--page-gutter:max(var(--space-inset-card),calc((100% - {page})/2 + var(--space-inset-card)))}}\
         main>section{{margin-inline:var(--page-gutter)}}\
         main>section[data-width=\"narrow\"]{{margin-inline:max(var(--page-gutter),calc((100% - {narrow})/2))}}\
         main>{full}{{margin-inline:0}}\
         main>{full}>*{{margin-inline:var(--page-gutter)}}\
         main>{full}>.l-box{{margin-inline:0;padding-inline:var(--page-gutter)}}"
    )
}

/// A rail that runs to both edges of the screen: only directly in a section
/// (inside a box it already runs under the box's own room). Its first and
/// last tile still start and end on the page's gutter, measured from `main`,
/// so a scrollbar cannot make the page scroll sideways.
fn rail_bleed(scales: &Scales) -> [String; 4] {
    let (page, narrow) = (scales.width.page.as_str(), scales.width.narrow.as_str());
    let gutter =
        format!("max(var(--space-inset-card),(100cqi - {page})/2 + var(--space-inset-card))");
    let rail = "main>section>.l-rail[data-bleed]";
    [
        "main{container-type:inline-size}".to_owned(),
        format!(
            "{rail}{{--bleed:{gutter};--peek:var(--bleed);margin-inline:calc(-1 * var(--bleed));padding-inline:var(--bleed);scroll-padding-inline:var(--bleed)}}"
        ),
        format!(
            "main>section[data-width=\"narrow\"]>.l-rail[data-bleed]{{--bleed:max({gutter},(100cqi - {narrow})/2)}}"
        ),
        // A full section has no margin of its own: the gutter is its blocks'.
        "main>section[data-width=\"full\"]>.l-rail[data-bleed]{margin-inline:0}".to_owned(),
    ]
}

/// The rules for exactly the uses given, deduplicated, section rules before
/// block rules (a block's own spacing wins over its section's gap), with
/// values from the site's scales; "" when there are none. An unknown key or
/// step writes nothing. Then, for layout (stage 5b): the primitives' base
/// rules, the layout rules at the base, from the tablet screen up, from the
/// desktop screen up, and last the nested blocks' own rules. Then, only
/// when [`motion_on`] (stage 6a): the keyframes, the entrances and the
/// hovers, each set sorted; a page without motion gets exactly the rules it
/// got before.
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
            "width" if step == "full" => full_width(scales, &sel),
            "hide_below" => format!(
                "@media not all and (min-width:{}){{{sel}{{display:none}}}}",
                screen(step)?.as_str()
            ),
            "hide_from" => format!(
                "@media (min-width:{}){{{sel}{{display:none}}}}",
                screen(step)?.as_str()
            ),
            // A text node's size: a type step, the two large ones fluid and
            // the site's own; an unbroken word wraps on a narrow screen.
            "size" => {
                let steps = &scales.type_.steps;
                let value = match step {
                    "sm" | "md" | "lg" | "xl" => format!("var(--font-size-{step})"),
                    "2xl" => steps.xxl.as_str().to_owned(),
                    "display" => steps.display.as_str().to_owned(),
                    _ => return None,
                };
                format!("{sel}{{font-size:{value};overflow-wrap:anywhere}}")
            }
            _ => return None,
        })
    };
    let mut sections = BTreeSet::new();
    let mut blocks = BTreeSet::new();
    let (mut prims, mut nested) = (BTreeSet::new(), BTreeSet::new());
    let (mut base, mut tablet, mut desktop) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let (mut frames, mut enters, mut hovers) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut motion = |sel: &str, key: &str, step: &str| match motion_rule(sel, key, step) {
        Some(MotionRule::Enter(k, r)) => {
            frames.insert(k);
            enters.insert(r);
        }
        Some(MotionRule::Hover(r)) => {
            hovers.insert(r);
        }
        None => {}
    };
    for u in uses {
        match *u {
            StyleUse::Section { key, step } => {
                let attr = key.replace('_', "-");
                let sel = format!("section[data-{attr}=\"{step}\"]");
                sections.extend(rule(sel, key, step));
            }
            StyleUse::Block { id, key, step } if id_ok(id) => {
                let sel = format!("section>.block[id=\"{id}\"]");
                if MOTION_KEYS.contains(&key) {
                    motion(&sel, key, step);
                } else {
                    blocks.extend(rule(sel, key, step));
                }
            }
            StyleUse::Block { .. } => {}
            StyleUse::Nested { id, key, step } if id_ok(id) => {
                let sel = format!(".l>.block[id=\"{id}\"]");
                if MOTION_KEYS.contains(&key) {
                    motion(&sel, key, step);
                } else {
                    nested.extend(rule(sel, key, step));
                }
            }
            StyleUse::Nested { .. } => {}
            StyleUse::Primitive {
                type_: "rail_bleed",
            } => {
                // The page's measure moves to its sections (as with a full
                // section), so that the row can reach past it to the screen.
                sections.insert(full_width(scales, "section[data-width=\"full\"]"));
                nested.extend(rail_bleed(scales));
            }
            StyleUse::Primitive { type_ } => prims.extend(primitive(type_).iter().copied()),
            // Its two columns share the form's width, however narrow the
            // container's column is: an input never sizes them.
            StyleUse::CompactFormInColumn => {
                tablet.insert(".l .lead-compact{grid-template-columns:repeat(2,minmax(0,1fr))}.l .lead-compact input:not([type=checkbox]){box-sizing:border-box;inline-size:100%;min-inline-size:0}".to_owned());
            }
            StyleUse::Layout {
                type_,
                key,
                screen,
                step,
            } => {
                if !["stack", "grid", "box", "rail"].contains(&type_) {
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
                // A rail's columns say how many are in view, with the start of the next.
                if type_ == "rail" && key == "columns" {
                    if matches!(step, "1" | "2" | "3" | "4" | "5" | "6") {
                        group.insert(format!(
                            "{sel}{{grid-auto-columns:calc((100% + var(--peek,0px) - {step} * var(--space-gap-stack)) / {step}.2)}}"
                        ));
                        // Tiles that all fit leave nothing to page through.
                        if let Ok(n) = step.parse::<u8>() {
                            group.insert(format!(
                                "{sel}:not([data-bleed]):not(:has(>:nth-child({})))::scroll-button(*){{content:none}}",
                                n + 1
                            ));
                        }
                    }
                    continue;
                }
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
    if motion_on(scales) {
        out.extend(frames);
        out.extend(enters);
        out.extend(hovers);
        if uses.contains(&StyleUse::Primitive { type_: "drawing" }) {
            out += &drawing_beats();
            out += DRAWING_MOTION;
        }
    }
    out
}

/// How a drawing draws itself: once, in beats of its pace, each element
/// from its hidden state to its drawn one, so the resting state is the whole
/// picture. A drawing that waits for view (`view`, or unset below the first
/// section) follows the scroll, and undraws on the way back; a browser
/// without view timelines shows it whole. Unset in the first section, it
/// plays once on opening, like `load`.
const DRAWING_MOTION: &str = "@keyframes karb-do-draw{from{stroke-dasharray:1;stroke-dashoffset:1;fill-opacity:0}to{stroke-dasharray:1;stroke-dashoffset:0}}\
@keyframes karb-do-fade{from{opacity:0}}\
@keyframes karb-do-rise{from{opacity:0;translate:0 12px}}\
@keyframes karb-do-pop{from{opacity:0;scale:.6}}\
@keyframes karb-do-swing{50%{rotate:8deg}}\
@media (prefers-reduced-motion:no-preference){\
.drawing [data-do]{transform-box:fill-box;transform-origin:center;animation-duration:calc(var(--for) * var(--beat));animation-delay:calc(var(--at) * var(--beat));animation-timing-function:ease-out;animation-fill-mode:backwards}\
.drawing [data-do=\"draw\"]{animation-name:karb-do-draw}\
.drawing [data-do=\"fade\"]{animation-name:karb-do-fade}\
.drawing [data-do=\"rise\"]{animation-name:karb-do-rise}\
.drawing [data-do=\"pop\"]{animation-name:karb-do-pop}\
.drawing [data-do=\"swing\"]{animation-name:karb-do-swing}\
@supports (animation-timeline:view()){.drawing[data-start=\"view\"] [data-do],main>section~section .drawing[data-start=\"auto\"] [data-do]{animation-timeline:view();animation-delay:0s;animation-duration:auto;animation-range:cover calc(var(--at) * 3.5%) cover calc((var(--at) + var(--for)) * 3.5%)}}\
@supports not (animation-timeline:view()){.drawing[data-start=\"view\"] [data-do],main>section~section .drawing[data-start=\"auto\"] [data-do]{animation:none}}}";

/// One beat at each pace, from the scales data: calm unless the drawing says
/// brisk. Not tied to the site's `motion.base`.
fn drawing_beats() -> String {
    static BEATS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let data: serde_json::Value =
            serde_json::from_str(include_str!("../../../design/tokens/site-scales.json"))
                .expect("site-scales.json is JSON");
        let ms = |pace: &str| data["drawing_pace"][pace].as_u64().unwrap_or_default();
        format!(
            ".drawing{{--beat:{}ms}}.drawing[data-pace=\"brisk\"]{{--beat:{}ms}}",
            ms("calm"),
            ms("brisk")
        )
    });
    BEATS.clone()
}

const MOTION_KEYS: [&str; 2] = karb_core::site::node::MOTION_STYLE;

/// Where a band would show a stripe of the page's own surface, it does not.
/// The band the page opens with starts directly under the header, and of two
/// neighbours of one band the first gives up the room after it. A `light` band
/// is the page's own colour, so it keeps both. Which section opens the page and
/// which two are neighbours is worked out for each screen size, past the
/// sections that size hides. "" for a page with neither.
pub fn joins_css(scales: &Scales, sections: &[Section]) -> String {
    let screens = &scales.screen;
    let widths = [
        screens.small.as_str(),
        screens.tablet.as_str(),
        screens.desktop.as_str(),
    ];
    let rank = |s: Screen| match s {
        Screen::Small => 1,
        Screen::Tablet => 2,
        Screen::Desktop => 3,
    };
    // Range 0 is narrower than the small screen, range 3 the desktop and up.
    let shown = |s: &Section, range: usize| {
        s.hide_below.is_none_or(|b| range >= rank(b)) && s.hide_from.is_none_or(|f| range < rank(f))
    };
    let painted = |band: Option<Surface>| band.filter(|b| *b != Surface::Band(Band::Light));
    let top = std::array::from_fn(|range| -> Option<bool> {
        let first = sections.iter().find(|s| shown(s, range))?;
        Some(painted(first.band).is_some())
    });
    let mut css = on_screens(&widths, top, "main{padding-block-start:0}");
    for (i, s) in sections.iter().enumerate() {
        let Some(band) = painted(s.band) else {
            continue;
        };
        let joined = std::array::from_fn(|range| {
            let next = sections[i + 1..].iter().find(|n| shown(n, range));
            shown(s, range).then(|| next.is_some_and(|n| n.band == Some(band)))
        });
        let body = format!("main>section:nth-of-type({}){{margin-block-end:0}}", i + 1);
        css += &on_screens(&widths, joined, &body);
    }
    css
}

/// `rule` for the screen ranges that want it: `Some(false)` must not have it,
/// `None` (the rule's subject is hidden there) does not matter.
fn on_screens(widths: &[&str; 3], wants: [Option<bool>; 4], rule: &str) -> String {
    let mut css = String::new();
    let mut from = 0;
    for end in 0..=wants.len() {
        if end < wants.len() && wants[end] != Some(false) {
            continue;
        }
        if wants[from..end].contains(&Some(true)) {
            let at_least = (from > 0).then(|| widths[from - 1]);
            let below = (end < wants.len()).then(|| widths[end - 1]);
            css += &match (at_least, below) {
                (None, None) => rule.to_owned(),
                (Some(a), None) => format!("@media (min-width:{a}){{{rule}}}"),
                (None, Some(b)) => format!("@media not all and (min-width:{b}){{{rule}}}"),
                (Some(a), Some(b)) => {
                    format!("@media (min-width:{a}) and (not (min-width:{b})){{{rule}}}")
                }
            };
        }
        from = end + 1;
    }
    css
}

/// The schemes of the palette steps a page uses (#670 package 1), once per
/// step, in step order: the twelve tokens under `[data-band='<step>']` (the
/// same in light and dark: a site's colour is the site's), and for a blend
/// its two colours as the background of a box and, for a section band, as
/// the band that reaches both edges of the screen. Every colour is one the
/// derivation wrote; a band of the theme's own four, a blend the site did
/// not set and a step no text reads on write nothing. "" for a page that
/// names no palette step.
pub fn schemes_css(theme: &ThemeSettings, uses: &std::collections::BTreeSet<Surface>) -> String {
    let Some(input) = theme.input() else {
        return String::new();
    };
    let mut out = String::new();
    for s in uses.iter().filter(|s| s.is_palette()) {
        let Ok(Some(scheme)) = palette::scheme(&input, *s) else {
            continue;
        };
        let name = s.name();
        out += &format!("[data-band='{name}']{{");
        for (k, v) in &scheme.tokens.colors {
            out += &format!("{}:{v};", css_name(k));
        }
        out += "}";
        if let Some((a, b)) = scheme.blend {
            out += &format!(
                "[data-band='{name}']{{background-image:linear-gradient({a},{b})}}\
                 section.band[data-band='{name}']{{border-image:linear-gradient({a},{b}) fill 0 / / 0 100vw}}"
            );
        }
    }
    out
}

/// The rules of every `palettes` block a page holds: for each choice, one
/// repaint rule that applies while its radio is checked (the page's tokens
/// and each band's, in light and in dark), and the swatch's own two colours.
/// A choice is made from two colours the site already has (its own, or a
/// tone of its palette), run through the same derivation as the theme, so
/// text on it is derived and checked the same way; a choice that cannot be
/// named, derived or passed is hidden instead of drawn dead. "" for a page
/// with no such block.
pub fn palettes_css<'a>(
    theme: &ThemeSettings,
    blocks: impl Iterator<Item = &'a karb_core::site::Block>,
) -> String {
    use karb_core::theme::derive;
    let Some(input) = theme.input() else {
        return String::new();
    };
    let Ok(own) = derive(&input) else {
        return String::new();
    };
    let tone_of = |name: &str| {
        Tone::ALL
            .into_iter()
            .find(|t| t.name() == name)
            .map(|t| palette::tone(&input, t))
    };
    let mut out = String::new();
    for (n, b) in blocks.filter(|b| b.type_ == "palettes").enumerate() {
        let id = &b.id;
        if !id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            continue;
        }
        // One block to a page: a second would leave the first's choice
        // painted while showing its own as chosen, so it is not drawn.
        if n > 0 {
            out += &format!("[id=\"{id}\"].l-palettes{{display:none}}");
            continue;
        }
        let Some(choices) = b.props.get("choices").and_then(|c| c.as_array()) else {
            continue;
        };
        out += &format!(
            "[id=\"{id}\"] .pal-sw-0{{background:linear-gradient(90deg,{} 50%,{} 50%)}}",
            input.primary, input.accent
        );
        for (n, c) in choices.iter().enumerate() {
            let i = n + 1;
            let pick = |key: &str, own_colour| match c.get(key).and_then(|v| v.as_str()) {
                Some("own") => Some(own_colour),
                Some(name) => tone_of(name),
                None => None,
            };
            let (primary, accent) = (pick("primary", input.primary), pick("accent", input.accent));
            let alt = match (primary, accent) {
                (Some(p), Some(a)) => {
                    let mut alt = input.clone();
                    alt.primary = p;
                    alt.accent = a;
                    derive(&alt)
                        .ok()
                        .filter(|d| d.all_pass())
                        .map(|d| (p, a, d))
                }
                _ => None,
            };
            let Some((p, a, derived)) = alt else {
                out += &format!("[id=\"{id}\"] .pal:has([id=\"pal-{id}-{i}\"]){{display:none}}");
                continue;
            };
            out += &format!(
                "[id=\"{id}\"] .pal-sw-{i}{{background:linear-gradient(90deg,{p} 50%,{a} 50%)}}"
            );
            out += &repaint(&format!("[id=\"pal-{id}-{i}\"]:checked"), &own, &derived);
        }
    }
    out
}

/// The tokens a palette changes, in light and in dark, for the page and for
/// each band, written to apply while `checked` matches. A token that differs
/// in either mode is written in both, so a light value never leaks into dark.
fn repaint(checked: &str, own: &Derived, alt: &Derived) -> String {
    let (mut light, mut dark_os, mut dark_forced) = (String::new(), String::new(), String::new());
    let mut scope = |tail: &str, o: (&ModeTokens, &ModeTokens), a: (&ModeTokens, &ModeTokens)| {
        let mut keys: BTreeSet<&'static str> = BTreeSet::new();
        for (before, after) in [(o.0, a.0), (o.1, a.1)] {
            for (k, v) in &after.colors {
                if before.colors.get(k) != Some(v) {
                    keys.insert(*k);
                }
            }
        }
        if keys.is_empty() {
            return;
        }
        let decls = |t: &ModeTokens| -> String {
            keys.iter()
                .filter_map(|k| t.colors.get(k).map(|v| format!("{}:{v};", css_name(k))))
                .collect()
        };
        light += &format!("html:has({checked}){tail}{{{}}}", decls(a.0));
        dark_os += &format!(
            "html:not([data-color-mode='light']):has({checked}){tail}{{{}}}",
            decls(a.1)
        );
        dark_forced += &format!(
            "html[data-color-mode='dark']:has({checked}){tail}{{{}}}",
            decls(a.1)
        );
    };
    scope(
        "",
        (&own.modes[&Mode::Light], &own.modes[&Mode::Dark]),
        (&alt.modes[&Mode::Light], &alt.modes[&Mode::Dark]),
    );
    for band in Band::ALL {
        scope(
            &format!(" [data-band='{}']", band.name()),
            (
                &own.bands[&(band, Mode::Light)],
                &own.bands[&(band, Mode::Dark)],
            ),
            (
                &alt.bands[&(band, Mode::Light)],
                &alt.bands[&(band, Mode::Dark)],
            ),
        );
    }
    format!("{light}@media (prefers-color-scheme: dark){{{dark_os}}}{dark_forced}")
}

/// The rule that fills a heading's letters with one of the site's blends
/// (`text_fill`), for every heading of the page at any depth: the blend's
/// two colours drawn through a clipped background, the solid text colour
/// left under it. Light and dark are decided apart: the rule is written for
/// a mode only where the blend reads at every point on the surface the
/// heading stands on in that mode (the page, or the band of its section or of
/// a box above it); a deep blend can fill in light mode and stay solid in
/// dark. A heading inside a box painted with a tone or a blend, or over a
/// picture, stays solid, as does one whose blend the site did not set. Not
/// drawn where clipped backgrounds are unsupported, in forced colours or in
/// print. "" for a page with no such heading.
pub fn text_fill_css(theme: &ThemeSettings, page: &karb_core::site::PageDoc) -> String {
    use karb_core::theme::derive;
    let Some(input) = theme.input() else {
        return String::new();
    };
    let Ok(own) = derive(&input) else {
        return String::new();
    };
    // The page colour a band or the page stands on, in light and in dark.
    let on = |band: Option<Surface>| -> Option<[karb_core::theme::Rgb; 2]> {
        let at = |mode: Mode| {
            let tokens = match band {
                None => own.modes.get(&mode),
                Some(Surface::Band(b)) => own.bands.get(&(b, mode)),
                Some(_) => None,
            }?;
            tokens.colors.get("color.surface.page").copied()
        };
        Some([at(Mode::Light)?, at(Mode::Dark)?])
    };
    struct Walk<'t> {
        input: &'t karb_core::theme::Input,
        on: &'t dyn Fn(Option<Surface>) -> Option<[karb_core::theme::Rgb; 2]>,
        rules: String,
    }
    impl Walk<'_> {
        fn blocks(
            &mut self,
            blocks: &[karb_core::site::Block],
            ground: Option<[karb_core::theme::Rgb; 2]>,
        ) {
            for b in blocks {
                if let (Some(g), "heading", Some(blend)) = (
                    ground,
                    b.type_.as_str(),
                    b.style.and_then(|st| st.text_fill),
                ) && b
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
                {
                    self.heading(&b.id, blend, g);
                }
                let st = b.style.unwrap_or_default();
                let below = match st.surface {
                    Some(surface) => (self.on)(Some(surface)),
                    None if st.scrim.is_some()
                        || b.props.get("backdrop").is_some_and(|v| !v.is_null()) =>
                    {
                        None
                    }
                    None => ground,
                };
                self.blocks(&b.children, below);
            }
        }
        fn heading(
            &mut self,
            id: &str,
            blend: karb_core::theme::scale::Blend,
            g: [karb_core::theme::Rgb; 2],
        ) {
            let fill = |surface| palette::text_fill(self.input, blend, surface);
            let (light, dark) = (fill(g[0]), fill(g[1]));
            // The blend is painted on the heading's inner `.tf` span, so it
            // covers the words themselves and not the heading's whole box; its
            // direction follows the writing direction (`--tf-dir`, set once),
            // and every line of a wrapped heading carries the whole blend
            // (`box-decoration-break: clone`), so a short last line is not one colour.
            let decl = |(from, to): (karb_core::theme::Rgb, karb_core::theme::Rgb)| {
                format!(
                    "background-image:linear-gradient(var(--tf-dir),{from},{to});-webkit-background-clip:text;background-clip:text;-webkit-text-fill-color:transparent;color:transparent"
                )
            };
            match (light, dark) {
                (Some(l), Some(d)) if l == d => {
                    self.rules += &format!("[id=\"{id}\"] .tf{{{}}}", decl(l));
                }
                (l, d) => {
                    if let Some(l) = l {
                        self.rules += &format!(
                            "html[data-color-mode='light'] [id=\"{id}\"] .tf{{{0}}}@media (prefers-color-scheme:light){{html:not([data-color-mode='dark']) [id=\"{id}\"] .tf{{{0}}}}}",
                            decl(l)
                        );
                    }
                    if let Some(d) = d {
                        self.rules += &format!(
                            "html[data-color-mode='dark'] [id=\"{id}\"] .tf{{{0}}}@media (prefers-color-scheme:dark){{html:not([data-color-mode='light']) [id=\"{id}\"] .tf{{{0}}}}}",
                            decl(d)
                        );
                    }
                }
            }
        }
    }
    let mut walk = Walk {
        input: &input,
        on: &on,
        rules: String::new(),
    };
    for s in &page.sections {
        walk.blocks(&s.blocks, on(s.band));
    }
    if walk.rules.is_empty() {
        return walk.rules;
    }
    format!(
        "@media not print{{@media not (forced-colors:active){{@supports ((-webkit-background-clip:text) or (background-clip:text)){{.tf{{--tf-dir:to right;padding-block:.15em;-webkit-box-decoration-break:clone;box-decoration-break:clone}}html[dir='rtl'] .tf{{--tf-dir:to left}}.tf::selection{{background-color:var(--color-accent-default);color:var(--color-accent-on-accent);-webkit-text-fill-color:var(--color-accent-on-accent)}}{}}}}}}}",
        walk.rules
    )
}
