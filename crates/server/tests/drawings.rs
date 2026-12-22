//! The drawings that ship with the theme move inside an `<img>`, where no script, no pause button
//! and no web font can reach them. These rules keep every one of them safe to show.

use std::{fs, path::Path};

/// Seconds after which the movement of one `animation:` declaration is over: duration plus delay.
fn ends_at(declaration: &str) -> f32 {
    declaration
        .split_whitespace()
        .filter_map(|word| word.trim_end_matches(',').strip_suffix('s'))
        .filter_map(|number| number.parse::<f32>().ok())
        .take(2)
        .sum()
}

#[test]
fn every_shipped_drawing_follows_the_rules() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/default/static/drawings");
    let mut seen = 0;
    for entry in fs::read_dir(&dir).expect("the drawings folder") {
        let path = entry.expect("a folder entry").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let stem = name.strip_suffix(".svg").expect("only SVG files here");
        let svg = fs::read_to_string(&path).expect("readable drawing");
        seen += 1;

        assert!(svg.len() <= 20 * 1024, "{name}: over 20 KB");
        for banned in [
            "<script",
            "<foreignObject",
            "<text",
            "<tspan",
            "<image",
            "<a ",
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
                !svg.contains("animation") && !svg.contains("@keyframes"),
                "{name}: a still drawing moves"
            );
            continue;
        }
        assert!(
            dir.join(format!("{stem}-still.svg")).exists(),
            "{name}: no still sibling"
        );
        assert!(
            svg.contains("prefers-reduced-motion:no-preference"),
            "{name}: no reduced-motion rule"
        );
        for after in svg.split("animation:").skip(1) {
            let declaration = after.split([';', '}']).next().unwrap_or_default();
            assert!(
                ends_at(declaration) <= 5.0,
                "{name}: moves for more than five seconds"
            );
        }
    }
    assert!(seen > 0, "no drawings found");
}
