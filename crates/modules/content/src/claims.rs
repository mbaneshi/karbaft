//! Every number in a draft comes from a record the draft names.
//!
//! The command that files a draft reads each source again, as a public
//! reader, refuses one that does not exist or is not public, and hands the
//! records' data here. What cannot be checked by comparing, a claim in
//! words or a number written in words, stays for the owner's eye: the card
//! asks for it.

use crate::draft::{Draft, digit};
use karb_core::sdk::{CommandError, FieldErrors};
use serde_json::Value;
use std::collections::HashSet;

/// A number as written: its value in thousandths, after a scale word and,
/// for toman, times ten (records hold rial).
struct Number {
    milli: i128,
    text: String,
}

fn numbers(text: &str) -> Vec<Number> {
    let chars: Vec<char> = text.chars().collect();
    let at = |i: usize| chars.get(i).copied();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if digit(chars[i]).is_none() {
            i += 1;
            continue;
        }
        let start = i;
        let (mut whole, mut part, mut places) = (0_i128, 0_i128, 0_u32);
        let mut decimal = false;
        while i < chars.len() {
            if let Some(d) = digit(chars[i]) {
                let d = i128::from(d.to_digit(10).expect("a digit"));
                if decimal {
                    if places < 3 {
                        part = part * 10 + d;
                        places += 1;
                    }
                } else {
                    whole = whole.saturating_mul(10).saturating_add(d);
                }
                i += 1;
                continue;
            }
            let next_is_digit = at(i + 1).and_then(digit).is_some();
            if next_is_digit && !decimal && matches!(chars[i], ',' | '٬') {
                i += 1;
                continue;
            }
            if next_is_digit && !decimal && matches!(chars[i], '.' | '٫') {
                decimal = true;
                i += 1;
                continue;
            }
            break;
        }
        let written: String = chars[start..i].iter().collect();
        let mut milli = whole
            .saturating_mul(1000)
            .saturating_add(part * 10_i128.pow(3 - places));
        let rest: String = chars[i..].iter().take(24).collect();
        let mut rest = rest.trim_start();
        for (word, by) in [
            ("هزار", 1_000),
            ("میلیون", 1_000_000),
            ("میلیارد", 1_000_000_000),
        ] {
            if let Some(after) = rest.strip_prefix(word) {
                milli = milli.saturating_mul(by);
                rest = after.trim_start();
                break;
            }
        }
        if rest.starts_with("تومان") || rest.starts_with("تومن") {
            milli = milli.saturating_mul(10);
        }
        found.push(Number {
            milli,
            text: written,
        });
    }
    found
}

/// The numbers a record holds, without its identity and time stamps.
fn held(value: &Value, into: &mut HashSet<i128>) {
    match value {
        Value::Number(n) => into.extend(numbers(&n.to_string()).iter().map(|n| n.milli)),
        Value::String(s) => into.extend(numbers(s).iter().map(|n| n.milli)),
        Value::Array(list) => list.iter().for_each(|v| held(v, into)),
        Value::Object(map) => map
            .iter()
            .filter(|(k, _)| k.as_str() != "id" && !k.ends_with("_id") && !k.ends_with("_at"))
            .for_each(|(_, v)| held(v, into)),
        Value::Null | Value::Bool(_) => {}
    }
}

/// Refuses a draft that holds a number none of `records` holds, naming the
/// numbers so that the writer can correct itself.
pub fn check_numbers(draft: &Draft, records: &[Value]) -> Result<(), CommandError> {
    let mut known = HashSet::new();
    records.iter().for_each(|r| held(r, &mut known));
    let mut errors = FieldErrors::default();
    for (field, text) in [("/title", &draft.title), ("/body", &draft.body)] {
        let unknown: Vec<String> = numbers(text)
            .into_iter()
            .filter(|n| !known.contains(&n.milli))
            .map(|n| n.text)
            .collect();
        if !unknown.is_empty() {
            errors.insert(
                field.to_owned(),
                "content.unknown_number".to_owned(),
                format!("این عددها در رکوردهای منبع نیست: {}", unknown.join("، ")),
            );
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Invalid(errors))
    }
}
