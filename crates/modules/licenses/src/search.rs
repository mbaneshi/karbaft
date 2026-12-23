//! Search over the licence catalogue (stage 2 of #426): the spelling fold and
//! the ranking, ported from rah-andaz (`src/lib/licenses/search.ts`) so the
//! same query finds the same licences. The catalogue is small (about 5,000
//! rows), so it is ranked in memory: no index, no schema to keep in step.

use std::cmp::Ordering;

/// Combining marks that are neither letters nor numbers; they separate
/// words, as every other mark, sign and space does.
fn mark(c: char) -> bool {
    matches!(c,
        '\u{0300}'..='\u{036F}' | '\u{0610}'..='\u{061A}' | '\u{064B}'..='\u{065F}'
        | '\u{0670}' | '\u{06D6}'..='\u{06DC}' | '\u{06DF}'..='\u{06E4}'
        | '\u{06E7}' | '\u{06E8}' | '\u{06EA}'..='\u{06ED}')
}

/// Folds the spelling variants that make Persian search miss: Arabic ي/ك for
/// Persian ی/ک, hamza and alef forms, diacritics, zero-width joiners and
/// Persian or Arabic digits. Whatever is not a letter or a number becomes
/// one space; the result is trimmed and lower case.
pub fn normalize_fa(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut gap = false;
    for c in text.chars() {
        let c = match c {
            'ي' | 'ى' | 'ئ' => 'ی',
            'ك' => 'ک',
            'ۀ' | 'ة' => 'ه',
            'أ' | 'إ' | 'آ' => 'ا',
            'ؤ' => 'و',
            // Diacritics and the tatweel vanish: they sit inside a word.
            '\u{064B}'..='\u{0652}' | '\u{0670}' | '\u{0640}' => continue,
            '۰'..='۹' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
            '٠'..='٩' => char::from(b'0' + (c as u32 - 0x0660) as u8),
            other => other,
        };
        if (c.is_alphabetic() || c.is_numeric()) && !mark(c) {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            gap = false;
            out.extend(c.to_lowercase());
        } else {
            gap = true;
        }
    }
    out
}

/// What the ranking reads of one licence, already folded by [`normalize_fa`].
#[derive(Debug, Clone, Copy)]
pub struct Folded<'a> {
    pub title: &'a str,
    pub tags: &'a str,
    pub issuer: &'a str,
}

/// The score of one licence for a folded query, or `None` when a word of the
/// query is nowhere in it. Every word must appear in the title, the tags or
/// the issuing body; a title hit outranks a tag hit, which outranks an
/// issuing-body hit; a title that holds the whole query, starts with it or
/// is short ranks higher still.
pub fn score(entry: Folded<'_>, query: &str) -> Option<f64> {
    if query.is_empty() {
        return None;
    }
    let mut score = 0.0;
    for term in query.split(' ') {
        if entry.title.contains(term) {
            score += 10.0;
        } else if entry.tags.contains(term) {
            score += 4.0;
        } else if entry.issuer.contains(term) {
            score += 1.0;
        } else {
            return None;
        }
    }
    if entry.title.contains(query) {
        score += 8.0;
    }
    if entry.title.starts_with(query) {
        score += 4.0;
    }
    let length = entry.title.encode_utf16().count().min(120);
    Some(score - length as f64 / 120.0)
}

/// Stands for «آ» while a text is folded for sorting: [`normalize_fa`] turns
/// «آ» into «ا», but the alphabet has it as its own first letter.
const MADDA: char = '\u{0672}';

/// Persian letters in alphabet order: «آ» (as [`MADDA`]) first, then «ا» and
/// the hamza, as Persian dictionaries and CLDR's `fa` collation have them.
const ALPHABET: &str = "\u{0672}اءبپتثجچحخدذرزژسشصضطظعغفقکگلمنوهی";

/// A sort key that puts Persian text in alphabet order: «آگهی» before
/// «اجازه», پ after ب, گ after ک, which plain code-point order does not.
/// Spelling variants, marks and punctuation are folded as for search.
pub fn sort_key(text: &str) -> Vec<u32> {
    let kept: String = text
        .chars()
        .map(|c| if c == 'آ' { MADDA } else { c })
        .collect();
    normalize_fa(&kept)
        .chars()
        .map(|c| match ALPHABET.chars().position(|a| a == c) {
            Some(i) => 0x11_0000 + i as u32,
            None => c as u32,
        })
        .collect()
}

/// Best first; equal scores in alphabet order of the title.
pub fn by_score(a: (f64, &str), b: (f64, &str)) -> Ordering {
    b.0.partial_cmp(&a.0)
        .unwrap_or(Ordering::Equal)
        .then_with(|| sort_key(a.1).cmp(&sort_key(b.1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_arabic_and_persian_letter_variants() {
        assert_eq!(
            normalize_fa("لبنيات ارگانيك"),
            normalize_fa("لبنیات ارگانیک")
        );
        assert_eq!(normalize_fa("آموزشگاه"), "اموزشگاه");
    }

    #[test]
    fn the_zero_width_non_joiner_and_punctuation_are_spaces() {
        assert_eq!(normalize_fa("کسب‌وکار"), "کسب وکار");
        assert_eq!(normalize_fa("رستوران (سنتی)،  تهران"), "رستوران سنتی تهران");
    }

    #[test]
    fn folds_persian_and_arabic_digits_and_case() {
        assert_eq!(normalize_fa("ماده ۱۸۶"), "ماده 186");
        assert_eq!(normalize_fa("ماده ١٨٦"), "ماده 186");
        assert_eq!(normalize_fa("  ISO 9001 "), "iso 9001");
        assert_eq!(normalize_fa("مُجَوّز"), "مجوز");
        assert_eq!(normalize_fa("…"), "");
    }

    /// The five licences of rah-andaz's own search test.
    fn index() -> Vec<(&'static str, String, String, String)> {
        [
            ("1", "پروانه کسب رستوران", "غذا، پذیرایی", "اتحادیه صنفی"),
            (
                "2",
                "پروانه کسب رستوران سنتی (عرضه قلیان ممنوع است)",
                "غذا",
                "",
            ),
            ("3", "پروانه کسب خرده فروشی لبنیات ارگانيك", "شیر، ماست", ""),
            ("4", "پروانه کسب کافی شاپ", "قهوه، رستوران کوچک", ""),
            ("5", "مجوز آموزشگاه رانندگی", "", "پلیس راهور"),
        ]
        .into_iter()
        .map(|(id, title, tags, issuer)| {
            (
                id,
                normalize_fa(title),
                normalize_fa(tags),
                normalize_fa(issuer),
            )
        })
        .collect()
    }

    fn ids(query: &str) -> Vec<&'static str> {
        let q = normalize_fa(query);
        let index = index();
        let mut found: Vec<(f64, &str, &'static str)> = index
            .iter()
            .filter_map(|(id, title, tags, issuer)| {
                score(
                    Folded {
                        title,
                        tags,
                        issuer,
                    },
                    &q,
                )
                .map(|s| (s, title.as_str(), *id))
            })
            .collect();
        found.sort_by(|a, b| by_score((a.0, a.1), (b.0, b.1)));
        found.into_iter().map(|f| f.2).collect()
    }

    #[test]
    fn an_empty_query_finds_nothing() {
        assert!(ids("   ").is_empty());
    }

    #[test]
    fn title_matches_rank_above_tag_matches_and_shorter_titles_first() {
        assert_eq!(ids("رستوران"), ["1", "2", "4"]);
    }

    #[test]
    fn a_title_is_found_whatever_the_spelling_in_the_data() {
        assert_eq!(ids("لبنیات ارگانیک"), ["3"]);
    }

    #[test]
    fn every_word_must_match_somewhere() {
        assert_eq!(ids("رستوران سنتی"), ["2"]);
        assert!(ids("رستوران رانندگی").is_empty());
    }

    #[test]
    fn tags_and_the_issuing_body_match_too() {
        assert_eq!(ids("ماست"), ["3"]);
        assert_eq!(ids("راهور"), ["5"]);
    }

    #[test]
    fn the_sort_key_follows_the_persian_alphabet() {
        let mut words = vec![
            "گل", "کار", "پدر", "بار", "ژاله", "زر", "یک", "وام", "هنر", "ابر", "آب",
        ];
        words.sort_by_key(|w| sort_key(w));
        assert_eq!(
            words,
            [
                "آب", "ابر", "بار", "پدر", "زر", "ژاله", "کار", "گل", "وام", "هنر", "یک"
            ]
        );
        // «آ» is a letter of its own, before «ا», wherever it stands.
        assert!(sort_key("تصویر آگهی تأسیس") < sort_key("تصویر اجازه اشتغال"));
        // Spelling variants sort as one.
        assert_eq!(sort_key("لبنيات ارگانيك"), sort_key("لبنیات ارگانیک"));
    }
}
