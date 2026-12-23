//! The drawing sources (`design/drawings/`): their strict dialect, and the
//! two generated forms. `UPDATE_GOLDEN=1` writes the generated files from
//! the sources; without it a generated file that differs fails.

use std::{collections::BTreeMap, fs, path::PathBuf};

const ELEMENTS: [&str; 9] = [
    "svg", "g", "path", "circle", "ellipse", "rect", "line", "polyline", "polygon",
];
const GEOMETRY: [&str; 13] = [
    "d", "cx", "cy", "r", "rx", "ry", "x", "y", "width", "height", "x1", "y1", "x2",
];
const ROLES: [&str; 5] = ["line", "ink", "accent", "soft", "brand"];
const MOVES: [&str; 5] = ["draw", "fade", "rise", "pop", "swing"];
/// A drawing lasts five seconds at most at the slower pace.
const MAX_SOURCE: usize = 8 * 1024;
const MAX_FRAGMENT: usize = 6 * 1024;

struct Drawing {
    view_box: String,
    body: String,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One beat's length at each pace, in milliseconds, from the scales data.
fn pace(name: &str) -> u32 {
    let data = fs::read_to_string(root().join("design/tokens/site-scales.json")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&data).unwrap();
    u32::try_from(data["drawing_pace"][name].as_u64().expect("a pace")).unwrap()
}

fn number(v: &str, max: f32) -> bool {
    v.parse::<f32>().is_ok_and(|n| n >= 0.0 && n <= max)
}

/// Path data, point lists and transforms: digits, path letters and
/// punctuation, and the three transform words. No quote, no `url(`.
fn geometry(v: &str) -> bool {
    let words = v
        .replace("translate(", "(")
        .replace("scale(", "(")
        .replace("rotate(", "(");
    words
        .chars()
        .all(|c| c.is_ascii_digit() || " .,-()MmLlHhVvCcSsQqTtAaZz".contains(c))
}

/// One element's attributes checked, and written for the fragment.
fn element(name: &str, attrs: &[(String, String)], beats: u32) -> Result<String, String> {
    let bad = |what: &str| Err(format!("{name}: {what}"));
    if !ELEMENTS.contains(&name) {
        return bad("element not allowed");
    }
    let get = |k: &str| attrs.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    let mut classes = vec![];
    let mut out = format!("<{name}");
    for (k, v) in attrs {
        match k.as_str() {
            "id" | "data-flip" | "data-at" | "data-for" | "data-do" => {}
            "viewBox" if name == "svg" => {}
            "class" => {
                for class in v.split_whitespace() {
                    if !ROLES.contains(&class) {
                        return bad("a colour is named by role");
                    }
                    classes.push(format!("dr-{class}"));
                }
            }
            "fill" | "stroke" if v == "none" => out += &format!(" {k}=\"none\""),
            "stroke-width" if number(v, 40.0) => out += &format!(" {k}=\"{v}\""),
            "points" | "y2" if geometry(v) => out += &format!(" {k}=\"{v}\""),
            "transform" if name == "g" && geometry(v) => out += &format!(" {k}=\"{v}\""),
            k if GEOMETRY.contains(&k) && geometry(v) => out += &format!(" {k}=\"{v}\""),
            _ => return bad(&format!("attribute {k} not allowed")),
        }
    }
    if !classes.is_empty() {
        out += &format!(" class=\"{}\"", classes.join(" "));
    }
    match get("data-do") {
        None if get("data-at").is_some() || get("data-for").is_some() => {
            return bad("a time without a move");
        }
        None => {}
        Some(word) => {
            if !MOVES.contains(&word) {
                return bad("unknown move");
            }
            let at: u32 = get("data-at")
                .unwrap_or("0")
                .parse()
                .map_err(|_| "data-at")?;
            let span: u32 = get("data-for")
                .unwrap_or("1")
                .parse()
                .map_err(|_| "data-for")?;
            if !(1..=6).contains(&span) || at.saturating_add(span) > beats {
                return bad("longer than five seconds at the calm pace");
            }
            out += &format!(" data-do=\"{word}\" style=\"--at:{at};--for:{span}\"");
            if word == "draw" {
                out += " pathLength=\"1\"";
            }
        }
    }
    Ok(out)
}

/// A source read strictly: elements and their attributes, nothing else
/// (no text, no declaration, no entity).
fn read(source: &str) -> Result<Drawing, String> {
    if source.len() > MAX_SOURCE {
        return Err("source over 8 KB".into());
    }
    let beats = 5000 / pace("calm");
    let (mut rest, mut open) = (source.trim(), Vec::<String>::new());
    let (mut view_box, mut body) = (None, String::new());
    while !rest.is_empty() {
        let Some(tag) = rest.strip_prefix('<') else {
            return Err("text is not allowed".into());
        };
        let end = tag.find('>').ok_or("unclosed tag")?;
        let (inside, after) = (&tag[..end], &tag[end + 1..]);
        rest = after.trim_start();
        if let Some(name) = inside.strip_prefix('/') {
            if open.pop().as_deref() != Some(name) {
                return Err("tags do not match".into());
            }
            if name != "svg" {
                body += &format!("</{name}>");
            }
            continue;
        }
        let empty = inside.ends_with('/');
        let inside = inside.trim_end_matches('/');
        let (name, mut tail) = inside
            .split_once(char::is_whitespace)
            .unwrap_or((inside, ""));
        let mut attrs = vec![];
        while !tail.trim().is_empty() {
            let (key, value) = tail
                .trim_start()
                .split_once("=\"")
                .ok_or("attribute form")?;
            let (value, next) = value.split_once('"').ok_or("attribute form")?;
            attrs.push((key.to_owned(), value.to_owned()));
            tail = next;
        }
        let written = element(name, &attrs, beats)?;
        if name == "svg" {
            let v = attrs
                .iter()
                .find(|(k, _)| k == "viewBox")
                .ok_or("no viewBox")?;
            if view_box.replace(v.1.clone()).is_some() || !geometry(&v.1) {
                return Err("one svg with a numeric viewBox".into());
            }
        } else if view_box.is_none() {
            return Err("outside the svg".into());
        } else {
            body += &written;
            body += if empty { "/>" } else { ">" };
        }
        if !empty {
            open.push(name.to_owned());
        }
    }
    if !open.is_empty() {
        return Err("unclosed element".into());
    }
    if body.len() > MAX_FRAGMENT {
        return Err("fragment over 6 KB".into());
    }
    let view_box = view_box.ok_or("no svg")?;
    Ok(Drawing { view_box, body })
}

/// The standalone file: fixed neutral colours, its own movement at the
/// calm pace, behind the reduced-motion setting.
fn standalone(d: &Drawing) -> String {
    let beat = format!("{}ms", pace("calm"));
    const STYLE: &str = "path,circle,ellipse,rect,line,polyline,polygon{stroke-linecap:round;stroke-linejoin:round}\
.dr-line{stroke:#6b7280}.dr-ink{stroke:#1f2937;fill:#1f2937}.dr-accent{stroke:#b4532a;fill:#b4532a}\
.dr-soft{fill:#ffffff}.dr-brand{stroke:#155e63}[fill=none]{fill:none}[stroke=none]{stroke:none}\
@media (prefers-reduced-motion:no-preference){[data-do]{transform-box:fill-box;transform-origin:center;\
animation:calc(var(--for)*BEAT) ease-out calc(var(--at)*BEAT) backwards}\
[data-do=draw]{animation-name:draw}[data-do=fade]{animation-name:fade}[data-do=rise]{animation-name:rise}\
[data-do=pop]{animation-name:pop}[data-do=swing]{animation-name:swing}}\
@keyframes draw{from{stroke-dasharray:1;stroke-dashoffset:1;fill-opacity:0}to{stroke-dasharray:1;stroke-dashoffset:0}}\
@keyframes fade{from{opacity:0}}@keyframes rise{from{opacity:0;translate:0 12px}}\
@keyframes pop{from{opacity:0;scale:.6}}@keyframes swing{50%{rotate:8deg}}";
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{}\"><style>{STYLE}</style>{}</svg>\n",
        d.view_box, d.body
    )
    .replace("BEAT", &beat)
}

#[test]
fn the_generated_drawings_are_what_the_sources_make() {
    let mut all = BTreeMap::new();
    let mut files: Vec<PathBuf> = fs::read_dir(root().join("design/drawings"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    let mut wanted = vec![];
    for file in files {
        let name = file.file_stem().unwrap().to_string_lossy().into_owned();
        let source = fs::read_to_string(&file).unwrap();
        let d = read(&source).unwrap_or_else(|why| panic!("{name}: {why}"));
        wanted.push((
            format!("themes/default/static/drawings/{name}.svg"),
            standalone(&d),
        ));
        all.insert(
            name,
            serde_json::json!({"viewBox": d.view_box, "body": d.body}),
        );
    }
    wanted.push((
        "themes/default/static/drawings.json".to_owned(),
        serde_json::to_string_pretty(&all).unwrap() + "\n",
    ));
    for (path, text) in wanted {
        let at = root().join(&path);
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            fs::write(&at, &text).unwrap();
        }
        assert_eq!(fs::read_to_string(&at).unwrap_or_default(), text, "{path}");
    }
}

#[test]
fn the_dialect_refuses_everything_outside_it() {
    let good = r#"<svg viewBox="0 0 10 10"><path class="line" data-do="draw" data-at="0" data-for="2" d="M0 0L9 9"/></svg>"#;
    assert!(read(good).is_ok());
    let wrap = |inner: &str| format!(r#"<svg viewBox="0 0 10 10">{inner}</svg>"#);
    for bad in [
        r#"<script></script>"#,
        r#"<style></style>"#,
        r#"<image x="0"/>"#,
        r#"<use href="/x"/>"#,
        r#"<path href="https://example.com" d="M0 0"/>"#,
        r##"<path fill="#ff0000" d="M0 0"/>"##,
        r#"<path style="fill:red" d="M0 0"/>"#,
        r#"<path onload="x()" d="M0 0"/>"#,
        r#"<path class="gold" d="M0 0"/>"#,
        r#"<path d="url(x)"/>"#,
        r#"<path data-do="spin" d="M0 0"/>"#,
        r#"<path data-do="draw" data-at="12" data-for="1" d="M0 0"/>"#,
        r#"<path data-do="draw" data-for="7" d="M0 0"/>"#,
        "words",
        "<!DOCTYPE x>",
    ] {
        assert!(read(&wrap(bad)).is_err(), "{bad}");
    }
}

/// A line must be seen on the page and on a card a page draws it on, under every brand
/// and both modes: 3 to 1 for a drawn line, 4.5 to 1 for ink. `soft` is a
/// fill behind a line, not a line.
#[test]
fn every_role_stands_out_on_every_surface() {
    use karb_core::theme::{Input, Mode, PRESETS, contrast, derive};
    let mut low = vec![];
    for preset in PRESETS {
        let derived = derive(&Input::with_colors(preset.primary, preset.accent))
            .expect("a built-in preset derives");
        for mode in Mode::ALL {
            let colors = &derived.modes[&mode].colors;
            for (role, token, least) in [
                ("line", "color.border.strong", 3.0),
                ("ink", "color.text.default", 4.5),
                ("accent", "color.accent.edge", 3.0),
                ("brand", "color.text.brand", 3.0),
            ] {
                for surface in ["page", "raised"] {
                    let ground = colors[format!("color.surface.{surface}").as_str()];
                    let ratio = contrast(colors[token], ground);
                    if ratio < least {
                        low.push(format!(
                            "{} {} {role} on {surface}: {ratio:.2}",
                            preset.id,
                            mode.name()
                        ));
                    }
                }
            }
        }
    }
    assert!(low.is_empty(), "{low:#?}");
}

/// The longest shipped drawing is the tooth: twelve beats, 4.8 seconds at the
/// calm pace, under the five a drawing may last. And every element that draws
/// itself has `pathLength="1"`, which the dash movement counts on.
#[test]
fn every_shipped_drawing_is_short_and_every_draw_has_its_length() {
    let made = fs::read_to_string(root().join("themes/default/static/drawings.json")).unwrap();
    let made: serde_json::Value = serde_json::from_str(&made).unwrap();
    let number = |tag: &str, name: &str| -> u32 {
        tag.split_once(name).map_or(0, |(_, rest)| {
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            rest[..end].parse().unwrap()
        })
    };
    let (mut longest, mut draws) = (0, 0);
    for (name, drawing) in made.as_object().unwrap() {
        for tag in drawing.to_string().split('<') {
            longest = longest.max((number(tag, "--at:") + number(tag, "--for:")) * pace("calm"));
            if tag.contains("data-do=\\\"draw\\\"") {
                draws += 1;
                assert!(tag.contains("pathLength=\\\"1\\\""), "{name}: {tag}");
            }
        }
    }
    assert!(draws >= 4, "{draws}");
    assert_eq!(longest, 4800);
}
