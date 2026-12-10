//! Persian-first normalisation for the search copy of a chunk. The original
//! text is never changed: only the indexed copy and the query go through
//! here, so both sides meet on the same form.
//!
//! - Arabic letter variants to Persian: ي ى → ی, ك → ک, ة → ه,
//!   أ إ ٱ آ → ا, ؤ → و
//! - harakat (U+064B–U+065F, U+0670, U+0610–U+061A) and tatweel removed
//! - Persian and Arabic-Indic digits to ASCII
//! - half-space (ZWNJ, U+200C) to a space; joiners and direction marks removed
//! - Latin lower-cased; whitespace collapsed; fa/en mixed text kept as is

/// The normalised form used for indexing and querying. A half-space
/// becomes a space, so `می‌روم` and `می روم` are the same two tokens.
pub fn normalise(s: &str) -> String {
    let mapped: String = s.chars().filter_map(map_char).collect();
    let mut out = String::with_capacity(mapped.len());
    for word in mapped.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.extend(word.chars().flat_map(char::to_lowercase));
    }
    out
}

/// What the index stores for one chunk: the normalised text, plus the
/// joined form of every half-spaced word (`می‌روم` → also `میروم`), so a
/// query typed without the half-space still finds it.
pub fn index_form(s: &str) -> String {
    let mut out = normalise(s);
    let mut joined: Vec<String> = Vec::new();
    for word in s.split_whitespace().filter(|w| w.contains('\u{200C}')) {
        let j = normalise(&word.replace('\u{200C}', ""));
        if !j.is_empty() && !joined.contains(&j) {
            joined.push(j);
        }
    }
    for j in joined {
        out.push(' ');
        out.push_str(&j);
    }
    out
}

fn map_char(c: char) -> Option<char> {
    Some(match c {
        '\u{064A}' | '\u{0649}' => '\u{06CC}', // ي ى → ی
        '\u{0643}' => '\u{06A9}',              // ك → ک
        '\u{0629}' => '\u{0647}',              // ة → ه
        '\u{0623}' | '\u{0625}' | '\u{0671}' | '\u{0622}' => '\u{0627}', // أ إ ٱ آ → ا
        '\u{0624}' => '\u{0648}',              // ؤ → و
        '\u{06F0}'..='\u{06F9}' => digit(c as u32 - 0x06F0),
        '\u{0660}'..='\u{0669}' => digit(c as u32 - 0x0660),
        '\u{200C}' => ' ',
        // harakat, superscript alef, Quranic marks, tatweel, ZWJ, LRM/RLM, BOM
        '\u{064B}'..='\u{065F}'
        | '\u{0670}'
        | '\u{0610}'..='\u{061A}'
        | '\u{0640}'
        | '\u{200D}'
        | '\u{200E}'
        | '\u{200F}'
        | '\u{FEFF}' => return None,
        other => other,
    })
}

fn digit(d: u32) -> char {
    char::from_digit(d, 10).expect("0..=9")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_variants_become_persian() {
        assert_eq!(normalise("كيف"), "کیف");
        assert_eq!(normalise("مدرسة"), "مدرسه");
        assert_eq!(normalise("أحمد إيران"), "احمد ایران");
        assert_eq!(normalise("آب"), "اب");
        assert_eq!(normalise("مؤسسه"), "موسسه");
        assert_eq!(normalise("مصطفى"), "مصطفی");
    }

    #[test]
    fn diacritics_and_tatweel_go() {
        assert_eq!(normalise("كِتَابٌ"), "کتاب");
        assert_eq!(normalise("دنـــدان"), "دندان");
        assert_eq!(normalise("رحمٰن"), "رحمن");
    }

    #[test]
    fn digits_become_ascii() {
        assert_eq!(normalise("۱۴۰۵ و ١٢٣"), "1405 و 123");
    }

    #[test]
    fn half_space_is_a_space_and_both_forms_are_indexed() {
        assert_eq!(normalise("می‌روم"), "می روم");
        assert_eq!(index_form("می‌روم خانه"), "می روم خانه میروم");
        assert_eq!(normalise("a\u{200F}b\u{200D}c"), "abc");
    }

    #[test]
    fn latin_lowercased_mixed_text_kept() {
        assert_eq!(normalise("  SEO  برای   WordPress "), "seo برای wordpress");
    }
}
