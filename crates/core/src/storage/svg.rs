//! Vector drawings as site media: an SVG is accepted only when every part
//! of it is on a short list of drawing elements and attributes.
//!
//! An SVG is a document: it can carry script, load other files and embed
//! HTML. So a drawing is **checked, never repaired**: [`check`] refuses the
//! whole file on the first thing that is not plain drawing, and the bytes
//! that pass are stored and served as they came. What passes cannot run
//! script, reach another address or pull in HTML, whichever way a browser
//! opens it. The site shows a drawing through `<img>`, where a browser runs
//! nothing in any case.
//!
//! Refused: `<script>`, `<style>`, `<foreignObject>`, `<image>`, `<a>`,
//! animation elements, every `on…` attribute, the `style` attribute, a
//! link (`href`, `url(…)`) to anything but a part of the same file, a DTD,
//! a processing instruction, and text outside `<title>` and `<desc>`.

use std::collections::HashSet;

/// The content type of a drawing.
pub const SVG_TYPE: &str = "image/svg+xml";
/// The largest drawing accepted.
pub const MAX_BYTES: usize = 256 * 1024;
const MAX_NODES: u32 = 4_000;
const MAX_USES: usize = 64;
const SVG_NS: &str = "http://www.w3.org/2000/svg";
const XLINK_NS: &str = "http://www.w3.org/1999/xlink";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SvgError {
    #[error("drawing too large")]
    TooLarge,
    #[error("not a well-formed SVG drawing")]
    Malformed,
    #[error("a drawing may not hold <{0}>")]
    Element(String),
    #[error("a drawing may not carry the attribute {0}")]
    Attribute(String),
    #[error("a drawing may only refer to its own parts ({0})")]
    Reference(String),
    #[error("a drawing may not hold text outside its title")]
    Text,
    #[error("a drawing repeats its parts too many times")]
    Repeats,
}

/// Shapes, groups, gradients, clips and masks: what draws, and nothing else.
const ELEMENTS: &[&str] = &[
    "svg",
    "g",
    "defs",
    "symbol",
    "use",
    "title",
    "desc",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "linearGradient",
    "radialGradient",
    "stop",
    "clipPath",
    "mask",
];

/// Geometry and paint. No `style`, no `class`, no event handler.
const ATTRIBUTES: &[&str] = &[
    "id",
    "viewBox",
    "width",
    "height",
    "x",
    "y",
    "x1",
    "y1",
    "x2",
    "y2",
    "cx",
    "cy",
    "r",
    "rx",
    "ry",
    "fx",
    "fy",
    "d",
    "points",
    "transform",
    "preserveAspectRatio",
    "version",
    "fill",
    "fill-opacity",
    "fill-rule",
    "stroke",
    "stroke-width",
    "stroke-opacity",
    "stroke-linecap",
    "stroke-linejoin",
    "stroke-miterlimit",
    "stroke-dasharray",
    "stroke-dashoffset",
    "opacity",
    "color",
    "vector-effect",
    "paint-order",
    "clip-path",
    "clip-rule",
    "mask",
    "offset",
    "stop-color",
    "stop-opacity",
    "gradientUnits",
    "gradientTransform",
    "spreadMethod",
    "clipPathUnits",
    "maskUnits",
    "maskContentUnits",
    "role",
    "aria-hidden",
    "aria-label",
    "focusable",
];

/// `#name`: a part of this same file.
fn local(target: &str) -> Option<&str> {
    let id = target.strip_prefix('#')?;
    let ok = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'));
    ok.then_some(id)
}

/// A value may name another part only as `url(#name)`, and only as its
/// whole self; any other `url(`, and anything that reads as an address or
/// a script, is refused.
fn value_ok(value: &str) -> bool {
    let v = value.trim();
    let lower = v.to_ascii_lowercase();
    if let Some(inner) = v.strip_prefix("url(").and_then(|r| r.strip_suffix(')')) {
        return local(inner.trim()).is_some();
    }
    !(lower.contains("url(")
        || lower.contains("javascript:")
        || lower.contains("data:")
        || lower.contains("expression(")
        || lower.contains("://")
        || lower.contains('\\')
        || lower.contains("&#"))
}

/// `Ok` when `bytes` is a drawing made only of the listed elements and
/// attributes, referring only to its own parts.
pub fn check(bytes: &[u8]) -> Result<(), SvgError> {
    if bytes.len() > MAX_BYTES {
        return Err(SvgError::TooLarge);
    }
    let text = std::str::from_utf8(bytes).map_err(|_| SvgError::Malformed)?;
    // No DTD (so no entity can expand) and a bounded tree.
    let options = roxmltree::ParsingOptions {
        allow_dtd: false,
        nodes_limit: MAX_NODES,
    };
    let doc =
        roxmltree::Document::parse_with_options(text, options).map_err(|_| SvgError::Malformed)?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NS) {
        return Err(SvgError::Malformed);
    }

    let mut ids = HashSet::new();
    let mut uses = Vec::new();
    for node in doc.descendants() {
        if node.is_pi() {
            return Err(SvgError::Malformed);
        }
        if node.is_text() {
            let in_title = node
                .parent()
                .is_some_and(|p| matches!(p.tag_name().name(), "title" | "desc"));
            if !in_title && node.text().is_some_and(|t| !t.trim().is_empty()) {
                return Err(SvgError::Text);
            }
            continue;
        }
        if !node.is_element() {
            continue;
        }
        let name = node.tag_name().name();
        if node.tag_name().namespace() != Some(SVG_NS) || !ELEMENTS.contains(&name) {
            return Err(SvgError::Element(name.chars().take(40).collect()));
        }
        for attr in node.attributes() {
            let shown = || attr.name().chars().take(40).collect::<String>();
            match (attr.namespace(), attr.name()) {
                (None | Some(XLINK_NS), "href") => {
                    let id = local(attr.value()).ok_or_else(|| SvgError::Reference(shown()))?;
                    if name != "use" {
                        return Err(SvgError::Attribute(shown()));
                    }
                    uses.push((node, id));
                }
                (None, a) if ATTRIBUTES.contains(&a) => {
                    if !value_ok(attr.value()) {
                        return Err(SvgError::Reference(shown()));
                    }
                    if a == "id" {
                        ids.insert(attr.value());
                    }
                }
                _ => return Err(SvgError::Attribute(shown())),
            }
        }
    }

    // A part may be repeated, but a repeated part may not repeat others:
    // nested repeats multiply, and a small file could ask for a huge drawing.
    if uses.len() > MAX_USES {
        return Err(SvgError::Repeats);
    }
    for (_, id) in &uses {
        if !ids.contains(id) {
            return Err(SvgError::Reference("href".into()));
        }
        let target = doc
            .descendants()
            .find(|n| n.attribute("id") == Some(*id))
            .ok_or_else(|| SvgError::Reference("href".into()))?;
        if target.descendants().any(|n| n.tag_name().name() == "use") {
            return Err(SvgError::Repeats);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(inner: &str) -> Vec<u8> {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 24 24">{inner}</svg>"#
        )
        .into_bytes()
    }

    #[test]
    fn a_plain_drawing_passes() {
        let ok = svg(
            r##"<title>نشان</title><defs><linearGradient id="g" x1="0" x2="1"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="currentColor"/></linearGradient><clipPath id="c"><rect width="24" height="24" rx="4"/></clipPath><path id="p" d="M2 2l20 20"/></defs><g clip-path="url(#c)" fill="url(#g)" stroke="#11262D" stroke-width="1.5"><circle cx="12" cy="12" r="9"/><use href="#p"/><use xlink:href="#p" transform="rotate(90 12 12)"/></g>"##,
        );
        assert_eq!(check(&ok), Ok(()));
        assert_eq!(
            check(b"<?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
            Ok(())
        );
    }

    #[test]
    fn what_can_run_or_embed_is_refused() {
        for (inner, element) in [
            ("<script>alert(1)</script>", "script"),
            ("<style>*{fill:red}</style>", "style"),
            ("<foreignObject><p>x</p></foreignObject>", "foreignObject"),
            (r#"<image href="/x.png"/>"#, "image"),
            (r##"<a href="#x"><path d="M0 0"/></a>"##, "a"),
            (r##"<animate attributeName="href" to="javascript:1"/>"##, "animate"),
            (r##"<set attributeName="fill" to="red"/>"##, "set"),
            ("<text>x</text>", "text"),
            ("<iframe/>", "iframe"),
        ] {
            assert_eq!(
                check(&svg(inner)),
                Err(SvgError::Element(element.into())),
                "{inner}"
            );
        }
        // An element of another language, even with an allowed name.
        let html = r#"<svg xmlns="http://www.w3.org/2000/svg"><g xmlns="http://www.w3.org/1999/xhtml"/></svg>"#;
        assert_eq!(check(html.as_bytes()), Err(SvgError::Element("g".into())));
    }

    #[test]
    fn handlers_styles_and_unknown_attributes_are_refused() {
        for (inner, attr) in [
            (r#"<path d="M0 0" onclick="x()"/>"#, "onclick"),
            (r#"<g onload="x()"/>"#, "onload"),
            (r#"<path d="M0 0" style="fill:url(//x)"/>"#, "style"),
            (r#"<path d="M0 0" class="a"/>"#, "class"),
            (r#"<path d="M0 0" filter="url(#f)"/>"#, "filter"),
            (r##"<path d="M0 0" href="#a"/>"##, "href"),
            (r#"<g xml:base="https://example.com/"/>"#, "base"),
        ] {
            assert_eq!(
                check(&svg(inner)),
                Err(SvgError::Attribute(attr.into())),
                "{inner}"
            );
        }
        let root = r#"<svg xmlns="http://www.w3.org/2000/svg" onload="x()"/>"#;
        assert_eq!(
            check(root.as_bytes()),
            Err(SvgError::Attribute("onload".into()))
        );
    }

    #[test]
    fn a_reference_outside_the_file_is_refused() {
        for inner in [
            r#"<use href="https://example.com/a.svg#x"/>"#,
            r#"<use href="other.svg#x"/>"#,
            r#"<use xlink:href="javascript:alert(1)"/>"#,
            r#"<use href="data:image/svg+xml,x"/>"#,
            r##"<use href="#missing"/>"##,
            r#"<path d="M0 0" fill="url(https://example.com/a.svg#g)"/>"#,
            r#"<path d="M0 0" fill="url(#a) url(//x)"/>"#,
            r#"<path d="M0 0" fill="URL(//example.com)"/>"#,
            r#"<path d="M0 0" mask="url('http://x')"/>"#,
            r#"<path d="M0 0" fill="javascript:alert(1)"/>"#,
        ] {
            assert!(
                matches!(check(&svg(inner)), Err(SvgError::Reference(_))),
                "{inner}"
            );
        }
    }

    #[test]
    fn dtds_instructions_stray_text_and_bombs_are_refused() {
        let dtd = r#"<!DOCTYPE svg [<!ENTITY a "aaaa">]><svg xmlns="http://www.w3.org/2000/svg"><title>&a;</title></svg>"#;
        assert_eq!(check(dtd.as_bytes()), Err(SvgError::Malformed));
        let pi = r#"<svg xmlns="http://www.w3.org/2000/svg"><?xml-stylesheet href="x.css"?></svg>"#;
        assert_eq!(check(pi.as_bytes()), Err(SvgError::Malformed));
        assert_eq!(check(&svg("hello")), Err(SvgError::Text));
        assert_eq!(check(b"<html/>"), Err(SvgError::Malformed));
        assert_eq!(check(b"<svg/>"), Err(SvgError::Malformed), "no namespace");
        assert_eq!(check(b"\xff\xfe<svg/>"), Err(SvgError::Malformed));
        assert_eq!(check(&vec![b' '; MAX_BYTES + 1]), Err(SvgError::TooLarge));

        // A repeated part that itself repeats.
        let nested = svg(
            r##"<defs><g id="a"><path d="M0 0"/></g><g id="b"><use href="#a"/><use href="#a"/></g></defs><use href="#b"/>"##,
        );
        assert_eq!(check(&nested), Err(SvgError::Repeats));
        let many: String = (0..=MAX_USES).map(|_| r##"<use href="#p"/>"##).collect();
        let many = svg(&format!(r#"<path id="p" d="M0 0"/>{many}"#));
        assert_eq!(check(&many), Err(SvgError::Repeats));
        let deep = svg(&"<g>".repeat(5_000));
        assert_eq!(check(&deep), Err(SvgError::Malformed));
    }
}
