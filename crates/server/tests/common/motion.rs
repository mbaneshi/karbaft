//! Reduced motion as a checked rule over a page's whole CSS (UI primitives
//! stage 6a, #670, ADR 0043). A small scanner written for the CSS we emit,
//! not a CSS parser: it drops comments, keeps a stack of block preludes
//! (`@media ...`, `@supports ...`, selectors), skips `@keyframes` bodies and
//! judges each declaration of an animation or a transition. Our CSS holds no
//! braces inside strings; an unbalanced brace is reported as a breach
//! (`unreadable`), never passed silently.

#![allow(dead_code)]

/// The text of every `<style>` element of a page, in order.
pub fn all_styles(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find("<style") {
        let after = &rest[at..];
        let Some(open) = after.find('>') else { break };
        let body = &after[open + 1..];
        let Some(close) = body.find("</style>") else {
            break;
        };
        out.push_str(&body[..close]);
        out.push('\n');
        rest = &body[close + "</style>".len()..];
    }
    out
}

const PROPS: [&str; 5] = [
    "animation",
    "animation-name",
    "animation-duration",
    "transition",
    "transition-duration",
];

/// Whether a prelude is the reduced-motion gate.
fn is_gate(prelude: &str) -> bool {
    let p: String = prelude.chars().filter(|c| !c.is_whitespace()).collect();
    p.starts_with("@media") && p.contains("prefers-reduced-motion:no-preference")
}

/// A time token (`1s`, `.3s`, `200ms`) and whether it is zero.
fn time(token: &str) -> Option<bool> {
    let num = token
        .strip_suffix("ms")
        .or_else(|| token.strip_suffix('s'))?;
    let ok = !num.is_empty()
        && num.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && num.bytes().any(|b| b.is_ascii_digit());
    ok.then(|| num.bytes().all(|b| b == b'0' || b == b'.'))
}

/// Whether one declaration outside the gate moves when the visitor asked for
/// less: a literal non-zero time, or an animation with no duration and no
/// motion variable (it would apply its first keyframe and stay there).
fn moves(prop: &str, value: &str) -> bool {
    let value = value.trim().trim_end_matches("!important").trim();
    if value == "none" || value.is_empty() {
        return false;
    }
    let on_vars = value.contains("var(--motion-");
    let tokens = value.split(|c: char| c.is_whitespace() || ",()*+/".contains(c));
    let times: Vec<bool> = tokens.filter_map(time).collect();
    if times.iter().any(|zero| !zero) {
        return true;
    }
    match prop {
        "animation" | "animation-name" => !on_vars && times.is_empty(),
        _ => false,
    }
}

/// One line per breach, "<at-rules> <selector> { <declaration> }": a
/// declaration of `animation`, `animation-name`, `animation-duration`,
/// `transition` or `transition-duration` (not `none`) that is outside
/// `@media` with `prefers-reduced-motion:no-preference` (with or without the
/// space) and whose durations are not all zero or `var(--motion-…)` (alone
/// or inside `calc`). An `animation` with no duration at all outside the
/// gate is a breach.
pub fn motion_breaches(css: &str) -> Vec<String> {
    let mut text = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(at) = rest.find("/*") {
        text.push_str(&rest[..at]);
        match rest[at..].find("*/") {
            Some(end) => rest = &rest[at + end + 2..],
            None => return vec!["unreadable: an open comment".into()],
        }
    }
    text.push_str(rest);

    let mut out = vec![];
    let mut stack: Vec<String> = vec![];
    let mut head = String::new();
    let mut skip = 0usize; // depth inside an @keyframes body
    for c in text.chars() {
        if skip > 0 {
            match c {
                '{' => skip += 1,
                '}' => skip -= 1,
                _ => {}
            }
            continue;
        }
        match c {
            '{' => {
                let prelude = head.trim().to_owned();
                head.clear();
                if prelude.starts_with("@keyframes") || prelude.starts_with("@-webkit-keyframes") {
                    skip = 1;
                } else {
                    stack.push(prelude);
                }
            }
            '}' => {
                let body = std::mem::take(&mut head);
                let Some(selector) = stack.last() else {
                    out.push("unreadable: an unbalanced }".into());
                    return out;
                };
                let gated = stack.iter().any(|p| is_gate(p));
                if !gated && !selector.starts_with('@') {
                    for decl in body.split(';') {
                        let Some((prop, value)) = decl.split_once(':') else {
                            continue;
                        };
                        let prop = prop.trim().to_ascii_lowercase();
                        if PROPS.contains(&prop.as_str()) && moves(&prop, value) {
                            let at: Vec<&str> = stack[..stack.len() - 1]
                                .iter()
                                .map(String::as_str)
                                .collect();
                            out.push(format!(
                                "{} {selector} {{ {prop}:{} }}",
                                at.join(" "),
                                value.trim()
                            ));
                        }
                    }
                }
                stack.pop();
            }
            c => head.push(c),
        }
    }
    if !stack.is_empty() || skip > 0 {
        out.push("unreadable: an unclosed {".into());
    }
    out
}
