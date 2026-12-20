//! MathML that cannot carry script (NC-16, #440).
//!
//! A moved site (farzanica: about 250 formulas on one page) already holds its
//! formulas as MathML. This turns an author's MathML into safe markup by
//! **rebuilding** it from an allow-list, never by filtering a blacklist:
//!
//! * only the tags in [`TAGS`] survive, with only the attributes in [`ATTRS`]
//!   and only plain values; every other tag is dropped, its text kept as text;
//! * text is escaped, so a `<` inside a formula can never open a tag;
//! * the tree is rebuilt balanced (stray end tags dropped, open ones closed);
//! * a formula must have a `<math>` root, at most [`MAX_BYTES`] bytes and
//!   [`MAX_DEPTH`] levels, or the whole input is shown as escaped text.
//!
//! There is no `a`, `maction`, `mglyph`, `annotation-xml`, `semantics`, `svg`,
//! `style`, `script`, `xlink:href`, `href` or `on*` anywhere in the lists.

/// Longest formula accepted, in bytes.
pub(crate) const MAX_BYTES: usize = 20_000;
/// Deepest nesting accepted.
pub(crate) const MAX_DEPTH: usize = 40;

/// Presentation MathML only.
const TAGS: &[&str] = &[
    "math",
    "mrow",
    "mi",
    "mn",
    "mo",
    "mtext",
    "mspace",
    "msup",
    "msub",
    "msubsup",
    "mfrac",
    "msqrt",
    "mroot",
    "mover",
    "munder",
    "munderover",
    "mtable",
    "mtr",
    "mtd",
    "mstyle",
    "mpadded",
    "menclose",
    "mphantom",
    "mfenced",
    "mmultiscripts",
    "mprescripts",
    "none",
];

/// Elements dropped together with everything inside them: the TeX source
/// carried by `<annotation>`, scripts and styles.
const DROP_CONTENT: &[&str] = &[
    "annotation",
    "annotation-xml",
    "script",
    "style",
    "title",
    "desc",
    "foreignobject",
];

/// Presentation attributes with plain values.
const ATTRS: &[&str] = &[
    "display",
    "mathvariant",
    "stretchy",
    "fence",
    "separator",
    "accent",
    "accentunder",
    "lspace",
    "rspace",
    "largeop",
    "movablelimits",
    "symmetric",
    "columnalign",
    "rowalign",
    "columnspacing",
    "rowspacing",
    "linethickness",
    "width",
    "height",
    "depth",
    "open",
    "close",
    "separators",
    "notation",
    "scriptlevel",
    "displaystyle",
    "mathsize",
    "form",
    "minsize",
    "maxsize",
    "columnspan",
    "rowspan",
    "frame",
];

fn esc(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

/// Character references the author may use: the five basic names and numeric
/// ones. Anything else (`&nbsp;`, `&foo;`) stays literal text.
fn decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find(';').filter(|e| *e <= 10);
        let ch = end.and_then(|e| match &rest[1..e] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            n if n.starts_with("#x") || n.starts_with("#X") => u32::from_str_radix(&n[2..], 16)
                .ok()
                .and_then(char::from_u32),
            n if n.starts_with('#') => n[1..].parse::<u32>().ok().and_then(char::from_u32),
            _ => None,
        });
        match (ch, end) {
            (Some(c), Some(e)) if !c.is_control() => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// A value that is plain data: letters, digits and a few signs, short.
fn value_ok(v: &str) -> bool {
    v.len() <= 40
        && v.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | ',' | '%' | '-' | '+' | '#')
        })
}

struct Tag<'a> {
    name: String,
    close: bool,
    self_closing: bool,
    attrs: Vec<(String, &'a str)>,
}

/// Reads one tag starting at `<`; `None` when it is not a well-formed tag
/// (the `<` is then plain text). Attribute values are quoted only.
fn read_tag(s: &str) -> Option<(Tag<'_>, usize)> {
    let end = s.find('>')?;
    let inner = &s[1..end];
    if inner.contains('<') {
        return None;
    }
    let (close, inner) = match inner.strip_prefix('/') {
        Some(r) => (true, r),
        None => (false, inner),
    };
    let (self_closing, inner) = match inner.strip_suffix('/') {
        Some(r) => (true, r),
        None => (false, inner),
    };
    let name_end = inner
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == ':' || c == '-'))
        .unwrap_or(inner.len());
    let name = &inner[..name_end];
    if name.is_empty() || !name.chars().next()?.is_ascii_alphabetic() {
        return None;
    }
    let mut attrs = Vec::new();
    let mut rest = inner[name_end..].trim_start();
    while !rest.is_empty() {
        let eq = rest.find('=')?;
        let key = rest[..eq].trim().to_ascii_lowercase();
        let after = rest[eq + 1..].trim_start();
        let quote = after.chars().next().filter(|q| *q == '"' || *q == '\'')?;
        let close_q = after[1..].find(quote)?;
        attrs.push((key, &after[1..1 + close_q]));
        rest = after[close_q + 2..].trim_start();
    }
    Some((
        Tag {
            name: name.to_ascii_lowercase(),
            close,
            self_closing,
            attrs,
        },
        end + 1,
    ))
}

/// Safe markup for `src`, or `None` when it is not a usable formula (no
/// `<math>` root, too long, too deep). The caller then shows it as text.
pub(crate) fn sanitize(src: &str) -> Option<String> {
    if src.len() > MAX_BYTES || !src.trim_start().to_ascii_lowercase().starts_with("<math") {
        return None;
    }
    let mut out = String::with_capacity(src.len() + 64);
    let mut stack: Vec<&'static str> = Vec::new();
    let mut i = 0;
    let mut seen_root = false;
    while i < src.len() {
        let rest = &src[i..];
        if rest.starts_with('<') {
            if let Some((tag, used)) = read_tag(rest) {
                i += used;
                let Some(name) = TAGS.iter().find(|t| **t == tag.name) else {
                    // Not allowed: the tag is dropped and its text stays text,
                    // except for elements whose content is not for reading.
                    if !tag.close && !tag.self_closing && DROP_CONTENT.contains(&tag.name.as_str())
                    {
                        let closer = format!("</{}", tag.name);
                        let lower = src[i..].to_ascii_lowercase();
                        match lower.find(&closer) {
                            Some(at) => {
                                let after = i + at;
                                i = src[after..].find('>').map_or(src.len(), |e| after + e + 1);
                            }
                            None => i = src.len(),
                        }
                    }
                    continue;
                };
                if tag.close {
                    if let Some(pos) = stack.iter().rposition(|t| t == name) {
                        while stack.len() > pos {
                            let t = stack.pop().unwrap_or("math");
                            out.push_str(&format!("</{t}>"));
                        }
                    }
                    if stack.is_empty() {
                        return Some(out); // the root closed: nothing outside it
                    }
                    continue;
                }
                if *name == "math" {
                    if seen_root {
                        continue; // one root only
                    }
                    seen_root = true;
                } else if !seen_root {
                    continue;
                }
                if stack.len() >= MAX_DEPTH {
                    return None;
                }
                out.push('<');
                out.push_str(name);
                if *name == "math" {
                    out.push_str(" xmlns=\"http://www.w3.org/1998/Math/MathML\"");
                }
                for (k, v) in &tag.attrs {
                    let v = decode(v);
                    if ATTRS.contains(&k.as_str()) && value_ok(&v) {
                        out.push_str(&format!(" {k}=\"{v}\""));
                    }
                }
                out.push('>');
                if tag.self_closing {
                    out.push_str(&format!("</{name}>"));
                } else {
                    stack.push(name);
                }
                continue;
            }
        }
        // Text up to the next `<` (or this lone `<`).
        // Past the first character (which may be several bytes), to the next `<`.
        let first = rest.chars().next().map_or(1, char::len_utf8);
        let next = rest[first..].find('<').map_or(rest.len(), |n| n + first);
        if seen_root && !stack.is_empty() {
            esc(&decode(&rest[..next]), &mut out);
        }
        i += next;
    }
    while let Some(t) = stack.pop() {
        out.push_str(&format!("</{t}>"));
    }
    seen_root.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every real tag in `h` is allow-listed and carries only allow-listed
    /// attributes with plain values; text is escaped (no raw `<` or `>`).
    fn assert_safe(h: &str, from: &str) {
        let mut rest = h;
        while let Some(i) = rest.find('<') {
            let end = rest[i..]
                .find('>')
                .unwrap_or_else(|| panic!("open tag in {h:?} from {from:?}"))
                + i;
            let inner = rest[i + 1..end].trim_start_matches('/');
            let mut parts = inner.split(' ');
            let name = parts.next().unwrap_or_default();
            assert!(TAGS.contains(&name), "tag {name:?} in {h:?} from {from:?}");
            let attrs = &inner[name.len()..];
            let mut a = attrs.trim();
            while !a.is_empty() {
                let eq = a.find('=').unwrap_or_else(|| panic!("attr in {h:?}"));
                let key = a[..eq].trim();
                if key != "xmlns" {
                    assert!(ATTRS.contains(&key), "attr {key:?} in {h:?} from {from:?}");
                }
                let after = &a[eq + 2..];
                let close = after.find('"').unwrap_or_else(|| panic!("quote in {h:?}"));
                let val = &after[..close];
                assert!(key == "xmlns" || value_ok(val), "value {val:?} in {h:?}");
                a = after[close + 1..].trim_start();
            }
            rest = &rest[end + 1..];
        }
        assert!(!rest.contains('>'), "raw > in text {rest:?} from {from:?}");
    }

    #[test]
    fn a_plain_formula_survives() {
        let h =
            sanitize("<math display=\"block\"><mfrac><mi>a</mi><mn>2</mn></mfrac></math>").unwrap();
        assert_eq!(
            h,
            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\"><mfrac><mi>a</mi><mn>2</mn></mfrac></math>"
        );
        assert_safe(&h, "plain");
    }

    #[test]
    fn script_style_links_and_events_never_become_markup() {
        for evil in [
            "<math><script>alert(1)</script></math>",
            "<math><mi onclick=\"alert(1)\">x</mi></math>",
            "<math><mi style=\"x\" href=\"javascript:alert(1)\">x</mi></math>",
            "<math><maction actiontype=\"statusline\" xlink:href=\"javascript:alert(1)\"><mi>x</mi></maction></math>",
            "<math><a href=\"javascript:alert(1)\"><mi>x</mi></a></math>",
            "<math><mglyph src=\"x\" onerror=\"alert(1)\"/></math>",
            "<math><annotation-xml encoding=\"text/html\"><img src=x onerror=alert(1)></annotation-xml></math>",
            "<math><svg><foreignObject><iframe src=\"javascript:1\"></iframe></foreignObject></svg></math>",
            "<math><mi>&lt;script&gt;alert(1)&lt;/script&gt;</mi></math>",
            "<math><style>*{x:y}</style></math>",
            "<math><mi>x</mi></math><script>alert(1)</script>",
        ] {
            let h = sanitize(evil).unwrap_or_default();
            assert_safe(&h, evil);
        }
    }

    #[test]
    fn semantics_and_the_tex_annotation_are_unwrapped() {
        let h = sanitize("<math display=\"inline\" xmlns=\"http://www.w3.org/1998/Math/MathML\"><semantics><mrow><mn>100</mn><mi>%</mi></mrow><annotation encoding=\"application/x-tex\">100\\%</annotation></semantics></math>").unwrap();
        assert_eq!(
            h,
            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"inline\"><mrow><mn>100</mn><mi>%</mi></mrow></math>"
        );
        // Dropped content never comes back as text.
        let h = sanitize("<math><mi>x</mi><annotation-xml><script>evil()</script></annotation-xml><mi>y</mi></math>").unwrap();
        assert!(
            !h.contains("evil") && h.contains("<mi>x</mi>") && h.contains("<mi>y</mi>"),
            "{h}"
        );
        assert_safe(&h, "annotation-xml");
        // An unclosed annotation swallows the rest, never leaks it.
        let h = sanitize("<math><mi>x</mi><annotation>tail").unwrap();
        assert!(!h.contains("tail"), "{h}");
    }

    #[test]
    fn non_ascii_text_in_a_formula_is_kept_not_a_panic() {
        let h =
            sanitize("<math><mi>x</mi><mo>×</mo><mi>٣ب</mi><mtext>سلام 😀</mtext></math>").unwrap();
        assert!(
            h.contains("<mo>×</mo>") && h.contains("<mi>٣ب</mi>") && h.contains("سلام 😀"),
            "{h}"
        );
        assert_safe(&h, "unicode");
        // Text that starts right after a dropped tag, and at the very start.
        assert!(sanitize("<math><x>é</x>é</math>").is_some());
    }

    #[test]
    fn nothing_follows_the_closing_root() {
        let h = sanitize("<math><mi>x</mi></math><mi>y</mi><script>1</script>").unwrap();
        assert!(h.ends_with("</math>") && !h.contains('y'), "{h}");
    }

    #[test]
    fn text_is_escaped_so_a_lt_never_opens_a_tag() {
        let h = sanitize("<math><mo>&lt;</mo><mi>a&amp;b</mi></math>").unwrap();
        assert!(
            h.contains("<mo>&lt;</mo>") && h.contains("<mi>a&amp;b</mi>"),
            "{h}"
        );
        assert_safe(&h, "lt");
        let h = sanitize("<math><mi>1 < 2</mi></math>").unwrap();
        assert!(h.contains("1 &lt; 2"), "{h}");
        assert_safe(&h, "bare lt");
    }

    #[test]
    fn numeric_references_decode_and_unknown_names_stay_text() {
        let h = sanitize("<math><mo>&#x2212;</mo><mo>&#8722;</mo><mi>&nbsp;</mi></math>").unwrap();
        assert_eq!(h.matches('\u{2212}').count(), 2, "{h}");
        assert!(h.contains("&amp;nbsp;"), "{h}");
    }

    #[test]
    fn the_tree_is_rebuilt_balanced() {
        let h = sanitize("<math><mrow><mi>x</mi></mfrac></mi><mn>1</mn>").unwrap();
        assert_eq!(
            h.matches("<mrow>").count(),
            h.matches("</mrow>").count(),
            "{h}"
        );
        assert!(h.ends_with("</math>"), "{h}");
        assert!(sanitize("<mi>x</mi>").is_none(), "no math root");
        assert!(sanitize("plain text").is_none());
    }

    #[test]
    fn limits_are_enforced() {
        let deep = format!(
            "<math>{}x{}</math>",
            "<mrow>".repeat(MAX_DEPTH + 5),
            "</mrow>".repeat(MAX_DEPTH + 5)
        );
        assert!(sanitize(&deep).is_none());
        let long = format!("<math><mi>{}</mi></math>", "a".repeat(MAX_BYTES));
        assert!(sanitize(&long).is_none());
    }

    #[test]
    fn attribute_values_must_be_plain() {
        let h = sanitize("<math><mo stretchy=\"true\" lspace=\"0.2em\" rspace=\"javascript:1\" width=\"1;2\">+</mo></math>").unwrap();
        assert!(
            h.contains("stretchy=\"true\"") && h.contains("lspace=\"0.2em\""),
            "{h}"
        );
        assert!(!h.contains("rspace") && !h.contains("width"), "{h}");
        assert_safe(&h, "values");
        // A broken attribute turns the tag into text, never into markup.
        let h = sanitize("<math><mo rspace='\"><x'>+</mo></math>").unwrap();
        assert_safe(&h, "broken quote");
    }

    /// Noise made of tag, attribute and entity pieces never yields anything
    /// outside the allow-lists.
    #[test]
    fn noise_never_escapes_the_allow_list() {
        let pieces = [
            "<math>",
            "</math>",
            "<mi>",
            "</mi>",
            "<script>",
            "</script>",
            "<a href=\"javascript:1\">",
            "<img src=x onerror=1>",
            " onclick=\"1\" ",
            "&lt;",
            "&#60;script&#62;",
            "<",
            ">",
            "\"",
            "'",
            "<mtd rowspan=\"2\">",
            "<mglyph/>",
            "<maction>",
            "x",
            "<!--",
            "-->",
            "<![CDATA[",
            "]]>",
            "<mo stretchy=\"true\">",
            "<svg>",
            "<math/>",
            "&",
            ";",
            "<mi a='b'>",
            "<mrow/>",
            "×",
            "é",
            "😀",
            "س",
            "\u{200c}",
            "&#x1F600;",
            "&#xD800;",
            "&#0;",
        ];
        let mut seed: u64 = 0x9E3779B97F4A7C15;
        for _ in 0..4000 {
            let mut s = String::from("<math>");
            for _ in 0..24 {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                s.push_str(pieces[(seed >> 33) as usize % pieces.len()]);
            }
            if let Some(h) = sanitize(&s) {
                assert_safe(&h, &s);
            }
        }
    }
}
