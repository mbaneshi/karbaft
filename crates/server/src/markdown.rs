//! Markdown for user-authored text: CommonMark plus tables, footnotes,
//! strikethrough and callouts (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`,
//! `[!WARNING]`, `[!CAUTION]`). Headings get stable ids; a paragraph that is
//! just `[TOC]` becomes a table of contents of the h2 and h3 headings; runs of
//! Latin text inside Persian text are isolated left to right (`<bdi dir=ltr>`).
//! Raw HTML never passes through (it is escaped as text), unsafe link schemes
//! are dropped, and a document over `MAX_BYTES` is cut with a notice.

use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use std::collections::HashMap;

/// The longest document rendered (1 MiB); longer text is cut at a character
/// boundary and a notice follows, so one huge page cannot stall the renderer.
pub(crate) const MAX_BYTES: usize = 1 << 20;

pub(crate) fn safe_url(url: &str) -> bool {
    let u: String = url
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control())
        .collect::<String>()
        .to_ascii_lowercase();
    !(u.starts_with("javascript:") || u.starts_with("data:") || u.starts_with("vbscript:"))
}

/// For hrefs built from props: allowlist of `#`, `/`, http(s), mailto, tel;
/// anything else (including `javascript:`) becomes an empty string.
pub(crate) fn safe_href(url: &str) -> String {
    let u = url.trim_start();
    let l = u.to_ascii_lowercase();
    let ok = ["#", "/", "http://", "https://", "mailto:", "tel:", "sms:"]
        .iter()
        .any(|p| l.starts_with(p));
    if ok && safe_url(u) {
        dial(u)
    } else {
        String::new()
    }
}

/// A `tel:` or `sms:` address as a phone dials it: Persian and Arabic digits
/// become Latin, spaces, dashes and brackets go, the leading `+` stays. What
/// follows `?` or `;` is kept as typed. Every other address is returned
/// unchanged. Only the address: the text a visitor reads is not touched.
fn dial(href: &str) -> String {
    let scheme = match href.get(..4) {
        Some(s) if s.eq_ignore_ascii_case("tel:") || s.eq_ignore_ascii_case("sms:") => s,
        _ => return href.to_owned(),
    };
    let rest = &href[4..];
    let (number, tail) = rest.split_at(rest.find(['?', ';']).unwrap_or(rest.len()));
    let mut out = String::new();
    for c in karb_core::jalali::latin_digits(&number.replace("%20", "")).chars() {
        // `,` separates the numbers of one `sms:` address.
        let leading = out.is_empty() || out.ends_with(',');
        if c.is_ascii_digit() || matches!(c, '*' | '#' | ',') || (c == '+' && leading) {
            out.push(c);
        }
    }
    if out.is_empty() {
        return href.to_owned();
    }
    format!("{scheme}{out}{tail}")
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c => o.push(c),
        }
    }
    o
}

/// A heading's anchor: letters and digits of any script, other runs as one `-`.
fn slug(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in text.chars() {
        if c == '\u{200c}' {
            continue;
        }
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let t = out.trim_end_matches('-');
    if t.is_empty() {
        "section".to_owned()
    } else {
        t.to_owned()
    }
}

fn level(l: HeadingLevel) -> u8 {
    match l {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Gives every heading an id and returns them (level, id, text), in order.
fn heading_ids(events: &mut [Event<'_>]) -> Vec<(u8, String, String)> {
    let mut texts: Vec<String> = Vec::new();
    let mut cur: Option<String> = None;
    for ev in events.iter() {
        match ev {
            Event::Start(Tag::Heading { .. }) => cur = Some(String::new()),
            Event::End(TagEnd::Heading(_)) => texts.extend(cur.take()),
            Event::Text(t) | Event::Code(t) => {
                if let Some(c) = cur.as_mut() {
                    c.push_str(t);
                }
            }
            _ => {}
        }
    }
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut found = Vec::new();
    let mut n = 0;
    for ev in events.iter_mut() {
        if let Event::Start(Tag::Heading { level: l, id, .. }) = ev {
            let base = slug(&texts[n]);
            let k = seen.entry(base.clone()).or_insert(0);
            *k += 1;
            let unique = if *k == 1 { base } else { format!("{base}-{k}") };
            *id = Some(CowStr::from(unique.clone()));
            found.push((level(*l), unique, texts[n].clone()));
            n += 1;
        }
    }
    found
}

fn toc_html(heads: &[(u8, String, String)]) -> String {
    let items: Vec<_> = heads
        .iter()
        .filter(|(l, _, _)| (2..=3).contains(l))
        .collect();
    if items.is_empty() {
        return String::new();
    }
    let mut o = String::from(
        "<nav class=\"toc\" aria-label=\"فهرست مطالب\"><p class=\"toc-title\">فهرست مطالب</p><ul>",
    );
    for (l, id, text) in items {
        o.push_str(&format!(
            "<li class=\"toc-l{l}\"><a href=\"#{}\">{}</a></li>",
            esc(id),
            esc(text)
        ));
    }
    o.push_str("</ul></nav>");
    o
}

/// Replaces a paragraph holding only `[TOC]` with the table of contents.
fn insert_toc<'a>(events: Vec<Event<'a>>, heads: &[(u8, String, String)]) -> Vec<Event<'a>> {
    let mut out = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        if matches!(events[i], Event::Start(Tag::Paragraph)) {
            let mut j = i + 1;
            let mut text = String::new();
            while j < events.len() && !matches!(events[j], Event::End(TagEnd::Paragraph)) {
                match &events[j] {
                    Event::Text(t) => text.push_str(t),
                    _ => {
                        text.clear();
                        text.push('\u{0}');
                        break;
                    }
                }
                j += 1;
            }
            if text.trim() == "[TOC]" && j < events.len() {
                out.push(Event::Html(CowStr::from(toc_html(heads))));
                i = j + 1;
                continue;
            }
        }
        out.push(events[i].clone());
        i += 1;
    }
    out
}

fn arabic_script(c: char) -> bool {
    matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}' | '\u{FB50}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
}

fn latin(c: char) -> bool {
    c.is_ascii_alphanumeric()
}

/// Splits a text into pieces, wrapping each run of Latin words in `<bdi dir=ltr>`
/// when the text also holds Arabic-script letters. A run is Latin letters and
/// digits, with `-_./:+#@'` and single spaces kept inside it.
fn isolate_ltr<'a>(text: &str) -> Option<Vec<Event<'a>>> {
    if !text.chars().any(arabic_script) || !text.chars().any(latin) {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<Event<'a>> = Vec::new();
    let mut plain = String::new();
    let mut i = 0;
    while i < chars.len() {
        if latin(chars[i]) {
            let mut j = i;
            let mut end = i;
            while j < chars.len() {
                let c = chars[j];
                if latin(c) {
                    end = j + 1;
                    j += 1;
                } else if "-_./:+#@'".contains(c)
                    || (c == ' ' && j + 1 < chars.len() && latin(chars[j + 1]))
                {
                    j += 1;
                } else {
                    break;
                }
            }
            if !plain.is_empty() {
                out.push(Event::Text(CowStr::from(std::mem::take(&mut plain))));
            }
            out.push(Event::InlineHtml(CowStr::from("<bdi dir=\"ltr\">")));
            out.push(Event::Text(CowStr::from(
                chars[i..end].iter().collect::<String>(),
            )));
            out.push(Event::InlineHtml(CowStr::from("</bdi>")));
            i = end;
        } else {
            plain.push(chars[i]);
            i += 1;
        }
    }
    if !plain.is_empty() {
        out.push(Event::Text(CowStr::from(plain)));
    }
    Some(out)
}

/// Turns a ```mathml fence, or an inline code span that starts with
/// `mathml:`, into sanitised MathML (see `crate::mathml`). Anything that is
/// not a usable formula stays what it was: a code block or a code span.
fn math_events<'a>(events: Vec<Event<'a>>) -> Vec<Event<'a>> {
    let mut out = Vec::with_capacity(events.len());
    let mut i = 0;
    while i < events.len() {
        match &events[i] {
            Event::Start(Tag::CodeBlock(pulldown_cmark::CodeBlockKind::Fenced(info)))
                if info.trim() == "mathml" =>
            {
                let mut j = i + 1;
                let mut src = String::new();
                while j < events.len() && !matches!(events[j], Event::End(TagEnd::CodeBlock)) {
                    if let Event::Text(t) = &events[j] {
                        src.push_str(t);
                    }
                    j += 1;
                }
                match crate::mathml::sanitize(src.trim()) {
                    Some(m) if j < events.len() => {
                        out.push(Event::Html(CowStr::from(format!(
                            "<div class=\"math-block\">{m}</div>\n"
                        ))));
                        i = j + 1;
                        continue;
                    }
                    _ => {}
                }
            }
            Event::Code(c) if c.starts_with("mathml:") => {
                if let Some(m) = crate::mathml::sanitize(c["mathml:".len()..].trim()) {
                    out.push(Event::InlineHtml(CowStr::from(m)));
                    i += 1;
                    continue;
                }
            }
            _ => {}
        }
        out.push(events[i].clone());
        i += 1;
    }
    out
}

fn isolate_all<'a>(events: Vec<Event<'a>>) -> Vec<Event<'a>> {
    let mut out = Vec::with_capacity(events.len());
    let mut code = 0u32;
    for ev in events {
        match ev {
            Event::Start(Tag::CodeBlock(_)) => {
                code += 1;
                out.push(ev);
            }
            Event::End(TagEnd::CodeBlock) => {
                code = code.saturating_sub(1);
                out.push(ev);
            }
            Event::Text(ref t) if code == 0 => match isolate_ltr(t) {
                Some(parts) => out.extend(parts),
                None => out.push(ev),
            },
            other => out.push(other),
        }
    }
    out
}

/// The text of the first paragraph outside lists, quotes and tables, cut at
/// a word boundary to at most `max` characters (then "…"). Raw HTML and
/// images add nothing.
pub(crate) fn first_paragraph(md: &str, max: usize) -> String {
    let mut depth = 0usize;
    let mut inside = false;
    let mut image = false;
    let mut out = String::new();
    for ev in Parser::new_ext(md, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH) {
        match ev {
            Event::Start(Tag::List(_) | Tag::BlockQuote(_) | Tag::Table(_)) => depth += 1,
            Event::End(TagEnd::List(_) | TagEnd::BlockQuote(_) | TagEnd::Table) => depth -= 1,
            Event::Start(Tag::Paragraph) if depth == 0 => inside = true,
            Event::End(TagEnd::Paragraph) if inside => {
                inside = false;
                if !out.trim().is_empty() {
                    break;
                }
            }
            Event::Start(Tag::Image { .. }) => image = true,
            Event::End(TagEnd::Image) => image = false,
            Event::Text(t) | Event::Code(t) if inside && !image => out.push_str(&t),
            Event::SoftBreak | Event::HardBreak if inside => out.push(' '),
            _ => {}
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some((end, _)) = out.char_indices().nth(max) else {
        return out;
    };
    let head = &out[..end];
    let head = head.rsplit_once(' ').map_or(head, |(h, _)| h);
    format!("{head}…")
}

pub fn markdown_to_html(md: &str) -> String {
    let (md, cut) = if md.len() > MAX_BYTES {
        let mut end = MAX_BYTES;
        while !md.is_char_boundary(end) {
            end -= 1;
        }
        (&md[..end], true)
    } else {
        (md, false)
    };
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_GFM;
    let parser = Parser::new_ext(md, opts).map(|ev| match ev {
        Event::Html(s) | Event::InlineHtml(s) => Event::Text(s),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe_url(&dest_url) => Event::Start(Tag::Link {
            link_type,
            dest_url: "".into(),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) if !safe_url(&dest_url) => Event::Start(Tag::Image {
            link_type,
            dest_url: "".into(),
            title,
            id,
        }),
        other => other,
    });
    let mut events: Vec<Event> = math_events(parser.collect());
    let heads = heading_ids(&mut events);
    let events = insert_toc(events, &heads);
    let events = isolate_all(events);
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    if cut {
        out.push_str("<p class=\"note muted\">متن بسیار طولانی بود و در اینجا کوتاه شد.</p>");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_html_is_escaped() {
        let h = markdown_to_html("<script>alert(1)</script>\n\nhi <b>x</b>");
        assert!(!h.contains("<script>") && !h.contains("<b>"));
        assert!(h.contains("&lt;script&gt;"));
    }

    #[test]
    fn js_links_are_neutralised_and_tables_work() {
        assert!(!markdown_to_html("[x](javascript:alert(1))").contains("javascript"));
        assert!(markdown_to_html("|a|b|\n|-|-|\n|1|2|").contains("<table>"));
    }

    #[test]
    fn safe_href_allowlists() {
        assert_eq!(safe_href("javascript:alert(1)"), "");
        assert_eq!(safe_href(" JaVaScript:x"), "");
        assert_eq!(safe_href("data:text/html,x"), "");
        assert_eq!(safe_href("/contact"), "/contact");
        assert_eq!(safe_href("https://a.ir/x"), "https://a.ir/x");
        assert_eq!(safe_href("tel:+98912"), "tel:+98912");
        assert_eq!(safe_href("tel:+۹۸ (۷۱) ۳۲۲۲-۲۲ ۲۲"), "tel:+987132222222");
        assert_eq!(safe_href("TEL: ٠٩١٢ ٣٤٥ ٦٧٨٩"), "TEL:09123456789");
        assert_eq!(
            safe_href("sms:۰۹۱۲۰۰۰۰۰۰۰?body=سلام ۲"),
            "sms:09120000000?body=سلام ۲"
        );
        assert_eq!(safe_href("/۱۲"), "/۱۲");
    }

    #[test]
    fn zwnj_survives() {
        assert!(markdown_to_html("می‌خواهم").contains("می‌خواهم"));
    }
}

#[cfg(test)]
mod rich_tests {
    use super::*;

    #[test]
    fn headings_get_unique_ids_in_any_script() {
        let h = markdown_to_html("## درباره ما\n\n## درباره ما\n\n### Setup & Use\n");
        assert!(h.contains("<h2 id=\"درباره-ما\">"), "{h}");
        assert!(h.contains("<h2 id=\"درباره-ما-2\">"), "{h}");
        assert!(h.contains("<h3 id=\"setup-use\">"), "{h}");
    }

    #[test]
    fn a_toc_paragraph_lists_h2_and_h3_only() {
        let h = markdown_to_html("[TOC]\n\n# Title\n\n## One\n\n### Two\n\n#### Deep\n");
        assert!(h.contains("<nav class=\"toc\""), "{h}");
        assert!(h.contains("<a href=\"#one\">One</a>"), "{h}");
        assert!(h.contains("<a href=\"#two\">Two</a>"), "{h}");
        assert!(!h.contains("href=\"#deep\""), "{h}");
        assert!(!h.contains("href=\"#title\""), "{h}");
        assert!(!h.contains("[TOC]"), "{h}");
        // Only a paragraph of exactly [TOC]; the word elsewhere stays text.
        let h = markdown_to_html("see [TOC] here\n\n## One\n");
        assert!(h.contains("see [TOC] here") && !h.contains("<nav"), "{h}");
    }

    #[test]
    fn toc_titles_are_escaped() {
        let h = markdown_to_html("[TOC]\n\n## a <script>x</script> & b\n");
        assert!(!h.contains("<script>"), "{h}");
        assert!(h.contains("&lt;script&gt;"), "{h}");
    }

    #[test]
    fn footnotes_render() {
        let h = markdown_to_html("متن[^1]\n\n[^1]: پانوشت\n");
        assert!(h.contains("footnote-reference"), "{h}");
        assert!(h.contains("footnote-definition"), "{h}");
    }

    #[test]
    fn alerts_become_callouts() {
        let h = markdown_to_html("> [!WARNING]\n> مراقب باشید\n");
        assert!(h.contains("markdown-alert-warning"), "{h}");
        assert!(h.contains("مراقب باشید"), "{h}");
        // A plain quote stays a plain quote.
        assert!(!markdown_to_html("> سلام\n").contains("markdown-alert"));
    }

    #[test]
    fn latin_runs_in_persian_text_are_isolated() {
        let h = markdown_to_html("از ابزار n8n و Visual Studio Code استفاده کنید.");
        assert!(h.contains("<bdi dir=\"ltr\">n8n</bdi>"), "{h}");
        assert!(
            h.contains("<bdi dir=\"ltr\">Visual Studio Code</bdi>"),
            "{h}"
        );
        // Pure Latin, pure Persian and code are untouched.
        assert!(!markdown_to_html("Plain English only").contains("bdi"));
        assert!(!markdown_to_html("فقط فارسی ۱۲۳").contains("bdi"));
        let c = markdown_to_html("```\nمتن abc\n```\n\nو `x y` کد");
        assert!(!c.contains("<bdi dir=\"ltr\">abc"), "{c}");
    }

    #[test]
    fn raw_html_and_unsafe_links_still_never_pass() {
        let h = markdown_to_html(
            "<script>alert(1)</script>\n\nsee [x](javascript:alert(1)) and ![i](data:text/html;base64,AA)",
        );
        assert!(!h.contains("<script>"), "{h}");
        assert!(
            !h.contains("href=\"javascript:") && !h.contains("src=\"data:"),
            "{h}"
        );
    }

    #[test]
    fn a_very_long_document_is_cut_with_a_notice() {
        let big = "ا".repeat(MAX_BYTES); // two bytes each: well over the cap
        let h = markdown_to_html(&big);
        assert!(h.len() < MAX_BYTES * 2 + 4096, "{}", h.len());
        assert!(h.contains("کوتاه شد"), "the notice");
        // A document just under the cap has none.
        assert!(!markdown_to_html("سلام").contains("کوتاه شد"));
    }

    #[test]
    fn mathml_fences_and_inline_spans_become_safe_formulas() {
        let h = markdown_to_html(
            "```mathml\n<math display=\"block\"><mi>x</mi></math>\n```\n\nدر `mathml:<math><semantics><mn>5</mn><annotation>5</annotation></semantics></math>` است",
        );
        assert!(h.contains("<div class=\"math-block\"><math xmlns="), "{h}");
        assert!(h.contains("<mi>x</mi>"), "{h}");
        assert!(
            h.contains("<math xmlns=\"http://www.w3.org/1998/Math/MathML\"><mn>5</mn></math>"),
            "{h}"
        );
        assert!(!h.contains("annotation"), "{h}");
    }

    #[test]
    fn mathml_with_script_or_no_root_stays_inert() {
        let h = markdown_to_html(
            "```mathml\n<math><script>alert(1)</script><mi onclick=\"1\">x</mi></math>\n```",
        );
        assert!(!h.contains("<script") && !h.contains("onclick"), "{h}");
        // Not a formula: it stays an ordinary code block / code span.
        let h = markdown_to_html("```mathml\nnot math\n```\n\n`mathml:nope`");
        assert!(
            h.contains("<pre><code class=\"language-mathml\">not math"),
            "{h}"
        );
        assert!(h.contains("<code>mathml:nope</code>"), "{h}");
        // Other fences are untouched.
        assert!(markdown_to_html("```rust\n<math>x</math>\n```").contains("&lt;math&gt;"));
    }

    #[test]
    fn ids_never_carry_markup() {
        let h = markdown_to_html("## \"><img src=x onerror=alert(1)>\n");
        assert!(!h.contains("<img"), "{h}");
        assert!(!h.contains("id=\"\"><"), "{h}");
    }
}
