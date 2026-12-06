//! Persian text rules (ADR 0004). On save only Arabic yeh/kaf variants are
//! fixed; everything else is stored as typed. Search and uniqueness use
//! `search_key`, which normalizes aggressively.

/// ي (U+064A) and ى (U+0649) become ی (U+06CC); ك (U+0643) becomes ک (U+06A9).
pub fn normalize_on_save(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{064A}' | '\u{0649}' => '\u{06CC}',
            '\u{0643}' => '\u{06A9}',
            other => other,
        })
        .collect()
}

/// Lossy key for search and uniqueness: never shown to users.
pub fn search_key(s: &str) -> String {
    let mapped: String = normalize_on_save(s)
        .chars()
        .filter_map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from_digit(c as u32 - 0x06F0, 10),
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
            '\u{200C}' | '\u{0640}' => None,
            '\u{0629}' => Some('\u{0647}'),
            '\u{0623}' | '\u{0625}' | '\u{0622}' => Some('\u{0627}'),
            other => Some(other),
        })
        .collect();
    mapped
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
