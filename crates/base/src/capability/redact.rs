//! Redaction of personal data before any text reaches an AI provider.
//! Placeholders (`[PHONE_1]`, `[EMAIL_1]`, `[CARD_1]`) are stable within one
//! `Redactor`, and `restore` puts the originals back.

use crate::types::phone::{normalize_international, normalize_ir_mobile};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Redactor {
    /// (kind, canonical value) to placeholder.
    seen: BTreeMap<(&'static str, String), String>,
    /// placeholder to the first original text that produced it.
    originals: BTreeMap<String, String>,
    counts: BTreeMap<&'static str, usize>,
}

/// Counts only: the maps hold the personal data this type exists to hide.
impl std::fmt::Debug for Redactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Redactor")
            .field("counts", &self.counts)
            .finish_non_exhaustive()
    }
}

fn digit_val(c: char) -> Option<u8> {
    match c {
        '0'..='9' => Some(c as u8 - b'0'),
        '۰'..='۹' => Some((c as u32 - '۰' as u32) as u8),
        '٠'..='٩' => Some((c as u32 - '٠' as u32) as u8),
        _ => None,
    }
}

fn is_sep(c: char) -> bool {
    matches!(c, ' ' | '-' | '\u{a0}' | '.' | '/')
}

/// Record-id spans (start, end exclusive) in `chars`: a token shaped exactly
/// like a UUID (8-4-4-4-12 hex digits) that stands alone and holds at least
/// one letter. Its digit groups are part of an id, not a phone or a card
/// number, so they are left as they are. A token of the same shape made of
/// decimal digits only is not an id for this purpose and is scanned as usual.
fn record_id_spans(chars: &[char]) -> Vec<(usize, usize)> {
    const LEN: usize = 36;
    const HYPHENS: [usize; 4] = [8, 13, 18, 23];
    let mut out = Vec::new();
    let mut i = 0;
    while i + LEN <= chars.len() {
        let span = &chars[i..i + LEN];
        let shaped = span.iter().enumerate().all(|(n, c)| {
            if HYPHENS.contains(&n) {
                *c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        });
        let alone = (i == 0 || !chars[i - 1].is_ascii_alphanumeric())
            && chars
                .get(i + LEN)
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        if shaped && alone && span.iter().any(char::is_ascii_alphabetic) {
            out.push((i, i + LEN));
            i += LEN;
        } else {
            i += 1;
        }
    }
    out
}

/// Email spans (start, end exclusive) in `chars`.
fn email_spans(chars: &[char]) -> Vec<(usize, usize)> {
    let local = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let domain = |c: char| c.is_ascii_alphanumeric() || ".-".contains(c);
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        if c != '@' {
            continue;
        }
        let mut s = i;
        while s > 0 && local(chars[s - 1]) {
            s -= 1;
        }
        let mut e = i + 1;
        while e < chars.len() && domain(chars[e]) {
            e += 1;
        }
        while e > i + 1 && matches!(chars[e - 1], '.' | '-') {
            e -= 1;
        }
        let dom = &chars[i + 1..e];
        let dot_ok = dom
            .iter()
            .position(|&c| c == '.')
            .is_some_and(|p| p > 0 && p + 1 < dom.len());
        if s < i && dot_ok && out.last().is_none_or(|&(_, pe)| s >= pe) {
            out.push((s, e));
        }
    }
    out
}

impl Redactor {
    fn placeholder(&mut self, kind: &'static str, canon: String, original: &str) -> String {
        if let Some(p) = self.seen.get(&(kind, canon.clone())) {
            return p.clone();
        }
        let n = self.counts.entry(kind).or_insert(0);
        *n += 1;
        let p = format!("[{kind}_{n}]");
        self.seen.insert((kind, canon), p.clone());
        self.originals.insert(p.clone(), original.to_owned());
        p
    }

    pub fn redact(&mut self, s: &str) -> String {
        let chars: Vec<char> = s.chars().collect();
        let mut taken = vec![false; chars.len()];
        // (start, end, replacement)
        let mut reps: Vec<(usize, usize, String)> = Vec::new();

        for (a, b) in email_spans(&chars) {
            let text: String = chars[a..b].iter().collect();
            let p = self.placeholder("EMAIL", text.to_lowercase(), &text);
            taken[a..b].iter_mut().for_each(|t| *t = true);
            reps.push((a, b, p));
        }

        // A record id is not scanned for digits: three of its groups can
        // read as an international number, and the model would get an id
        // with a placeholder in its middle.
        for (a, b) in record_id_spans(&chars) {
            taken[a..b].iter_mut().for_each(|t| *t = true);
        }

        // Digit tokens: maximal runs of digits not already taken; a '+'
        // directly before a token belongs to it.
        let mut toks: Vec<(usize, usize)> = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            if !taken[i] && digit_val(chars[i]).is_some() {
                let mut j = i;
                while j < chars.len() && !taken[j] && digit_val(chars[j]).is_some() {
                    j += 1;
                }
                let start = if i > 0 && chars[i - 1] == '+' && !taken[i - 1] {
                    i - 1
                } else {
                    i
                };
                toks.push((start, j));
                i = j;
            } else {
                i += 1;
            }
        }
        let ndig = |(a, b): (usize, usize)| {
            chars[a..b]
                .iter()
                .filter(|c| digit_val(**c).is_some())
                .count()
        };
        // Tokens a and b are neighbours when only separators lie between them.
        let joined = |x: (usize, usize), y: (usize, usize)| {
            x.1 < y.0 && chars[x.1..y.0].iter().all(|&c| is_sep(c))
        };
        // `(0912) 345 6789`: the first gap may close a `(` opened before the
        // first token.
        let closes_paren = |x: (usize, usize), y: (usize, usize)| {
            x.1 < y.0 && chars[x.1] == ')' && chars[x.1 + 1..y.0].iter().all(|&c| is_sep(c))
        };

        let mut k = 0;
        while k < toks.len() {
            // Card first, so no digit run is caught twice.
            let mut card_end = None;
            if ndig(toks[k]) == 16 && chars[toks[k].0] != '+' {
                card_end = Some(k);
            } else if k + 3 < toks.len()
                && (k..k + 4).all(|x| ndig(toks[x]) == 4 && chars[toks[x].0] != '+')
                && (k..k + 3)
                    .all(|x| joined(toks[x], toks[x + 1]) && toks[x + 1].0 - toks[x].1 == 1)
            {
                card_end = Some(k + 3);
            }
            if let Some(e) = card_end {
                let (a, b) = (toks[k].0, toks[e].1);
                let text: String = chars[a..b].iter().collect();
                let canon: String = chars[a..b]
                    .iter()
                    .filter_map(|&c| digit_val(c))
                    .map(|d| char::from(b'0' + d))
                    .collect();
                let p = self.placeholder("CARD", canon, &text);
                reps.push((a, b, p));
                k = e + 1;
                continue;
            }
            // Phone: longest run of joined tokens (up to 15 digits) that normalizes
            // as an Iranian mobile or an international number.
            let first = toks[k].0;
            let open = first > 0 && chars[first - 1] == '(' && !taken[first - 1];
            let mut paren = false;
            let mut best = None;
            let mut digits = 0;
            let mut j = k;
            while j < toks.len() {
                if j > k && !joined(toks[j - 1], toks[j]) {
                    if j == k + 1 && open && closes_paren(toks[k], toks[j]) {
                        paren = true;
                    } else {
                        break;
                    }
                }
                // A token that opens with `+` starts the next number.
                if j > k && chars[toks[j].0] == '+' {
                    break;
                }
                digits += ndig(toks[j]);
                if digits > 15 {
                    break;
                }
                if digits >= 8 {
                    let canon: String = chars[first..toks[j].1]
                        .iter()
                        .filter_map(|&c| digit_val(c))
                        .map(|d| char::from(b'0' + d))
                        .collect();
                    // An international number needs its `+` or `00`.
                    let plus = if chars[first] == '+' { "+" } else { "" };
                    let found = if digits >= 10 {
                        normalize_ir_mobile(&format!("{plus}{canon}"))
                    } else {
                        None
                    }
                    .or_else(|| normalize_international(&format!("{plus}{canon}")));
                    if let Some(n) = found {
                        best = Some((j, n));
                    }
                }
                j += 1;
            }
            if let Some((e, canon)) = best {
                let a = if paren && e > k { first - 1 } else { first };
                let text: String = chars[a..toks[e].1].iter().collect();
                let p = self.placeholder("PHONE", canon, &text);
                reps.push((a, toks[e].1, p));
                k = e + 1;
            } else {
                k += 1;
            }
        }

        reps.sort_by_key(|r| r.0);
        let mut out = String::with_capacity(s.len());
        let mut pos = 0;
        for (a, b, p) in reps {
            out.extend(&chars[pos..a]);
            out.push_str(&p);
            pos = b;
        }
        out.extend(&chars[pos..]);
        out
    }

    /// Put the originals back. A placeholder shared by several forms of one
    /// value (`0912…` and `+98 912…`) restores to the first form seen.
    pub fn restore(&self, s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(a) = rest.find('[') {
            out.push_str(&rest[..a]);
            let tail = &rest[a..];
            match tail.find(']').map(|e| (e, &tail[..=e])) {
                Some((e, ph)) if self.originals.contains_key(ph) => {
                    out.push_str(&self.originals[ph]);
                    rest = &tail[e + 1..];
                }
                _ => {
                    out.push('[');
                    rest = &tail[1..];
                }
            }
        }
        out.push_str(rest);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOBILE: &str = "تماس: ۰۹۱۲ ۳۴۵ ۶۷۸۹ یا +98 912-345-6789";
    const MAIL_CARD: &str = "a.b@x.ir 6037-9911-2233-4455";
    const PRICE: &str = "قیمت ۱۵۰۰۰۰۰۰۰۰ ریال می‌شود";

    #[test]
    fn redact_mobile_all_digit_forms() {
        assert_eq!(
            Redactor::default().redact(MOBILE),
            "تماس: [PHONE_1] یا [PHONE_1]"
        );
        assert_eq!(
            Redactor::default().redact("٠٩١٢٣٤٥٦٧٨٩ و 0098 912 345 6789"),
            "[PHONE_1] و [PHONE_1]"
        );
    }

    #[test]
    fn a_record_id_keeps_its_digits() {
        // Three groups of this id read as `0098 9123 4567`, an international number.
        let id = "01a29c1e-0098-9123-4567-85c2a845ff85";
        let line = format!("[context] page {id} /home");
        assert_eq!(Redactor::default().redact(&line), line);
        // A phone beside an id is still replaced, and so is one in the same text.
        let text = format!("{id} تماس: ۰۹۱۲ ۳۴۵ ۶۷۸۹ یا 0098 912 345 6789");
        assert_eq!(
            Redactor::default().redact(&text),
            format!("{id} تماس: [PHONE_1] یا [PHONE_1]")
        );
        // Only the exact shape, standing alone, with a letter in it.
        for not_an_id in [
            // decimal digits only: scanned as usual
            "01229011-0098-9123-4567-852284500085",
            // glued to more text
            "x01a29c1e-0098-9123-4567-85c2a845ff85",
            "01a29c1e-0098-9123-4567-85c2a845ff85f",
            // one group short
            "01a29c1e-0098-9123-4567",
        ] {
            assert!(
                Redactor::default().redact(not_an_id).contains("[PHONE_1]"),
                "{not_an_id} should still be scanned"
            );
        }
    }

    #[test]
    fn redact_email_and_card() {
        assert_eq!(Redactor::default().redact(MAIL_CARD), "[EMAIL_1] [CARD_1]");
        assert_eq!(Redactor::default().redact("6037991122334455"), "[CARD_1]");
    }

    #[test]
    fn redact_leaves_prices_and_zwnj() {
        let out = Redactor::default().redact(PRICE);
        assert_eq!(out, PRICE);
        assert_eq!(out.as_bytes(), PRICE.as_bytes());
    }

    #[test]
    fn restore_roundtrip() {
        for x in [MAIL_CARD, PRICE, "x ۰۹۱۲۳۴۵۶۷۸۹ و y@z.com و ۰۹۳۵۱۲۳۴۵۶۷"]
        {
            let mut r = Redactor::default();
            let red = r.redact(x);
            assert_eq!(r.restore(&red), x);
        }
        // One placeholder, two spellings: both restore to the first spelling.
        let mut r = Redactor::default();
        let red = r.redact(MOBILE);
        assert_eq!(r.restore(&red), "تماس: ۰۹۱۲ ۳۴۵ ۶۷۸۹ یا ۰۹۱۲ ۳۴۵ ۶۷۸۹");
    }

    #[test]
    fn numbering_is_per_kind_and_stable() {
        let mut r = Redactor::default();
        assert_eq!(
            r.redact("a@x.ir 09121111111 b@x.ir 09122222222 a@x.ir"),
            "[EMAIL_1] [PHONE_1] [EMAIL_2] [PHONE_2] [EMAIL_1]"
        );
        assert_eq!(r.redact("09122222222"), "[PHONE_2]");
    }

    #[test]
    fn redact_mobile_with_dots_slashes_and_parens() {
        for (i, o) in [
            ("(0912) 345 6789", "[PHONE_1]"),
            ("زنگ: (۰۹۱۲)۳۴۵۶۷۸۹ لطفا", "زنگ: [PHONE_1] لطفا"),
            ("0912.345.6789", "[PHONE_1]"),
            ("0912/345/6789", "[PHONE_1]"),
            ("(0912 345 6789)", "([PHONE_1])"),
        ] {
            let mut r = Redactor::default();
            let red = r.redact(i);
            assert_eq!(red, o, "{i}");
            assert_eq!(r.restore(&red), i, "{i}");
        }
    }

    #[test]
    fn redact_leaves_decimals_dates_and_prices_with_dots() {
        for s in [
            "۱۲.۵ متر",
            "12.5",
            "تاریخ ۱۴۰۳/۰۹/۱۶",
            "1403/09/16",
            "قیمت 1.500.000 تومان",
            "(بند 3) ماده‌ی ۱۲",
        ] {
            assert_eq!(Redactor::default().redact(s), s);
        }
        assert_eq!(
            Redactor::default().redact("1403/09/16 09123456789"),
            "1403/09/16 [PHONE_1]"
        );
    }

    #[test]
    fn debug_shows_counts_not_values() {
        let mut r = Redactor::default();
        r.redact("a.b@x.ir 09123456789 6037-9911-2233-4455");
        let d = format!("{r:?}");
        for v in ["a.b@x.ir", "0912", "345", "6789", "6037", "4455"] {
            assert!(!d.contains(v), "{d}");
        }
        assert!(d.contains("PHONE"), "{d}");
    }

    #[test]
    fn digits_inside_email_are_not_a_phone() {
        assert_eq!(Redactor::default().redact("09123456789@x.ir"), "[EMAIL_1]");
    }

    #[test]
    fn a_number_from_abroad_is_not_the_iranian_one_with_its_digits() {
        let mut r = Redactor::default();
        let s = "+961 3 123 456 or 0961 312 3456";
        let red = r.redact(s);
        assert_eq!(red, "[PHONE_1] or [PHONE_2]");
        assert_eq!(r.restore(&red), s);
    }

    #[test]
    fn redact_international_numbers() {
        for (i, o) in [
            ("call +44 20 7946 0958 today", "call [PHONE_1] today"),
            ("0044 20 7946 0958", "[PHONE_1]"),
            ("+971-50-123-4567.", "[PHONE_1]."),
            ("+۴۴ ۲۰ ۷۹۴۶ ۰۹۵۸", "[PHONE_1]"),
            ("(+1) 415 555 0100", "[PHONE_1]"),
        ] {
            let mut r = Redactor::default();
            let red = r.redact(i);
            assert_eq!(red, o, "{i}");
            assert!(!red.contains("7946") && !red.contains("4567"), "{red}");
        }
        // Two spellings of one number share a placeholder; restore round-trips.
        let mut r = Redactor::default();
        let x = "+44 20 7946 0958 or 0044 20 7946 0958 and +49 30 1234 5678";
        let red = r.redact(x);
        assert_eq!(red, "[PHONE_1] or [PHONE_1] and [PHONE_2]");
        assert_eq!(
            r.restore(&red),
            "+44 20 7946 0958 or +44 20 7946 0958 and +49 30 1234 5678"
        );
    }

    #[test]
    fn international_numbers_do_not_catch_prices_years_or_short_ids() {
        for s in [
            "قیمت 1500000000 ریال",
            "order 12345678 shipped",
            "year 2026 and 1405",
            "+5 items, +12 more",
            "SKU 0012-34",
        ] {
            assert_eq!(Redactor::default().redact(s), s, "{s}");
        }
    }

    #[test]
    fn an_iranian_number_with_plus_98_is_still_the_iranian_one() {
        let mut r = Redactor::default();
        assert_eq!(
            r.redact("+98 912 345 6789 و 09123456789"),
            "[PHONE_1] و [PHONE_1]"
        );
    }
}
