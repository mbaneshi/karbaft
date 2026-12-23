//! The drawings that ship with the theme move inside an `<img>`, where no script, no pause button
//! and no web font can reach them. These rules keep every one of them safe to show.
//!
//! A moving drawing has a `-still` sibling, its end frame. The stills of the treatments, the visit
//! steps and the route have no moving sibling: they are plain pictures.
//!
//! The trade drawings paint their own ground in their trade's colours. They are the short way until
//! the drawing block of #888, where a drawing takes the site's own colours. The tooth drawing
//! (#890) is the only one without a ground of its own, so it belongs on light, cream-like pages; a
//! version with its own ground can come later.

use std::{fs, path::Path};

use karb_core::theme::{Input, Mode, PRESETS, Rgb, contrast, derive};

/// Words an `animation:` shorthand may hold besides its times and the name of its keyframes.
const KEYWORDS: [&str; 6] = [
    "ease",
    "ease-in",
    "ease-out",
    "ease-in-out",
    "linear",
    "both",
];

/// What the last keyframe may say: each leaves the element as it is drawn without the animation.
const AT_REST: [&str; 5] = [
    "stroke-dasharray:1",
    "stroke-dashoffset:0",
    "fill-opacity:1",
    "transform:none",
    "transform:scale(1)",
];

/// Colours whose strokes and shapes carry the meaning: at least 3:1 on every ground.
const LINES: [&str; 3] = ["#17807e", "#c9573d", "#a87414"];

/// Pure decoration: `#fff` is the body of a tooth or a card inside a coloured outline, or a detail
/// on a darker shape; `#cfeae7` is a pale backdrop, lens tint, placeholder line or gleam. (The
/// faded roads of the route are a backdrop too, drawn in a line colour at low opacity.)
const DECORATION: [&str; 2] = ["#fff", "#cfeae7"];

/// The room drawing paints its own wall, floor and mirror, so the page's ground never shows.
const ROOM_WALL: &str = r##"<rect width="800" height="600" fill="#DDF0ED"/>"##;
const ROOM_GROUNDS: [&str; 3] = ["#ddf0ed", "#f6e3c9", "#fbf7f2"];
const ROOM_LINES: [&str; 2] = ["#0e4f5c", "#c9573d"];
/// Pure decoration in the room: wall, floor and furniture fills, the chair and plant, the
/// sparkles and the lamp light.
const ROOM_DECORATION: [&str; 7] = [
    "#fff", "#ddf0ed", "#f6e3c9", "#fbf7f2", "#1c8c8a", "#c98a12", "#f2b84b",
];

/// The trade drawings and the only colours each may use: the ground it paints first, then the two
/// colours on it, each at least 3:1 against that ground. The file names them once, in a comment.
const TRADES: [(&str, [&str; 3]); 4] = [
    ("plot-survey", ["#13211c", "#b6e63e", "#f2a93b"]),
    ("case-file", ["#f4eedd", "#22201c", "#7a1f2b"]),
    ("salon-tools", ["#4a1f4f", "#ffb49a", "#e8678a"]),
    ("phone-layers", ["#1f3fd6", "#c6f432", "#fff"]),
];

/// Every shipped picture as (file name, source). The drawing block's own drawings lie in the same
/// folder and keep other rules (they take the site's colours and are drawn in the page), which
/// `drawing_sources.rs` checks: `drawings.json` names them.
fn drawings() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/default/static/drawings");
    let blocks = fs::read_to_string(dir.join("../drawings.json")).expect("the block's drawings");
    let blocks: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&blocks).expect("a JSON object");
    let mut all = Vec::new();
    for entry in fs::read_dir(&dir).expect("the drawings folder") {
        let path = entry.expect("a folder entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name
            .strip_suffix(".svg")
            .is_some_and(|stem| blocks.contains_key(stem))
        {
            continue;
        }
        let svg = fs::read_to_string(&path).expect("readable drawing");
        all.push((name, svg));
    }
    assert!(!all.is_empty(), "no drawings found");
    all
}

/// A CSS time (`.6s`, `200ms`) in seconds.
fn seconds(word: &str) -> Option<f32> {
    let (number, per_second) = match word.strip_suffix("ms") {
        Some(number) => (number, 1000.0),
        None => (word.strip_suffix('s')?, 1.0),
    };
    if !number.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    number.parse::<f32>().ok().map(|time| time / per_second)
}

/// Seconds after which the movement of one `animation:` declaration is over: the latest duration
/// plus delay of its comma-separated parts. `None` for anything that could make it run longer or
/// end elsewhere: an iteration count, a direction, a third time, an unknown word.
fn ends_at(declaration: &str, svg: &str) -> Option<f32> {
    let mut latest = 0.0_f32;
    for part in declaration.split(',') {
        let mut times = Vec::new();
        for word in part.split_whitespace() {
            if let Some(time) = seconds(word) {
                times.push(time);
            } else if !KEYWORDS.contains(&word) && !svg.contains(&format!("@keyframes {word}{{")) {
                return None;
            }
        }
        if times.len() > 2 {
            return None;
        }
        latest = latest.max(times.iter().sum::<f32>());
    }
    Some(latest)
}

/// A drawing with its style block and class attributes taken out: what is left once every
/// animation is over.
fn end_frame(svg: &str) -> String {
    let mut out = svg.to_owned();
    if let (Some(from), Some(to)) = (out.find("<style>"), out.find("</style>")) {
        out.replace_range(from..to + "</style>".len(), "");
    }
    while let Some(from) = out.find(" class=\"") {
        let value = from + " class=\"".len();
        let Some(length) = out[value..].find('"') else {
            break;
        };
        out.replace_range(from..value + length + 1, "");
    }
    out.trim_end().to_owned()
}

#[test]
fn every_shipped_drawing_follows_the_rules() {
    let all = drawings();
    for (name, svg) in &all {
        let stem = name.strip_suffix(".svg").expect("only SVG files here");

        assert!(svg.len() <= 20 * 1024, "{name}: over 20 KB");
        for banned in [
            "<script",
            "<foreignObject",
            "<text",
            "<tspan",
            "<image",
            "<a ",
            "<animate",
            "<set ",
            "<!DOCTYPE",
            "<!ENTITY",
            "@import",
            "@font-face",
            "font-family",
            "infinite",
        ] {
            assert!(!svg.contains(banned), "{name}: contains {banned}");
        }
        for word in svg.split_whitespace() {
            assert!(
                !(word.starts_with("on") && word.contains("=\"")),
                "{name}: event attribute {word}"
            );
        }
        for reference in ["href=\"", "url("] {
            for after in svg.split(reference).skip(1) {
                assert!(
                    after.starts_with('#'),
                    "{name}: a reference leaves the file"
                );
            }
        }

        if stem.ends_with("-still") {
            assert!(
                !svg.contains("animation")
                    && !svg.contains("@keyframes")
                    && !svg.contains("<style"),
                "{name}: a still drawing moves"
            );
            continue;
        }
        assert!(
            svg.contains("prefers-reduced-motion:no-preference"),
            "{name}: no reduced-motion rule"
        );
        // Only the shorthand: a long-hand (delay, duration, count) would escape the count.
        assert!(
            !svg.contains("animation-"),
            "{name}: an animation long-hand"
        );
        assert_eq!(
            svg.matches("animation").count(),
            svg.matches("animation:").count(),
            "{name}: an animation the count cannot read"
        );
        for after in svg.split("animation:").skip(1) {
            let declaration = after.split([';', '}']).next().unwrap_or_default();
            assert!(
                ends_at(declaration, svg).is_some_and(|end| end <= 5.0),
                "{name}: animation:{declaration} may move for more than five seconds"
            );
        }
    }
}

#[test]
fn every_still_is_the_end_frame_of_its_moving_drawing() {
    let all = drawings();
    for (name, svg) in &all {
        let stem = name.strip_suffix(".svg").expect("only SVG files here");
        if stem.ends_with("-still") {
            continue;
        }
        let still = format!("{stem}-still.svg");
        let (_, still_svg) = all
            .iter()
            .find(|(other, _)| *other == still)
            .unwrap_or_else(|| panic!("{name}: no still sibling"));
        assert_eq!(
            end_frame(svg),
            end_frame(still_svg),
            "{name}: {still} draws something else"
        );
        // The elements match; the last keyframe must not move them away again.
        assert!(
            !svg.contains("100%{"),
            "{name}: write the last keyframe `to`"
        );
        for after in svg.split("to{").skip(1) {
            let last = after.split('}').next().unwrap_or_default();
            for declaration in last.split(';').filter(|d| !d.is_empty()) {
                assert!(
                    AT_REST.contains(&declaration),
                    "{name}: ends on {declaration}, not on the drawing"
                );
            }
        }
    }
}

/// A trade drawing holds to its own three colours and never leans on the page's ground.
fn check_trade(name: &str, svg: &str, colours: &[&str; 3]) {
    let comment = format!("<!-- colours: {} -->", colours.join(" "));
    assert!(
        svg.contains(&comment) && svg.matches("<!--").count() == 1,
        "{name}: name the colours once, as {comment}"
    );
    let [ground, lines @ ..] = colours;
    let first = svg
        .split("fill=\"")
        .nth(1)
        .and_then(|after| after.split('"').next());
    assert_eq!(first, Some(*ground), "{name}: paint the ground first");
    for attribute in ["fill=\"", "stroke=\""] {
        for after in svg.split(attribute).skip(1) {
            let colour = after.split('"').next().unwrap_or_default();
            assert!(
                colour == "none" || colours.contains(&colour),
                "{name}: {colour} is not one of its colours"
            );
        }
    }
    // `#fff` is the only short form in use; `Rgb::parse` takes six digits.
    let parse = |hex: &str| {
        let long = if hex == "#fff" { "#ffffff" } else { hex };
        Rgb::parse(long).expect("a hex colour")
    };
    for line in lines {
        let ratio = contrast(parse(line), parse(ground));
        assert!(
            ratio >= 3.0,
            "{name}: {line} on {ground} is {ratio:.2}, under 3:1"
        );
    }
    // A faded line is measured as it looks on the ground; only the map's grid and contour lines
    // are backdrop.
    let attribute = |element: &str, key: &str| -> Option<String> {
        let after = element.split(key).nth(1)?;
        after.split('"').next().map(str::to_owned)
    };
    for element in svg.split('<') {
        let Some(opacity) = attribute(element, "stroke-opacity=\"") else {
            continue;
        };
        if name.starts_with("plot-survey") && [".12", ".45"].contains(&opacity.as_str()) {
            continue;
        }
        let line = parse(&attribute(element, "stroke=\"").expect("a faded line has a colour"));
        let under = parse(ground);
        let share: f32 = opacity.parse().expect("an opacity");
        let mix = |top: u8, low: u8| {
            (f32::from(top) * share + f32::from(low) * (1.0 - share)).round() as u8
        };
        let seen = Rgb(
            mix(line.0, under.0),
            mix(line.1, under.1),
            mix(line.2, under.2),
        );
        let ratio = contrast(seen, under);
        assert!(
            ratio >= 3.0,
            "{name}: a line at {opacity} on {ground} is {ratio:.2}, under 3:1"
        );
    }
}

/// The grounds are the page, card and picture surfaces of every built-in brand, light and dark.
/// A custom brand pair and a coloured band are not covered.
#[test]
fn every_line_colour_stands_out_on_every_ground() {
    let mut grounds: Vec<(String, Rgb)> = Vec::new();
    for preset in PRESETS {
        let derived = derive(&Input::with_colors(preset.primary, preset.accent))
            .expect("a built-in preset derives");
        for mode in Mode::ALL {
            for surface in [
                "color.surface.page",
                "color.surface.raised",
                "color.surface.sunken",
            ] {
                grounds.push((
                    format!("{} {} {surface}", preset.id, mode.name()),
                    derived.modes[&mode].colors[surface],
                ));
            }
        }
    }
    let room: Vec<(String, Rgb)> = ROOM_GROUNDS
        .iter()
        .map(|hex| ((*hex).to_owned(), Rgb::parse(hex).expect("a hex colour")))
        .collect();

    for (name, svg) in &drawings() {
        // Colours are read from attributes only, so none may hide anywhere else.
        for banned in ["fill:", "stroke:", "stop-color", "fill='", "stroke='"] {
            assert!(!svg.contains(banned), "{name}: contains {banned}");
        }
        let stem = name.trim_end_matches(".svg").trim_end_matches("-still");
        if let Some((_, colours)) = TRADES.iter().find(|(trade, _)| *trade == stem) {
            check_trade(name, svg, colours);
            continue;
        }
        let (lines, decoration, on): (&[&str], &[&str], &[(String, Rgb)]) =
            if svg.contains(ROOM_WALL) {
                (&ROOM_LINES, &ROOM_DECORATION, &room)
            } else {
                (&LINES, &DECORATION, &grounds)
            };
        for attribute in ["fill=\"", "stroke=\""] {
            for after in svg.split(attribute).skip(1) {
                let colour = after
                    .split('"')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if colour == "none" || decoration.contains(&colour.as_str()) {
                    continue;
                }
                assert!(
                    lines.contains(&colour.as_str()),
                    "{name}: {colour} is neither a line colour nor named decoration"
                );
                let line = Rgb::parse(&colour).expect("a six-digit colour");
                for (ground, surface) in on {
                    let ratio = contrast(line, *surface);
                    assert!(
                        ratio >= 3.0,
                        "{name}: {colour} on {ground} is {ratio:.2}, under 3:1"
                    );
                }
            }
        }
    }
}
