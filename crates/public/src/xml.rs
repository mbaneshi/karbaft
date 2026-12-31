//! What both texts need: a day, and a text inside XML.

/// `YYYY-MM-DD` from a stored timestamp (W3C date, enough for crawlers).
pub(crate) fn day(ts: &str) -> String {
    ts.chars().take(10).collect()
}

pub(crate) fn escape(s: &str) -> String {
    // XML 1.0 has no way to write a control character other than tab and
    // the two line ends, nor U+FFFE and U+FFFF: one pasted into a title is
    // dropped.
    let s: String = s
        .chars()
        .filter(|&c| {
            matches!(c, '\t' | '\n' | '\r')
                || !(c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}'))
        })
        .collect();
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
