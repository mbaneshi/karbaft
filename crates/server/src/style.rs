//! Node style on the public page (UI primitives stage 3b, ADR 0035): the
//! rules for exactly the style a page uses, sized by the site's scales.
//! Every part is a step name, a checked scale value or a block id
//! (`[a-z0-9-]`), so the result is safe inside a `<style>`. Logical
//! properties only, so right-to-left holds. Motion steps (stage 6a, ADR
//! 0043) are pure CSS: an entrance is a scroll-driven animation and a hover
//! a transition, both gated by `prefers-reduced-motion:no-preference`, and
//! nothing at all is emitted when the site's motion base step is zero.

use karb_core::site::theme::ThemeSettings;
use karb_core::site::{Style, Surface};
use karb_core::theme::scale::{
    Align, Columns, Css, Direction, Enter, HeightStep, Hover, Justify, RadiusStep, Responsive,
    Scales, Screen, Scrim, SizeStep, SpaceStep, Tracks,
};
use karb_core::theme::{css_name, palette};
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

/// The still rail: a border on the side the blocks start from, with room
/// beside it. Whole wherever nothing moves, print included.
const RAIL: &str =
    ".l[data-connector]{--connector:solid}.l[data-connector=\"dashed\"]{--connector:dashed}";

fn rail_rule(sel: &str, across: bool) -> String {
    let (on, off) = if across {
        ("block-start", "inline-start")
    } else {
        ("inline-start", "block-start")
    };
    format!(
        "{sel}{{border-{off}:0;padding-{off}:0;border-{on}:2px var(--connector) var(--color-border-strong);padding-{on}:var(--space-gap-stack)}}"
    )
}

/// The drawn rail, for a `line` connector on a sequencing container: a
/// pseudo-element of the same line grows from start to end over the still
/// rail, which turns clear only where the drawing runs. In the first section
/// once on the clock (no scroll timeline needed), elsewhere on the
/// container's own view timeline, whole once it has fully entered. Screen
/// only, so print keeps the still rail.
fn drawn_rail(screen: &str, across: bool, open: bool) -> String {
    let way = if across { "across" } else { "down" };
    let sel = format!(
        ".l[data-connector=\"line\"][{}][{}=\"{way}\"]",
        sequence_attr(open),
        layout_attr("rail", screen)
    );
    let (on, place) = if across {
        (
            "block-start",
            "inset-inline:0;inset-block:-2px auto;border-inline-start:0",
        )
    } else {
        (
            "inline-start",
            "inset-block:0;inset-inline:-2px auto;border-block-start:0",
        )
    };
    let play = if open {
        format!("animation:karb-rail-{way} calc(var(--motion-base) * 4) ease-out both")
    } else {
        format!(
            "animation:karb-rail-{way} linear both;animation-timeline:--karb-rail;animation-range:entry 0% entry 100%"
        )
    };
    // A line across starts where the reading does.
    let rtl = if across {
        format!("[dir=\"rtl\"] {sel}::before{{transform-origin:100% 0}}")
    } else {
        String::new()
    };
    let rules = format!(
        "{sel}{{position:relative;view-timeline:--karb-rail block;border-{on}-color:transparent}}{sel}::before{{content:\"\";position:absolute;{place};border-{on}:2px solid var(--color-border-strong);transform-origin:0 0;{play}}}{rtl}"
    );
    let rules = if open {
        rules
    } else {
        format!("@supports (animation-timeline:view()){{{rules}}}")
    };
    format!("@media screen and (prefers-reduced-motion:no-preference){{{rules}}}")
}

const RAIL_FRAMES: &str = "@keyframes karb-rail-down{from{transform:scaleY(0)}}@keyframes karb-rail-across{from{transform:scaleX(0)}}";

/// The attribute a sequencing container carries: on the clock in the page's
/// first section, else by scrolling.
pub fn sequence_attr(open: bool) -> &'static str {
    if open {
        "data-sequence-open"
    } else {
        "data-sequence"
    }
}

/// A sequence's rules: the blocks directly in the container that carry
/// `enter` come in one after another, four waits at most. By scrolling, only
/// the start of each entrance moves and the end stays, so a block in full
/// view is whole. In the first section, which is on screen when the page
/// opens, the entrances run once on the clock ([`opening_rule`]) and each
/// waits one step more than the one before.
fn sequence_css(step: &str, open: bool) -> Option<String> {
    let calm = match step {
        "quick" => false,
        "calm" => true,
        _ => return None,
    };
    let at = format!(".l[{}=\"{step}\"]>.block", sequence_attr(open));
    let nth = |n: usize| match n {
        5 => format!("{at}:nth-child(n+5)"),
        n => format!("{at}:nth-child({n})"),
    };
    if open {
        let wait = if calm { "base" } else { "fast" };
        let delays: String = (2..=5)
            .map(|n| match n {
                2 => format!("{}{{animation-delay:var(--motion-{wait})}}", nth(n)),
                n => format!(
                    "{}{{animation-delay:calc({} * var(--motion-{wait}))}}",
                    nth(n),
                    n - 1
                ),
            })
            .collect();
        return Some(format!(
            "@media (prefers-reduced-motion:no-preference){{{delays}}}"
        ));
    }
    let share = if calm { 20 } else { 15 };
    let starts: String = (2..=5)
        .map(|n| {
            format!(
                "{}{{animation-range-start:entry {}%}}",
                nth(n),
                share * (n - 1)
            )
        })
        .collect();
    Some(format!(
        "@media (prefers-reduced-motion:no-preference){{@supports (animation-timeline:view()){{{starts}}}}}"
    ))
}

/// One block's entrance on the clock. Outside `@supports`: a timed animation
/// needs no scroll timeline. It outweighs the block's scrolled entrance, and
/// the waits of [`sequence_css`] come after it.
fn opening_rule(id: &str, step: &str) -> Option<String> {
    matches!(step, "fade" | "rise" | "zoom").then(|| {
        format!(
            "@media (prefers-reduced-motion:no-preference){{.l[data-sequence-open]>.block[id=\"{id}\"]{{animation:karb-enter-{step} var(--motion-base) ease-out both;animation-timeline:auto}}}}"
        )
    })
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
    /// A container's `sequence`: one set of rules per step and form, `open`
    /// for a container in the page's first section.
    Sequence { step: &'static str, open: bool },
    /// An entering block of a sequence in the page's first section: the same
    /// entrance on the clock, which every browser can run.
    Opening { id: &'a str, step: &'static str },
    /// A container with a connector: which way its rail runs from a screen
    /// on ("" for the base): across when the blocks are side by side.
    Rail { screen: &'static str, across: bool },
    /// A `line` connector on a sequencing container: it is drawn.
    DrawnRail { open: bool },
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
    let (mut openings, mut sequences) = (BTreeSet::new(), BTreeSet::new());
    let mut rails: BTreeSet<(&str, bool)> = BTreeSet::new();
    let mut drawn: BTreeSet<bool> = BTreeSet::new();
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
            StyleUse::Sequence { step, open } => sequences.extend(sequence_css(step, open)),
            StyleUse::Opening { id, step } if id_ok(id) => openings.extend(opening_rule(id, step)),
            StyleUse::Opening { .. } => {}
            StyleUse::Rail { screen, across } => {
                rails.insert((screen, across));
            }
            StyleUse::DrawnRail { open } => {
                drawn.insert(open);
            }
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
    // After the layout rules, base first: a later screen turns the rail.
    if !rails.is_empty() {
        out += RAIL;
    }
    for (screen, at) in [
        ("", None),
        ("tablet", Some(&scales.screen.tablet)),
        ("desktop", Some(&scales.screen.desktop)),
    ] {
        let inner: BTreeSet<String> = rails
            .iter()
            .filter(|(s, _)| *s == screen)
            .map(|&(_, across)| {
                let way = if across { "across" } else { "down" };
                let sel = format!(".l[{}=\"{way}\"]", layout_attr("rail", screen));
                rail_rule(&sel, across)
            })
            .collect();
        match at {
            None => out.extend(inner),
            Some(at) => out += &media(at, inner),
        }
    }
    out.extend(nested);
    if motion_on(scales) {
        out.extend(frames);
        out.extend(enters);
        // After the entrances: the same weight, so the later rule wins.
        out.extend(openings);
        out.extend(sequences);
        out.extend(hovers);
        if !drawn.is_empty() {
            out += RAIL_FRAMES;
        }
        // Base first: a later screen turns the line.
        for (screen, at) in [
            ("", None),
            ("tablet", Some(&scales.screen.tablet)),
            ("desktop", Some(&scales.screen.desktop)),
        ] {
            let inner: BTreeSet<String> = rails
                .iter()
                .filter(|(s, _)| *s == screen)
                .flat_map(|&(_, across)| {
                    drawn
                        .iter()
                        .map(move |&open| drawn_rail(screen, across, open))
                })
                .collect();
            match at {
                None => out.extend(inner),
                Some(at) => out += &media(at, inner),
            }
        }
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
