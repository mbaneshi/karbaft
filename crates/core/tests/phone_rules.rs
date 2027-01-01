//! The phone rules of Iran and Portugal as they were on 28 December 2026
//! (`d0d7891c7`), kept word for word, against the rules the program runs, over
//! generated inputs. It is what lets the rules move into the country files
//! without changing one answer. The copy below is not to be edited.

use karb_core::types::phone::{
    Country, local_mobile, normalize_international, normalize_ir_mobile, normalize_phone,
};

fn old_normalize_ir_mobile(s: &str) -> Option<String> {
    let mut d = String::new();
    let mut plus = false;
    for (i, c) in s.trim().chars().enumerate() {
        match c {
            '۰'..='۹' => d.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => d.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '0'..='9' => d.push(c),
            '+' if i == 0 => plus = true,
            ' ' | '-' | '\u{a0}' => {}
            _ => return None,
        }
    }
    // Another country's code: not Iranian, however many digits follow.
    if plus && !d.starts_with("98") && !d.starts_with('0') {
        return None;
    }
    let rest = if let Some(r) = d.strip_prefix("0098") {
        r
    } else if let Some(r) = d.strip_prefix("98") {
        r
    } else if let Some(r) = d.strip_prefix('0') {
        r
    } else {
        &d
    };
    (rest.len() == 10 && rest.starts_with('9')).then(|| format!("0{rest}"))
}

fn old_normalize_international(s: &str) -> Option<String> {
    let mut d = String::new();
    let mut plus = false;
    for (i, c) in s.trim().chars().enumerate() {
        match c {
            '۰'..='۹' => d.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => d.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '0'..='9' => d.push(c),
            '+' if i == 0 => plus = true,
            ' ' | '-' | '\u{a0}' => {}
            _ => return None,
        }
    }
    let digits = if plus {
        d.as_str()
    } else {
        d.strip_prefix("00")?
    };
    ((8..=15).contains(&digits.len()) && !digits.starts_with('0')).then(|| format!("+{digits}"))
}

fn old_normalize_phone(s: &str, allow_foreign: bool) -> Option<String> {
    old_normalize_ir_mobile(s).or_else(|| {
        allow_foreign
            .then(|| old_normalize_international(s))
            .flatten()
    })
}

fn old_local_mobile(s: &str, country: Country) -> Option<String> {
    match country {
        Country::Ir => old_normalize_ir_mobile(s),
        Country::Pt => old_normalize_international(s).or_else(|| {
            let n = old_normalize_international(&format!("+{}", s.trim()))?;
            (n.len() == 10 && n.starts_with("+9")).then(|| format!("+351{}", &n[1..]))
        }),
        _ => unreachable!("only Iran and Portugal are asked here"),
    }
}

const PREFIXES: &[&str] = &[
    "", "+", "++", "0", "00", "000", "+0", "98", "+98", "0098", "098", "+980", "351", "+351",
    "00351", "+44", "0044", "+1",
];
const BODIES: &[&str] = &[
    "",
    "0",
    "9",
    "9121234567",
    "09121234567",
    "912345678",
    "91234567",
    "9123456789012",
    "812345678",
    "8121234567",
    "2112345678",
    "123456789012345",
    "1234567",
    "12345678",
    "91234567a",
    "912 345 678",
    "912-345-6789",
    "(912)3456789",
    "912.345.678",
];

fn styled(s: &str, zero: char, gap: &str) -> String {
    let digit = |c: char| match c.to_digit(10) {
        Some(d) => char::from_u32(zero as u32 + d).unwrap(),
        None => c,
    };
    let chars: Vec<String> = s.chars().map(|c| digit(c).to_string()).collect();
    chars.join(gap)
}

/// Every prefix with every body, in three kinds of digits and with the
/// separators a person types; then random strings from a fixed seed.
fn inputs() -> Vec<String> {
    let mut out = vec![];
    for prefix in PREFIXES {
        for body in BODIES {
            for zero in ['0', '۰', '٠'] {
                for gap in ["", " ", "-", "\u{a0}"] {
                    let s = styled(&format!("{prefix}{body}"), zero, gap);
                    out.push(format!("  {s}\n"));
                    out.push(s);
                }
            }
        }
    }
    let alphabet: Vec<char> = "0000111222333555888999999+++ -().a۰۱۳۵۸۹٠٣٥٨٩\u{a0}"
        .chars()
        .collect();
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    for _ in 0..200_000 {
        let len = next() % 18;
        out.push(
            (0..len)
                .map(|_| alphabet[next() % alphabet.len()])
                .collect(),
        );
    }
    out
}

#[test]
fn the_rules_answer_as_they_did() {
    let (mut iran, mut portugal, mut abroad) = (0, 0, 0);
    for s in inputs() {
        let ir = old_local_mobile(&s, Country::Ir);
        let pt = old_local_mobile(&s, Country::Pt);
        let any = old_normalize_international(&s);
        iran += usize::from(ir.is_some());
        portugal += usize::from(pt.is_some());
        abroad += usize::from(any.is_some());
        assert_eq!(local_mobile(&s, Country::Ir), ir, "IR {s:?}");
        assert_eq!(local_mobile(&s, Country::Pt), pt, "PT {s:?}");
        assert_eq!(
            normalize_ir_mobile(&s),
            old_normalize_ir_mobile(&s),
            "{s:?}"
        );
        assert_eq!(normalize_international(&s), any, "{s:?}");
        for foreign in [false, true] {
            let old = old_normalize_phone(&s, foreign);
            assert_eq!(normalize_phone(&s, foreign), old, "{foreign} {s:?}");
        }
    }
    // The inputs reach each rule often, both ways.
    assert!(
        iran > 500 && portugal > 500 && abroad > 500,
        "{iran} {portugal} {abroad}"
    );
}
