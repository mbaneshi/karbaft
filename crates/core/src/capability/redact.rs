//! Redaction of personal data before any text reaches an AI provider.
//! Placeholders (`[PHONE_1]`, `[EMAIL_1]`, `[CARD_1]`) are stable within one
//! `Redactor`, and `restore` puts the originals back.

use super::sms::normalize_ir_mobile;
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Redactor {
    /// (kind, canonical value) to placeholder.
    seen: BTreeMap<(&'static str, String), String>,
    /// placeholder to the first original text that produced it.
    originals: BTreeMap<String, String>,
    counts: BTreeMap<&'static str, usize>,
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
    matches!(c, ' ' | '-' | '\u{a0}')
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
            // Phone: longest run of joined tokens (up to 14 digits) that normalizes.
            let mut best = None;
            let mut digits = 0;
            let mut j = k;
            while j < toks.len() && (j == k || joined(toks[j - 1], toks[j])) {
                digits += ndig(toks[j]);
                if digits > 14 {
                    break;
                }
                if digits >= 10 {
                    let text: String = chars[toks[k].0..toks[j].1].iter().collect();
                    if let Some(n) = normalize_ir_mobile(&text) {
                        best = Some((j, n, text));
                    }
                }
                j += 1;
            }
            if let Some((e, canon, text)) = best {
                let p = self.placeholder("PHONE", canon, &text);
                reps.push((toks[k].0, toks[e].1, p));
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
    fn digits_inside_email_are_not_a_phone() {
        assert_eq!(Redactor::default().redact("09123456789@x.ir"), "[EMAIL_1]");
    }
}
