//! The content reducer (UI primitives stage 5d, #670): what a visitor or a
//! screen reader gets from a piece of rendered HTML, in document order, so
//! two renders that look different can be shown to carry the same content.
//! Shared by `twins.rs` (each twin beside its template) and
//! `page_snapshots.rs` (each version 2 pack page beside its version 1).
// Each test binary that includes this file uses only part of it.
#![allow(dead_code)]

/// What a visitor or a screen reader gets from a fragment, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Text(String),
    Link(String),
    Image(String, String),
    Heading(u8),
}

pub fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let i = tag.find(&key)? + key.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].to_owned())
}

/// The element whose id is `id`, up to its matching end tag.
pub fn fragment<'a>(html: &'a str, id: &str) -> &'a str {
    let at = html
        .find(&format!(" id=\"{id}\""))
        .unwrap_or_else(|| panic!("no element {id} in {html}"));
    let start = html[..at].rfind('<').unwrap();
    let name: String = html[start + 1..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let (open, close) = (format!("<{name}"), format!("</{name}>"));
    let (mut depth, mut i) = (0usize, start);
    loop {
        let next_close = html[i..].find(&close).map(|k| k + i).expect("an end tag");
        let next_open = html[i..]
            .find(&open)
            .map(|k| k + i)
            .filter(|o| *o < next_close && matches!(html.as_bytes()[o + open.len()], b' ' | b'>'));
        match next_open {
            Some(o) => {
                depth += 1;
                i = o + open.len();
            }
            None => {
                depth -= 1;
                i = next_close + close.len();
                if depth == 0 {
                    return &html[start..i];
                }
            }
        }
    }
}

/// Visible text runs (whitespace collapsed, empty runs dropped), link
/// targets, images with alt and heading levels, in document order; nothing
/// inside an `svg` or an element with `aria-hidden="true"`.
pub fn reduce(frag: &str) -> Vec<Item> {
    let mut out = vec![];
    let mut hidden: Option<(String, usize)> = None;
    let mut rest = frag;
    let flush = |text: &str, out: &mut Vec<Item>| {
        let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !t.is_empty() {
            out.push(Item::Text(t));
        }
    };
    while !rest.is_empty() {
        let lt = rest.find('<').unwrap_or(rest.len());
        if hidden.is_none() {
            flush(&rest[..lt], &mut out);
        }
        if lt == rest.len() {
            break;
        }
        let gt = rest[lt..].find('>').unwrap() + lt;
        let tag = &rest[lt + 1..gt];
        rest = &rest[gt + 1..];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        if let Some((h, depth)) = &mut hidden {
            if *h == name && !tag.ends_with('/') {
                if closing {
                    *depth -= 1;
                } else {
                    *depth += 1;
                }
            }
            if *depth == 0 {
                hidden = None;
            }
            continue;
        }
        if closing {
            continue;
        }
        if name == "svg" || tag.contains("aria-hidden=\"true\"") {
            if !tag.ends_with('/') {
                hidden = Some((name, 1));
            }
            continue;
        }
        match name.as_str() {
            "a" => out.extend(attr(tag, "href").map(Item::Link)),
            "img" => out.push(Item::Image(
                attr(tag, "src").unwrap_or_default(),
                attr(tag, "alt").unwrap_or_default(),
            )),
            "h1" | "h2" | "h3" | "h4" => out.push(Item::Heading(name[1..].parse().unwrap())),
            _ => {}
        }
    }
    out
}

/// A visible difference between a template and its twin that loses no text,
/// link or image: (type, variant or "*", reason, the change to the
/// template's list that makes the two equal).
pub type Adjust = fn(&mut Vec<Item>);
pub const KNOWN_DIFFERENCES: &[(&str, &str, &str, Adjust)] = &[
    (
        "testimonials",
        "*",
        "the template writes «، » before the detail; the twin shows the detail alone",
        |items| {
            for i in items.iter_mut() {
                if let Item::Text(t) = i
                    && let Some(rest) = t.strip_prefix("، ")
                {
                    *t = rest.to_owned();
                }
            }
        },
    ),
    (
        "image_text",
        "image-end",
        "the template keeps the image first in the markup and moves it by CSS; the twin puts it after the text",
        |items| {
            if let Some(k) = items.iter().position(|i| matches!(i, Item::Image(..))) {
                let img = items.remove(k);
                items.push(img);
            }
        },
    ),
];

/// The `<main>` element of a whole page, up to its end tag.
pub fn main_of(html: &str) -> &str {
    let start = html.find("<main").expect("a <main> element");
    let end = html[start..].find("</main>").expect("a </main> end tag") + start;
    &html[start..end + "</main>".len()]
}
