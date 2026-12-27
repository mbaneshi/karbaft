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
    Align, Columns, Css, Direction, Enter, Flow, HeightStep, Hover, Justify, RadiusStep,
    Responsive, Scales, Screen, Scrim, Scroll, Shadow, SizeStep, SpaceStep, Span, SpanRows, Stay,
    Tone, Tracks,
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
        ("flow", by(st.flow, Flow::name)),
        ("pad", by(st.pad, SpaceStep::name)),
        ("radius", one(st.radius.map(RadiusStep::name))),
        ("height", one(st.height.map(HeightStep::name))),
        ("scrim", one(st.scrim.map(Scrim::name))),
        ("shadow", one(st.shadow.map(Shadow::name))),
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
        ("scroll", st.scroll.map(Scroll::name)),
        ("size", st.size.map(SizeStep::name)),
    ];
    keys.into_iter()
        .filter_map(|(k, step)| step.map(|s| (k, s)))
        .collect()
}

/// One declaration of kind `place` at one screen: `(screen, declaration)`;
/// `screen` is "" for the base, else "tablet" or "desktop".
pub type PlaceStep = (&'static str, &'static str);

/// What a block's `place` keys come to, per screen, as `[base, tablet,
/// desktop]`; `None` is "the ordinary place" (no rule).
#[derive(Default)]
pub struct Placed {
    pub span: [Option<&'static str>; 3],
    pub span_rows: [Option<&'static str>; 3],
    pub stay: [Option<&'static str>; 3],
}

/// The value of a by-screen key on each screen: an arm left out carries from
/// the smaller screen.
fn per<T: Copy>(r: Option<Responsive<T>>) -> [Option<T>; 3] {
    let mut out = [None; 3];
    for (screen, v) in r.map(|r| r.per_screen()).unwrap_or_default() {
        out[["", "tablet", "desktop"]
            .iter()
            .position(|s| *s == screen)
            .unwrap_or(0)] = Some(v);
    }
    for i in 1..3 {
        out[i] = out[i].or(out[i - 1]);
    }
    out
}

/// The columns of a grid on each screen: `columns` (a screen without a value
/// keeps the one before it), else two from the tablet screen up when `tracks`
/// is set, else one.
fn grid_columns(grid: &Style) -> [u8; 3] {
    let n = |c: Columns| -> u8 { c.name().parse().unwrap_or(1) };
    let cols = per(grid.columns).map(|c| c.map(n));
    let tracks = if grid.columns.is_none() && grid.tracks.is_some() {
        2
    } else {
        1
    };
    [
        cols[0].unwrap_or(1),
        cols[1].unwrap_or(tracks),
        cols[2].unwrap_or(tracks),
    ]
    .map(|c| c.clamp(1, 6))
}

/// A block's `place` keys on each screen. `parent` is the type and style of
/// the container the block stands directly in, `None` in a section. `span`
/// and `span_rows` mean something only in a grid, and are LIMITED to the
/// columns the grid has on that screen (never refused: editing the grid's
/// columns later cannot break a stored page); a row span counts for nothing
/// on a one-column screen. Elsewhere they are kept and draw nothing.
pub fn placed(parent: Option<(&str, &Style)>, child: &Style) -> Placed {
    let mut out = Placed::default();
    if let Some(("grid", grid)) = parent {
        let cols = grid_columns(grid);
        let span = per(child.span);
        let rows = per(child.span_rows);
        for i in 0..3 {
            out.span[i] = match (span[i], cols[i]) {
                (Some(Span::Full), c) if c > 1 => Some("grid-column:1/-1"),
                (Some(Span::Two | Span::Three | Span::Four), c) if c > 1 => {
                    let want = match span[i] {
                        Some(Span::Two) => 2,
                        Some(Span::Three) => 3,
                        _ => 4,
                    };
                    Some(
                        [
                            "grid-column:span 2",
                            "grid-column:span 3",
                            "grid-column:span 4",
                            "grid-column:span 5",
                            "grid-column:span 6",
                        ][usize::from(want.min(c)) - 2],
                    )
                }
                _ => None,
            };
            out.span_rows[i] = match (rows[i], cols[i]) {
                (Some(SpanRows::Two), c) if c > 1 => Some("grid-row:span 2"),
                _ => None,
            };
        }
    }
    // A grid cell and a row's item stretch in the block direction, so one that must stay needs
    // `align-self:start`; in a column (a stack, a box) that same declaration would shrink the item's
    // width to its text, so there it is `auto`, which keeps the parent's own alignment.
    const STAY: &str = "position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack));align-self:auto";
    const STAY_START: &str = "position:sticky;inset-block-start:var(--stay-offset,var(--space-gap-stack));align-self:start";
    let direction = parent.map(|(_, p)| per(p.direction)).unwrap_or_default();
    let stretches = |screen: usize| match parent {
        Some(("grid", _)) => true,
        Some(("stack", _)) => direction[screen] == Some(Direction::Row),
        _ => false,
    };
    for (i, stay) in per(child.stay).into_iter().enumerate() {
        out.stay[i] = match stay {
            Some(Stay::On) if stretches(i) => Some(STAY_START),
            Some(Stay::On) => Some(STAY),
            _ => None,
        };
    }
    out
}

/// One member's declarations as rules, a screen only where the answer
/// differs from the screen before; `reset` is what takes a wider screen back
/// to the ordinary place.
fn changes(screens: [Option<&'static str>; 3], reset: &'static str) -> Vec<PlaceStep> {
    let mut out = vec![];
    let mut last = None;
    for (screen, now) in ["", "tablet", "desktop"].into_iter().zip(screens) {
        if now != last {
            let decl = now.unwrap_or(reset);
            // The base screen needs no reset: it is the ordinary place.
            if !(screen.is_empty() && now.is_none()) {
                out.push((screen, decl));
            }
            last = now;
        }
    }
    out
}

/// Every `place` rule of one block, in the order span, span_rows, stay.
pub fn place_steps(p: &Placed) -> Vec<PlaceStep> {
    let mut out = changes(p.span, "grid-column:auto");
    out.extend(changes(p.span_rows, "grid-row:auto"));
    out.extend(changes(
        p.stay,
        "position:relative;inset-block-start:auto;align-self:auto",
    ));
    out
}

/// The `box-shadow` of a shadow step, from colours the derivation wrote.
/// `hard` goes to the end of the line: `--shadow-end` turns it right to left,
/// `--shadow-ink` is the text colour of the ground the box stands on.
fn shadow_value(step: &str) -> Option<&'static str> {
    Some(match step {
        "none" => "none",
        "soft" => "0 .25rem .75rem -.25rem var(--color-overlay-scrim),var(--shadow-edge,0 0 #0000)",
        "deep" => "var(--shadow-overlay),var(--shadow-edge,0 0 #0000)",
        "hard" => "calc(var(--shadow-end) * .375rem) .375rem 0 var(--shadow-ink)",
        _ => return None,
    })
}

/// A box's shadow at one step. A box with its own surface takes a `hard`
/// shadow's ink from what it stands on: the section, or the painted box it
/// sits in. Only the selectors' weight orders these rules.
fn shadow_rules(step: &str, sel: &str) -> Option<Vec<String>> {
    let value = shadow_value(step)?;
    let mut out = vec![format!("{sel}{{box-shadow:{value}}}")];
    if step == "none" {
        return Some(out);
    }
    // Forced colours draw no shadow: an edge that takes no room.
    out.push(format!(
        "@media (forced-colors:active){{{sel}{{outline:1px solid CanvasText}}}}"
    ));
    // A dark shadow gives almost no depth on a dark page: a faint lighter
    // edge does, in dark mode only, chosen by the system or the visitor.
    if step == "soft" || step == "deep" {
        let edge =
            "--shadow-edge:0 0 0 1px color-mix(in srgb,var(--color-text-default) 14%,transparent)";
        out.extend([
            format!(
                "@media (prefers-color-scheme:dark){{html:not([data-color-mode='light']) {sel}{{{edge}}}}}"
            ),
            format!("html[data-color-mode='dark'] {sel}{{{edge}}}"),
        ]);
    }
    if step == "hard" {
        out.extend([
            format!("{sel}{{--shadow-end:1;--shadow-ink:var(--color-text-default)}}"),
            format!("{sel}:dir(rtl){{--shadow-end:-1}}"),
            "section{--ink-0:var(--color-text-default)}".to_owned(),
            "section .l-box[data-band]:not(.l-box[data-band] .l-box){--ink-1:var(--color-text-default)}"
                .to_owned(),
            format!("{sel}[data-band]{{--shadow-ink:var(--ink-0)}}"),
            format!(".l-box[data-band] {sel}[data-band]{{--shadow-ink:var(--ink-1)}}"),
        ]);
    }
    Some(out)
}

/// The two hover steps that mark the link under the pointer or the keyboard:
/// the block when it is a link, else the links inside it. They are cues, so
/// they are drawn with motion off too (the bar then appears at once).
fn link_cue(sel: &str, step: &str) -> Option<String> {
    let links = format!(":is({sel}:is(a),{sel} a)");
    let on = format!("{links}:is(:hover,:focus-visible)");
    match step {
        "underline" => Some(format!("{on}{{text-decoration:underline}}")),
        "bar" => Some(format!(
            "{links}{{background-image:linear-gradient(var(--bar,var(--color-text-brand)),var(--bar,var(--color-text-brand)));background-repeat:no-repeat;background-position:0 100%;background-size:0 2px;transition:background-size var(--motion-fast) ease-out,transform var(--motion-fast) ease-out,box-shadow var(--motion-fast) ease-out}}\
             {links}:dir(rtl){{background-position:100% 100%}}\
             {links}:is(.btn){{--bar:currentColor}}\
             {on}{{background-size:100% 2px}}"
        )),
        _ => None,
    }
}

/// The extra use of a block that has both a glow and a shadow.
pub fn glow_on_shadow<'a>(id: &'a str, st: &Style, nested: bool) -> Option<StyleUse<'a>> {
    let shadow = st.shadow?.name();
    (st.hover == Some(Hover::Glow)).then_some(StyleUse::Glow { id, shadow, nested })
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
        // A little slower than the page: the page carries the block upwards, so to lag it
        // stands four distances ABOVE its place when the crossing starts and four BELOW it
        // when it ends, on the block axis only (the distance is zero under reduced motion,
        // and the finished state is the block in its place). Never further than the gap
        // that sits under a block (--space-gap-section): seen in a browser, a block at the
        // largest distance a site may set reached 3 to 7 px into the next block where the
        // gap is the compact one or smaller.
        ("scroll", "drift") => {
            return Some(MotionRule::Enter(
                "@keyframes karb-scroll-drift{from{translate:0 max(calc(-4 * var(--motion-distance)),calc(-1 * var(--space-gap-section)))}to{translate:0 min(calc(4 * var(--motion-distance)),var(--space-gap-section))}}",
                format!(
                    "@media (prefers-reduced-motion:no-preference){{@supports (animation-timeline:view()){{{sel}{{animation:karb-scroll-drift linear both;animation-timeline:view();animation-range:cover 0% cover 100%}}}}}}"
                ),
            ));
        }
        ("hover", "lift") => {
            return Some(MotionRule::Hover(format!(
                "@media (hover:hover) and (prefers-reduced-motion:no-preference){{{sel}{{transition:transform var(--motion-fast) ease-out}}{sel}:hover{{transform:translateY(calc(-1 * var(--motion-distance)))}}}}"
            )));
        }
        ("hover", "grow") => {
            return Some(MotionRule::Hover(format!(
                "@media (hover:hover) and (prefers-reduced-motion:no-preference){{{sel}{{transition:scale var(--motion-fast) ease-out,transform var(--motion-fast) ease-out,box-shadow var(--motion-fast) ease-out}}{sel}:hover{{scale:1.03}}}}"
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

/// The play of one entering block in a held scene. The first plays on ARRIVAL (as the scene
/// comes in, `entry 50%` to `entry 100%`): in a scene taller than the screen the top of it has
/// already gone past by the time the scene is held, so its first step must be finished before
/// it can leave. The others share the held stretch equally, in whole percents.
fn held_rule(id: &str, nth: usize, of: usize) -> String {
    let range = if nth == 0 || of < 2 {
        "entry 50% entry 100%".to_owned()
    } else {
        let parts = of - 1;
        format!(
            "contain {}% contain {}%",
            (nth - 1) * 100 / parts,
            nth * 100 / parts
        )
    };
    format!(
        "section[data-hold] .block[id=\"{id}\"]{{animation-timeline:--karb-hold;animation-range:{range}}}"
    )
}

/// A held scene (`hold`): its one block stays in view while the visitor scrolls on, for one
/// more screen (`short`) or two (`long`), and the entrances inside it play in turn. It exists
/// only where its motion plays: motion wanted, scroll-driven animation supported, the screen
/// at least the tablet screen wide AND as tall (a phone, or a keyboard that shortens the
/// screen, lets it go: the section is then an ordinary section).
///
/// The block sticks by its BOTTOM edge, at the end of its section, and is at least a screen
/// (below a header that stays, `--stay-offset`) high. A sticky block cannot rise above its
/// section, so a scene that fits is held in place, and a taller one scrolls on until its own
/// bottom meets the screen's, so no part of it is hidden whatever its height.
///
/// Keyboard focus on anything but a text field lets the scene go (`:focus-visible`, which a
/// mouse press does not set, so a click is never lost to a section that shrinks), and ends the
/// entrances (finished state) so a focused step is never invisible. A text field keeps the
/// hold: a click into it must not move it.
fn hold_css(scales: &Scales, steps: &BTreeSet<&str>, helds: &BTreeSet<String>) -> String {
    if steps.is_empty() {
        return String::new();
    }
    let t = scales.screen.tablet.as_str();
    let mut inner = String::from(
        "section[data-hold]{view-timeline:--karb-hold block;display:flex;flex-direction:column}",
    );
    for (step, screens) in [("short", 200), ("long", 300)] {
        if steps.contains(step) {
            inner += &format!("section[data-hold=\"{step}\"]{{min-block-size:{screens}svh}}");
        }
    }
    inner += "section[data-hold]>.block{position:sticky;inset-block-end:0;margin-block-start:auto;min-block-size:calc(100svh - var(--stay-offset,0px))}";
    inner.extend(helds.iter().map(String::as_str));
    inner += "section[data-hold]:has(:focus-visible:not(input,textarea,select)){min-block-size:0}section[data-hold]:has(:focus-visible:not(input,textarea,select))>.block{position:static}section[data-hold]:has(:focus-visible) .block{animation:none}";
    format!(
        "@media (prefers-reduced-motion:no-preference) and (min-width:{t}) and (min-height:{t}){{@supports (animation-timeline:view()){{{inner}}}}}"
    )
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
    /// A block's place (kind `place`) at a screen: `decl` holds the
    /// declarations. Written for the block's id under both of its possible
    /// parents, so the one rule serves a block in a section and one in a container.
    Place {
        id: &'a str,
        screen: &'static str,
        decl: &'static str,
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
    /// A block with both `hover: glow` and a shadow: the ring is added to
    /// the shadow, not put in its place.
    Glow {
        id: &'a str,
        shadow: &'static str,
        nested: bool,
    },
    /// A compact form standing inside a container, once per page.
    CompactFormInColumn,
    /// A section that holds its one block (`hold`): one set of rules per step.
    Hold { step: &'static str },
    /// The `nth` of `of` entering blocks inside a held section: it plays in its equal
    /// share of the held stretch instead of following its own arrival.
    Held { id: &'a str, nth: usize, of: usize },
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
            // The slider: one slide in view, with the theme's card corners. Where the
            // browser draws arrows the slide is shown whole; where it does not, about 8%
            // of the next one shows so a visitor can see there is more. `columns` is ignored.
            ".l-rail[data-variant=\"slider\"]{grid-auto-columns:round(down,calc((100% - var(--space-gap-stack)) / 1.08),1px);scrollbar-width:none}",
            ".l-rail[data-variant=\"slider\"]>.block{min-block-size:clamp(18rem,60svh,36rem);max-block-size:70svh;border-radius:var(--radius-card);overflow:hidden}",
            // A picture directly in a slide fills what is left under the heading and keeps its own shape.
            ".l-rail[data-variant=\"slider\"]>.block>.figure{flex:1 1 0;min-block-size:0;display:flex;margin:0}.l-rail[data-variant=\"slider\"]>.block>.figure .media{inline-size:100%;block-size:100%;aspect-ratio:auto;object-fit:contain;background:transparent;border-radius:0}",
            // A picture that is itself a slide, its caption under it: the picture fills the
            // tile above the caption, cropped to fit, with no veil on it.
            ".l-rail[data-variant=\"slider\"]>.figure{display:flex;flex-direction:column;margin:0}.l-rail[data-variant=\"slider\"]>.figure .media{flex:1 1 0;min-block-size:0;inline-size:100%;block-size:100%;aspect-ratio:auto;object-fit:cover}.l-rail[data-variant=\"slider\"]>.figure figcaption{padding:var(--space-gap-inline) var(--space-inset-card)}",
            "@media (prefers-reduced-motion:no-preference){.l-rail[data-variant=\"slider\"]{scroll-behavior:smooth}}",
            // Dots: the browser's own scroll markers, real focusable controls, one
            // for each tile, named by their number; none for a single tile.
            "@supports selector(::scroll-marker){.l-rail[data-dots]{scroll-marker-group:after;counter-reset:slide;--dot-off:var(--color-border-strong);--dot-on:var(--color-text-brand)}.l-rail[data-dots]::scroll-marker-group{display:flex;justify-content:center;flex-wrap:wrap;gap:0;padding-block:var(--space-gap-inline)}.l-rail[data-dots]>.block{counter-increment:slide}.l-rail[data-dots]>.block::scroll-marker{content:\"\" / counter(slide);inline-size:1.75rem;block-size:1.75rem;border:0;border-radius:50%;background:radial-gradient(circle,var(--dot,var(--dot-off)) 0 .3rem,transparent calc(.3rem + 1px));cursor:pointer}.l-rail[data-dots]>.block::scroll-marker:target-current{--dot:var(--dot-on)}.l-rail[data-dots]>.block::scroll-marker:focus-visible{outline:2px solid var(--color-border-focus,currentColor);outline-offset:-2px}.l-rail[data-dots]:not(:has(>:nth-child(2)))::scroll-marker-group{display:none}}",
        ],
        // A slider directly in a full-width section is as wide as the screen allows, up to
        // 72rem, centred, as the stage is; `cqi` is `main`'s own width.
        "rail_slider" => &[
            "main{container-type:inline-size}",
            "main>section[data-width=\"full\"]>.block.l-rail[data-variant=\"slider\"]{inline-size:min(100cqi - 2 * var(--space-inset-card),72rem);margin-inline:calc((100% - min(100cqi - 2 * var(--space-inset-card),72rem))/2)}",
        ],
        "box" => &[
            RESET,
            ".l-box{display:flex;flex-direction:column;gap:var(--space-gap-stack);padding-block:var(--space-inset-card);padding-inline:var(--space-inset-card)}",
        ],
        "divider" => {
            &[".l-divider{border:0;border-block-start:1px solid var(--color-border-default)}"]
        }
        "paragraph" => &[".l-paragraph{margin:0}"],
        "icon" => &[".l-icon{display:inline-flex;line-height:1}"],
        // The `facts` block; `rows` goes side by side from the tablet screen up.
        "facts" => &[
            ".facts-list{display:grid;gap:var(--space-gap-inline);margin-block:0}",
            ".facts-list>div{min-inline-size:0;overflow-wrap:anywhere}",
            ".facts-list dt{color:var(--color-text-muted)}",
            ".facts-list dd{margin-inline:0}",
            ".facts-list a{display:inline-flex;align-items:center;min-block-size:var(--size-touch)}",
        ],
        // The one-line look of `facts`, only on a page that uses it.
        "facts_line" => &[
            // The one-line look: facts start at the reading start and wrap there. Each fact
            // carries a dot before it, drawn outside its own start edge, in the room the fact
            // before it leaves at its end; the list clips what is outside its own box, so the
            // dot before the first fact of any row is cut, and no dot ever ends or starts a line.
            ".facts-list.facts-line{display:flex;flex-wrap:wrap;justify-content:flex-start;gap:.25rem 0;overflow:hidden;padding-block:.125rem}",
            ".facts-line>div{display:flex;align-items:baseline;gap:.4rem;position:relative;padding-inline-end:1.25rem}",
            ".facts-line>div::before{content:\"\";position:absolute;inset-inline-start:-.75rem;inset-block-start:50%;inline-size:.25rem;block-size:.25rem;border-radius:50%;background:var(--color-border-strong);translate:0 -50%}",
            ".facts-line dd{font-weight:700}",
        ],
        // The cells look of `facts`, only on a page that uses it.
        "facts_cells" => &[
            ".facts-list.facts-cells{gap:var(--space-gap-stack);grid-template-columns:repeat(auto-fit,minmax(min(100%,max(12rem,22%)),1fr))}",
        ],
        // A brand button (ADR 0035's step names only). Its face takes the
        // brand band's derived, contrast-checked pair through `data-band`,
        // while the link keeps its surroundings' focus ring and edge. On a
        // brand band the pair is swapped, so the button still stands out;
        // the nearest band decides.
        "button_brand" => &[
            ".btn.btn-brand{align-items:stretch;padding-inline:0;background:transparent;border-color:var(--color-text-brand)}",
            ".btn-brand>.btn-brand-face{display:flex;flex:1;align-items:center;justify-content:center;padding-inline:1.4rem;border-radius:inherit;background:var(--brand-button-fill,var(--color-surface-page));color:var(--brand-button-text,var(--color-text-default))}",
            "[data-band='brand']:not(.btn-brand-face){--brand-button-fill:var(--color-text-default);--brand-button-text:var(--color-surface-page)}",
            "[data-band]:not([data-band='brand']){--brand-button-fill:initial;--brand-button-text:initial}",
        ],
        // Numbered steps lit by the scroll. `--lit` is 1 at rest, so where the browser cannot
        // follow the scroll, with reduced motion and in print every step is lit.
        "steps" => &[
            "@property --lit{syntax:'<number>';inherits:true;initial-value:1}",
            ".l-steps{list-style:none;margin-inline:0;padding:0;display:grid;gap:0;counter-reset:step}",
            ".l-steps>li{--g:1.5rem;position:relative;display:grid;grid-template-columns:2.25rem minmax(0,1fr);column-gap:1rem;padding-block-end:var(--g);counter-increment:step;min-inline-size:0}",
            ".l-steps>li:last-child{padding-block-end:0}",
            ".step-badge{box-sizing:border-box;inline-size:2.25rem;block-size:2.25rem;border-radius:50%;display:grid;place-items:center;font-weight:700;line-height:1;border:2px solid color-mix(in srgb,var(--color-border-strong),var(--color-text-brand) calc(var(--lit) * 100%));background:color-mix(in srgb,transparent,var(--color-text-brand) calc(var(--lit) * 100%));color:color-mix(in srgb,var(--color-text-default),var(--color-surface-page) calc(var(--lit) * 100%))}",
            ".step-badge::before{content:counter(step,decimal)}",
            ".step-badge:dir(rtl)::before{content:counter(step,persian)}",
            ".step-title{display:block;font-weight:700;color:color-mix(in srgb,var(--color-text-muted),var(--color-text-default) calc(var(--lit) * 100%))}",
            ".step-text{margin:.25rem 0 0;color:color-mix(in srgb,var(--color-text-muted),var(--color-text-default) calc(var(--lit) * 100%))}",
            ".l-steps>li:not(:last-child)::before{content:\"\";position:absolute;inset-inline-start:calc(1.125rem - 1px);inset-block:2.25rem 0;inline-size:2px;background:var(--color-border-default)}",
            ".l-steps>li:not(:last-child)::after{content:\"\";position:absolute;inset-inline-start:calc(1.125rem - 1px);inset-block:2.25rem 0;inline-size:2px;background:var(--color-text-brand);transform-origin:top;transform:scaleY(var(--lit))}",
        ],
        // `background-color` only, never `background`: a blend surface is
        // drawn as a background image, which these rules must not reset.
        // A page's primitive rules are written sorted, not in this order: each
        // rule that overrides another is the more specific one.
        "badge" => &[
            ".l-badge{display:flex;align-items:center;justify-content:center;box-sizing:border-box;inline-size:fit-content;block-size:fit-content;min-block-size:2em;padding-block:0;padding-inline:var(--space-gap-stack);border:2px solid transparent;border-radius:var(--radius-pill);background-color:var(--color-surface-inverse);background-origin:border-box;color:var(--color-text-on-inverse);font-weight:700;text-decoration:none}",
            ".l-badge[data-band]{background-color:var(--color-surface-page);color:var(--color-text-default)}",
            ".block.l-badge.l-badge-number{min-inline-size:2.5em;min-block-size:2.5em;padding-inline:0;font-variant-numeric:tabular-nums}",
            ".block.l-badge.l-badge-sticker{min-block-size:3em;padding-inline:var(--space-inset-card);font-family:var(--font-heading);font-size:var(--font-size-lg)}",
            ".l-badge[data-fill=\"outline\"]{background-color:transparent;color:inherit;border-color:var(--color-border-strong)}",
            ".l-badge[data-band][data-fill=\"outline\"]{border-color:var(--color-surface-page)}",
            // A blend is still painted under an outline, so its own text colour stays.
            ".l-badge[data-band^=\"blend\"][data-fill=\"outline\"]{color:var(--color-text-default)}",
            ".block.l-badge[data-fill=\"half\"]{display:grid;align-items:stretch;grid-template-columns:1fr 1fr;padding-inline:0;overflow:hidden;background-color:transparent;border-color:var(--color-surface-inverse)}",
            ".l-badge[data-band][data-fill=\"half\"]{border-color:var(--color-surface-page)}",
            ".l-badge[data-fill=\"half\"]>span{display:flex;align-items:center;justify-content:center;padding-inline:var(--space-gap-stack);background-color:var(--color-surface-inverse);color:var(--color-text-on-inverse)}",
            ".l-badge[data-band][data-fill=\"half\"]>span{background-color:var(--color-surface-page);color:var(--color-text-default)}",
            ".l-badge[data-fill=\"half\"]::after{content:\"\"}",
        ],
        "drawing" => &[
            ".drawing{display:block;inline-size:100%;max-block-size:80svh;stroke-linecap:round;stroke-linejoin:round}\
.drawing .dr-line{stroke:var(--color-border-strong)}\
.drawing .dr-ink{stroke:var(--color-text-default);fill:var(--color-text-default)}\
.drawing .dr-accent{stroke:var(--color-accent-edge);fill:var(--color-accent-edge)}\
.drawing .dr-soft{fill:var(--color-surface-raised)}\
.drawing .dr-brand{stroke:var(--color-text-brand)}\
.drawing [fill=\"none\"]{fill:none}.drawing [stroke=\"none\"]{stroke:none}",
        ],
        // A device drawn around a picture of a site: sizes are the site's own steps.
        "frame" => &[
            RESET,
            ".l-frame{display:flex;flex-direction:column;align-items:stretch;min-inline-size:0}",
            ".frame-device{box-sizing:border-box;max-inline-size:100%;min-inline-size:0;overflow:hidden;background:var(--color-surface-raised);color:var(--color-text-default);border:1px solid var(--color-border-strong);border-radius:var(--radius-card)}",
            ".frame-bar{display:flex;align-items:center;gap:var(--space-gap-inline);padding:var(--space-gap-inline) var(--space-inset-card);background:var(--color-surface-sunken);border-block-end:1px solid var(--color-border-default)}",
            ".frame-dots{display:inline-flex;gap:calc(var(--space-gap-inline)/2)}",
            ".frame-dots i{inline-size:var(--space-gap-inline);block-size:var(--space-gap-inline);border-radius:var(--radius-pill);background:var(--color-border-strong)}",
            ".frame-address{flex:1 1 0;min-inline-size:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;text-align:center;font-size:var(--font-size-sm);color:var(--color-text-muted);background:var(--color-surface-raised);border-radius:var(--radius-pill);padding-inline:var(--space-inset-card)}",
            ".frame-screen{display:flex;flex-direction:column;gap:var(--space-gap-stack);padding:var(--space-inset-card);min-inline-size:0;overflow:hidden;pointer-events:none;user-select:none}",
            ".frame-screen>.block{margin-block:0;max-inline-size:100%}",
            // A screenshot in a device keeps its own shape, not the site's 4:3 crop.
            ".frame-screen .media{display:block;inline-size:100%;block-size:auto;aspect-ratio:auto;border-radius:0}",
            ".l-frame[data-variant=\"phone\"] .frame-device{inline-size:min(100%,20rem);border:var(--space-gap-inline) solid var(--color-border-strong);border-radius:calc(var(--radius-card)*2)}",
            // A phone stands in the middle of its column unless `align` places it.
            ".l-frame[data-variant=\"phone\"]:not([data-align]) .frame-device{margin-inline:auto}",
            ".frame-notch{display:block;inline-size:30%;block-size:var(--space-gap-inline);margin-inline:auto;background:var(--color-border-strong);border-end-start-radius:var(--radius-control);border-end-end-radius:var(--radius-control)}",
        ],
        // Several frames on one stage (`stage`): positions are logical (inset-inline-start),
        // the fan's numbers (17.5% between frames, 5 degrees and 5% a step) are the platform's.
        "stage" => &[
            ".l-stage{position:relative;min-inline-size:0;container-type:inline-size}",
            // The floor is as tall as the middle frame (in the flow) plus room for the
            // lowest drop and the lean of the outer frames: measured in the stage's own width.
            ".stage-floor{position:relative;inline-size:100%;padding-block:1.5cqi 10.5cqi;--s:1}",
            ".stage-floor:dir(rtl){--s:-1}",
            ".l-stage .stage-item{position:absolute;inset-block-start:calc(1.5cqi + var(--ad) * 3cqi);inset-inline-start:calc(39.5% + var(--d) * 17.5%);inline-size:21%;z-index:calc(10 - var(--ad));rotate:calc(var(--d) * 5deg * var(--s))}",
            ".l-stage .stage-item[data-d=\"0\"]{position:relative;inset:auto;margin-inline:auto}",
        ],
        // The stage's stripes: hard-edged skewed bands behind the frames, one for each frame in
        // its tone; with `choose` the chosen frame's band is the strong one.
        "stage_stripes" => &[
            ".stage-stripes{position:absolute;inset:8% 0 6%;display:flex;transform:skewX(-10deg);pointer-events:none}",
            ".stage-stripes i{flex:1;background-color:var(--color-surface-page);transform-origin:bottom}",
            ".l-stage[data-choose] .stage-stripes i{opacity:.55}",
            ".l-stage:has(input[value=\"0\"]:checked) .stage-stripes i:nth-child(1){opacity:1}.l-stage:has(input[value=\"1\"]:checked) .stage-stripes i:nth-child(2){opacity:1}.l-stage:has(input[value=\"2\"]:checked) .stage-stripes i:nth-child(3){opacity:1}.l-stage:has(input[value=\"3\"]:checked) .stage-stripes i:nth-child(4){opacity:1}.l-stage:has(input[value=\"4\"]:checked) .stage-stripes i:nth-child(5){opacity:1}",
        ],
        // The visitor's choice on a stage (`choose`).
        "stage_choose" => &[
            // The visitor's choice (`choose`): chips are a native radio group; the chosen frame
            // is the one in front (`--k`), its ground and sentence show. CSS only.
            ".l-stage .stage-item[data-i=\"0\"]{--i:0}.l-stage .stage-item[data-i=\"1\"]{--i:1}.l-stage .stage-item[data-i=\"2\"]{--i:2}.l-stage .stage-item[data-i=\"3\"]{--i:3}.l-stage .stage-item[data-i=\"4\"]{--i:4}.l-stage[data-mid=\"0\"]{--k:0;--m:0}.l-stage[data-mid=\"1\"]{--k:1;--m:1}.l-stage[data-mid=\"2\"]{--k:2;--m:2}.l-stage[data-choose]:has(input[value=\"0\"]:checked){--k:0}.l-stage[data-choose]:has(input[value=\"1\"]:checked){--k:1}.l-stage[data-choose]:has(input[value=\"2\"]:checked){--k:2}.l-stage[data-choose]:has(input[value=\"3\"]:checked){--k:3}.l-stage[data-choose]:has(input[value=\"4\"]:checked){--k:4}.l-stage[data-count=\"1\"]{--n:1}.l-stage[data-count=\"2\"]{--n:2}.l-stage[data-count=\"3\"]{--n:3}.l-stage[data-count=\"4\"]{--n:4}.l-stage[data-count=\"5\"]{--n:5}",
            ".stage-sr{position:absolute;inline-size:1px;block-size:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap}",
            ".stage-chips{display:flex;flex-wrap:wrap;justify-content:center;gap:var(--space-gap-inline);border:0;padding:0;margin:0 0 var(--space-gap-stack);min-inline-size:0}",
            ".stage-chip{position:relative;display:inline-flex;align-items:center;min-block-size:44px;padding-inline:var(--space-gap-stack);border:2px solid transparent;border-radius:var(--radius-pill);background-color:var(--color-surface-raised);color:var(--color-text-default);cursor:pointer;opacity:.85}",
            ".stage-chip[data-band]{background-color:var(--color-surface-page)}",
            ".stage-chip input{position:absolute;inset:0;margin:0;opacity:0;inline-size:100%;block-size:100%;cursor:pointer}",
            ".stage-chip:has(input:checked){border-color:var(--color-text-default);font-weight:700;opacity:1}",
            ".stage-chip:has(input:focus-visible){outline:3px solid var(--color-border-focus,currentColor);outline-offset:2px}",
            ".stage-ground{position:absolute;inset:0;border-radius:var(--radius-card);background-color:var(--color-surface-page);opacity:0;pointer-events:none}",
            ".stage-notes{margin-block-start:var(--space-gap-stack);text-align:center}",
            ".stage-note{display:none;margin:0 auto;max-inline-size:36rem;padding:var(--space-gap-stack) var(--space-inset-card);border-radius:var(--radius-card);background-color:var(--color-surface-raised);color:var(--color-text-default)}",
            ".stage-note[data-band]{background-color:var(--color-surface-page)}",
            ".l-stage:has(input[value=\"0\"]:checked) .stage-note[data-i=\"0\"]{display:block}.l-stage:has(input[value=\"1\"]:checked) .stage-note[data-i=\"1\"]{display:block}.l-stage:has(input[value=\"2\"]:checked) .stage-note[data-i=\"2\"]{display:block}.l-stage:has(input[value=\"3\"]:checked) .stage-note[data-i=\"3\"]{display:block}.l-stage:has(input[value=\"4\"]:checked) .stage-note[data-i=\"4\"]{display:block}",
            ".l-stage:has(input[value=\"0\"]:checked) .stage-ground[data-i=\"0\"],.l-stage:has(input[value=\"0\"]:checked) .stage-note[data-i=\"0\"]{opacity:1}.l-stage:has(input[value=\"1\"]:checked) .stage-ground[data-i=\"1\"],.l-stage:has(input[value=\"1\"]:checked) .stage-note[data-i=\"1\"]{opacity:1}.l-stage:has(input[value=\"2\"]:checked) .stage-ground[data-i=\"2\"],.l-stage:has(input[value=\"2\"]:checked) .stage-note[data-i=\"2\"]{opacity:1}.l-stage:has(input[value=\"3\"]:checked) .stage-ground[data-i=\"3\"],.l-stage:has(input[value=\"3\"]:checked) .stage-note[data-i=\"3\"]{opacity:1}.l-stage:has(input[value=\"4\"]:checked) .stage-ground[data-i=\"4\"],.l-stage:has(input[value=\"4\"]:checked) .stage-note[data-i=\"4\"]{opacity:1}",
            ".l-stage .stage-item .l-frame{display:block}",
            ".l-stage .stage-item .l-frame[data-variant=\"phone\"] .frame-device{inline-size:100%;margin-inline:0}",
            ".l-stage .stage-item .frame-screen{padding:0;gap:0}",
            ".l-stage [data-d=\"-4\"]{--d:-4;--ad:4}.l-stage [data-d=\"-3\"]{--d:-3;--ad:3}.l-stage [data-d=\"-2\"]{--d:-2;--ad:2}.l-stage [data-d=\"-1\"]{--d:-1;--ad:1}.l-stage [data-d=\"0\"]{--d:0;--ad:0}.l-stage [data-d=\"1\"]{--d:1;--ad:1}.l-stage [data-d=\"2\"]{--d:2;--ad:2}.l-stage [data-d=\"3\"]{--d:3;--ad:3}.l-stage [data-d=\"4\"]{--d:4;--ad:4}",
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
        // The children of a grid in reverse (the Nth child takes order -N, so the last comes first),
        // or back in the written order; up to eight children.
        ("flow", "reverse") => {
            return Some(
                (1..=8)
                    .map(|n| format!("{sel}>:nth-child({n}){{order:-{n}}}"))
                    .collect(),
            );
        }
        ("flow", "normal") => return Some(vec![format!("{sel}>:nth-child(n){{order:0}}")]),
        ("pad", s) => format!("padding-block:{0};padding-inline:{0}", space(s)?),
        ("radius", "none") => "border-radius:0".to_owned(),
        ("radius", "control" | "card" | "pill") => format!("border-radius:var(--radius-{step})"),
        ("shadow", s) => return shadow_rules(s, sel),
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
    let mut glows = BTreeSet::new();
    let (mut holds, mut helds) = (BTreeSet::new(), BTreeSet::new());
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
                if let Some(cue) = link_cue(&sel, step).filter(|_| key == "hover") {
                    blocks.insert(cue);
                } else if MOTION_KEYS.contains(&key) {
                    motion(&sel, key, step);
                } else {
                    blocks.extend(rule(sel, key, step));
                }
            }
            StyleUse::Block { .. } => {}
            StyleUse::Nested { id, key, step } if id_ok(id) => {
                let sel = format!(".l>.block[id=\"{id}\"]");
                if let Some(cue) = link_cue(&sel, step).filter(|_| key == "hover") {
                    nested.insert(cue);
                } else if MOTION_KEYS.contains(&key) {
                    motion(&sel, key, step);
                } else {
                    nested.extend(rule(sel, key, step));
                }
            }
            StyleUse::Nested { .. } => {}
            StyleUse::Place { id, screen, decl } if id_ok(id) => {
                let group = match screen {
                    "tablet" => &mut tablet,
                    "desktop" => &mut desktop,
                    _ => &mut base,
                };
                group.insert(format!(
                    "section>.block[id=\"{id}\"],.l>.block[id=\"{id}\"]{{{decl}}}"
                ));
            }
            StyleUse::Place { .. } => {}
            StyleUse::Hold { step } => {
                holds.insert(step);
            }
            StyleUse::Held { id, nth, of } if id_ok(id) && of > 0 => {
                helds.insert(held_rule(id, nth, of));
            }
            StyleUse::Held { .. } => {}
            StyleUse::Glow { id, shadow, nested } => {
                let parent = if nested { ".l" } else { "section" };
                if let Some(value) = shadow_value(shadow).filter(|_| id_ok(id) && shadow != "none")
                {
                    glows.insert(format!(
                        "@media (hover:hover){{{parent}>.block[id=\"{id}\"][data-shadow]:hover{{box-shadow:0 0 0 2px var(--color-accent-edge),{value}}}}}"
                    ));
                }
            }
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
            StyleUse::Primitive { type_ } => {
                prims.extend(primitive(type_).iter().copied());
                if type_ == "facts" {
                    tablet.insert(".facts-rows>div{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;column-gap:var(--space-gap-stack)}".to_owned());
                }
            }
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
                if !["stack", "grid", "box", "rail", "frame"].contains(&type_) {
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
    // Below the tablet screen a stage is a snapping row (see below).
    // Keep the phone row exactly the screen's width, padded inside, with no negative end
    // margin and no extra end space: in right to left, when the scroller's box or its end
    // space went past the screen edge, Chrome marked the LAST dot as current at first load
    // and kept it there (read from the computed `::scroll-marker` of each slide); with the
    // row as wide as the screen and the padding inside it, the first dot is current.
    // Found again on a slider whose slides are pictures: when a slide's width was a fraction
    // of a pixel (the share of the row minus the gap, divided by 1.08) the last dot was current
    // in right to left and stayed there, whatever the padding; the same row with whole-pixel
    // slide widths gave the first dot, so the width is rounded down to a pixel.
    // The slider's arrows, where the browser draws them and the screen is a tablet or wider,
    // sit over the slide's two sides, centred, 44 px, and the slide is then shown whole; on a
    // phone there are none (a swipe and the dots do the work) and about 8% of the next slide shows.
    if uses.contains(&StyleUse::Primitive {
        type_: "rail_slider",
    }) {
        let t = scales.screen.tablet.as_str();
        out += &format!(
            "@media (min-width:{t}){{@supports selector(::scroll-button(*)){{.l-rail[data-variant=\"slider\"]{{grid-auto-columns:100%;anchor-name:--slider}}.l-rail[data-variant=\"slider\"]::scroll-button(*){{position:absolute;position-anchor:--slider;inset-block-start:anchor(center);translate:0 -50%;margin:0;z-index:2;min-inline-size:44px;min-block-size:44px}}.l-rail[data-variant=\"slider\"]::scroll-button(inline-start){{inset-inline-start:calc(anchor(start) + .75rem)}}.l-rail[data-variant=\"slider\"]::scroll-button(inline-end){{inset-inline-end:calc(anchor(end) + .75rem)}}}}}}@media not all and (min-width:{t}){{.l-rail[data-variant=\"slider\"]::scroll-button(*){{content:none}}.l-rail[data-variant=\"slider\"]{{margin-inline:calc(-1 * var(--space-inset-card));padding-inline:var(--space-inset-card);scroll-padding-inline:var(--space-inset-card)}}main>section[data-width=\"full\"]>.block.l-rail[data-variant=\"slider\"]{{inline-size:auto;margin-inline:0}}}}"
        );
    }
    if uses.contains(&StyleUse::Primitive { type_: "stage" }) {
        // In a full-width section the stage is as wide as the screen allows, up
        // to 72rem, centred; elsewhere it keeps the page's column. `cqi` is
        // `main`'s own width, so a scrollbar cannot make the page scroll sideways.
        out += "main{container-type:inline-size}main>section[data-width=\"full\"]>.block.l-stage{inline-size:min(100cqi - 2 * var(--space-inset-card),72rem);margin-inline:calc((100% - min(100cqi - 2 * var(--space-inset-card),72rem))/2)}";
        out += &format!(
            // Below the tablet screen the stage is a snapping row of the frames,
            // upright, the middle one first (drawn first; the reading order stays the document's).
            "@media not all and (min-width:{}){{.l-stage{{margin-inline:calc(-1 * var(--space-inset-card))}}main>section[data-width=\"full\"]>.block.l-stage{{inline-size:auto;margin-inline:0}}.l-stage .stage-floor{{display:grid;grid-auto-flow:column;grid-auto-columns:min(78%,20rem);gap:var(--space-gap-stack);padding:0 var(--space-inset-card);scroll-padding-inline:var(--space-inset-card);overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:inline mandatory;scrollbar-width:none}}.l-stage .stage-item,.l-stage .stage-item[data-d=\"0\"]{{position:relative;inset:auto;inline-size:auto;margin:0;rotate:none;scroll-snap-align:start}}.l-stage .stage-item[data-d=\"0\"]{{order:-1}}}}",
            scales.screen.tablet.as_str()
        );
        if uses.contains(&StyleUse::Primitive {
            type_: "stage_stripes",
        }) {
            // The stripes are for the fan: not drawn on a phone.
            out += &format!(
                "@media not all and (min-width:{}){{.l-stage .stage-stripes{{display:none}}}}",
                scales.screen.tablet.as_str()
            );
        }
        if uses.contains(&StyleUse::Primitive {
            type_: "stage_choose",
        }) {
            // With `choose`, on a tablet or wider every frame is placed by its distance to the
            // chosen one (`--k`), all absolutely, on a floor of a fixed shape, so a choice moves them.
            let t = scales.screen.tablet.as_str();
            out += &format!(
                "@media (min-width:{t}){{.l-stage[data-choose] .stage-floor{{aspect-ratio:2/.9;padding:0}}.l-stage[data-choose] .stage-notes{{margin-block-start:calc(var(--space-gap-stack) * 4.5)}}.l-stage[data-choose] .stage-item,.l-stage[data-choose] .stage-item[data-d=\"0\"]{{--d:calc(mod(var(--i) - var(--k) + var(--m) + var(--n), var(--n)) - var(--m));--ad:max(var(--d),-1 * var(--d));position:absolute;margin:0;inset-block-start:calc(1.5cqi + var(--ad) * 3cqi);inset-inline-start:calc(39.5% + var(--d) * 17.5%);inline-size:21%;z-index:calc(10 - var(--ad));rotate:calc(var(--d) * 5deg * var(--s))}}}}"
            );
            // On a phone a stage that lets the visitor choose shows the chosen frame alone, upright
            // and whole, and the chips reach the others (a snapping row would keep the old frame
            // in view after a choice: Chrome re-snaps to the element it had); no grounds.
            out += &format!(
                "@media not all and (min-width:{t}){{.l-stage[data-choose] .stage-floor{{display:block;overflow:visible;padding:0}}.l-stage[data-choose] .stage-item,.l-stage[data-choose] .stage-item[data-d=\"0\"]{{display:none;inline-size:min(100%,20rem);margin-inline:auto;order:0}}.l-stage .stage-ground{{display:none}}.l-stage[data-choose] .stage-chips{{flex-wrap:nowrap;justify-content:flex-start;overflow-x:auto;scrollbar-width:none;margin-inline:calc(-1 * var(--space-inset-card));padding-inline:var(--space-inset-card);scroll-padding-inline:var(--space-inset-card)}}.l-stage[data-choose] .stage-chips::-webkit-scrollbar{{display:none}}.l-stage[data-choose] .stage-chip{{flex:none}}.l-stage[data-choose]{{margin-inline:0}}main>section[data-width=\"full\"]>.block.l-stage[data-choose]{{inline-size:auto;margin-inline:var(--space-inset-card)}}.l-stage[data-choose]:has(input[value=\"0\"]:checked) .stage-item[data-i=\"0\"]{{display:block}}.l-stage[data-choose]:has(input[value=\"1\"]:checked) .stage-item[data-i=\"1\"]{{display:block}}.l-stage[data-choose]:has(input[value=\"2\"]:checked) .stage-item[data-i=\"2\"]{{display:block}}.l-stage[data-choose]:has(input[value=\"3\"]:checked) .stage-item[data-i=\"3\"]{{display:block}}.l-stage[data-choose]:has(input[value=\"4\"]:checked) .stage-item[data-i=\"4\"]{{display:block}}}}"
            );
        }
    }
    if uses.contains(&StyleUse::Primitive { type_: "steps" }) {
        let t = scales.screen.tablet.as_str();
        // Four steps or fewer stand in a row on a wide screen; the line runs across.
        out += &format!(
            "@media (min-width:{t}){{.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"]){{grid-auto-flow:column;grid-auto-columns:minmax(0,1fr);column-gap:1.5rem}}.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"])>li{{display:block;padding-block-end:0}}.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"])>li:not(:last-child)::before,.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"])>li:not(:last-child)::after{{inset-block:calc(1.125rem - 1px) auto;inset-inline:3rem -1rem;inline-size:auto;block-size:2px}}.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"])>li:not(:last-child)::after{{transform-origin:left;transform:scaleX(var(--lit))}}.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"])>li:not(:last-child):dir(rtl)::after{{transform-origin:right}}.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"]) .step-body{{margin-block-start:.75rem}}}}"
        );
        if motion_on(scales) {
            // The browser follows the scroll: a step lights as it crosses a line a little below
            // the middle of the screen, and goes dark again when the visitor scrolls back. A row
            // of four lights one after another over the row's own passage.
            let mut row = String::new();
            for i in 0..4 {
                row += &format!(
                    ".l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"])>li[data-i=\"{i}\"]{{animation-timeline:--steps;animation-range:cover {}% cover {}%}}",
                    i * 10,
                    i * 10 + 10
                );
            }
            out += &format!(
                "@keyframes karb-lit{{from{{--lit:0}}to{{--lit:1}}}}@media screen and (prefers-reduced-motion:no-preference){{@supports (animation-timeline:view()){{.l-steps>li{{animation:karb-lit linear both;animation-timeline:view(block 0px 30%);animation-range:entry 0% entry 100%}}@media (min-width:{t}){{.l-steps:is([data-n=\"2\"],[data-n=\"3\"],[data-n=\"4\"]){{view-timeline:--steps block;view-timeline-inset:0px 30%}}{row}}}}}}}"
            );
        }
    }
    if motion_on(scales) {
        out.extend(frames);
        out.extend(enters);
        // After the entrances: the same weight, so the later rule wins.
        out.extend(openings);
        out.extend(sequences);
        out.extend(hovers);
        out += &hold_css(scales, &holds, &helds);
        if uses.contains(&StyleUse::Primitive {
            type_: "stage_stripes",
        }) {
            // The stripes grow in from the bottom, one after another, and fade with the choice.
            out += &format!(
                "@keyframes karb-stage-grow{{from{{transform:scaleY(0)}}}}@media (min-width:{}) and (prefers-reduced-motion:no-preference){{.l-stage .stage-stripes i{{transition:opacity .4s;animation:karb-stage-grow .6s cubic-bezier(.2,.8,.2,1) backwards}}.l-stage .stage-stripes i:nth-child(2){{animation-delay:.08s}}.l-stage .stage-stripes i:nth-child(3){{animation-delay:.16s}}.l-stage .stage-stripes i:nth-child(4){{animation-delay:.24s}}.l-stage .stage-stripes i:nth-child(5){{animation-delay:.32s}}}}",
                scales.screen.tablet.as_str()
            );
        }
        if uses.contains(&StyleUse::Primitive { type_: "stage" }) {
            out += STAGE_LOAD;
            // The fan's entrance is for the fan: tablet and wider.
            out += &format!(
                "@media (min-width:{}){{{STAGE_MOTION}}}",
                scales.screen.tablet.as_str()
            );
        }
        out.extend(glows);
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

/// The fan's one entrance: the side frames start behind the middle one,
/// upright and level, and settle once; the resting picture is the base state.
/// The stage's own opening, at load and never waiting for a scroll, in one order: the front
/// frame lands (at every width), then the fan opens (above), then the sentence appears
/// (`choose`); the stripes grow under all of it. Reduced motion: the resting picture.
const STAGE_LOAD: &str = "@keyframes karb-stage-land{from{opacity:0;translate:0 1.5rem;scale:.96}}@keyframes karb-stage-sentence{from{opacity:0}}\
@media (prefers-reduced-motion:no-preference){.l-stage .stage-item[data-d=\"0\"]{animation:karb-stage-land .5s cubic-bezier(.2,.8,.2,1) backwards}.l-stage .stage-notes{animation:karb-stage-sentence .4s ease-out .9s backwards}}";

const STAGE_MOTION: &str = "@keyframes karb-stage-fan{from{translate:calc(var(--d) * -83.33% * var(--s)) calc(var(--ad) * -6.7%);rotate:0deg}}\
@media (prefers-reduced-motion:no-preference){.l-stage .stage-item:not([data-d=\"0\"]){animation:karb-stage-fan 700ms ease-out .35s backwards}.l-stage[data-choose] .stage-item{transition:inset-inline-start .6s cubic-bezier(.2,.9,.25,1),inset-block-start .6s cubic-bezier(.2,.9,.25,1),rotate .6s cubic-bezier(.2,.9,.25,1)}.l-stage .stage-ground{transition:opacity .4s}}";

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

const MOTION_KEYS: [&str; 3] = karb_core::site::node::MOTION_STYLE;

/// Where a band would show a stripe of the page's own surface, it does not.
/// The band the page opens with starts directly under the header, of two
/// neighbouring bands (of any colour) the first gives up the room after it,
/// and a band the page ends with runs into the footer. A `light` band is the
/// page's own colour, so it keeps its room. Which section opens or ends the
/// page and which two are neighbours is worked out for each screen size, past
/// the sections that size hides. "" for a page with none of the three.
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
    let bottom = std::array::from_fn(|range| -> Option<bool> {
        let last = sections.iter().rfind(|s| shown(s, range))?;
        Some(painted(last.band).is_some())
    });
    css += &on_screens(&widths, bottom, "main{padding-block-end:0}");
    for (i, s) in sections.iter().enumerate() {
        if painted(s.band).is_none() {
            continue;
        }
        let joined = std::array::from_fn(|range| {
            let next = sections[i + 1..].iter().find(|n| shown(n, range));
            shown(s, range).then(|| next.is_none_or(|n| painted(n.band).is_some()))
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
        "@media not print{{@media not (forced-colors:active){{@supports ((-webkit-background-clip:text) or (background-clip:text)){{.tf{{--tf-dir:to right;padding-block:.15em;-webkit-box-decoration-break:clone;box-decoration-break:clone}}.tf:dir(rtl){{--tf-dir:to left}}.tf::selection{{background-color:var(--color-accent-default);color:var(--color-accent-on-accent);-webkit-text-fill-color:var(--color-accent-on-accent)}}{}}}}}}}",
        walk.rules
    )
}
