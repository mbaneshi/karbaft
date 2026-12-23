//! What a client template may not carry: a price. A real business would
//! publish it as its own on its first day, so prices, goods and dishes are
//! demo data (`demo.json`). A `demo_only` pack is nothing but samples and is
//! not held to this.

use std::{fs, path::PathBuf};

use karb_server::sample_text::SAMPLE_MARKS;
use serde_json::Value;

const DIGITS: &str = "0123456789۰۱۲۳۴۵۶۷۸۹";

/// A figure followed by a currency, with or without a word for its scale.
fn names_an_amount(text: &str) -> bool {
    ["تومان", "ریال"].iter().any(|currency| {
        text.match_indices(currency).any(|(at, _)| {
            let mut before = text[..at].trim_end();
            for scale in ["هزار", "میلیون", "میلیارد"] {
                before = before.strip_suffix(scale).unwrap_or(before).trim_end();
            }
            before.chars().last().is_some_and(|c| DIGITS.contains(c))
        })
    })
}

fn walk(value: &Value, at: &str, faults: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, v) in map {
                let here = format!("{at}.{key}");
                // A price field holds words such as «تماس بگیرید», never a figure.
                if key.starts_with("price") {
                    let figure = v.is_number()
                        || v.as_str()
                            .is_some_and(|s| s.chars().any(|c| DIGITS.contains(c)));
                    if figure {
                        faults.push(format!("{here}: a filled price"));
                    }
                }
                walk(v, &here, faults);
            }
        }
        Value::Array(list) => {
            for (i, v) in list.iter().enumerate() {
                walk(v, &format!("{at}[{i}]"), faults);
            }
        }
        Value::String(s) if names_an_amount(s) => faults.push(format!("{at}: an amount")),
        _ => {}
    }
}

#[test]
fn an_amount_is_seen_and_plain_words_are_not() {
    for text in ["از ۸۰۰ هزار تومان", "1500000 ریال", "۴ میلیون تومان"]
    {
        assert!(names_an_amount(text), "{text}");
    }
    for text in ["تماس بگیرید", "پرداخت به تومان", "۳ قدم تا سفارش"]
    {
        assert!(!names_an_amount(text), "{text}");
    }
}

#[test]
fn no_client_template_carries_a_price() {
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut faults = Vec::new();
    for entry in fs::read_dir(packs).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(text) = fs::read_to_string(dir.join("pack.json")) else {
            continue;
        };
        let pack: Value = serde_json::from_str(&text).unwrap();
        if pack["demo_only"] == true {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        walk(&pack, &name, &mut faults);
        for row in pack["seed"].as_array().into_iter().flatten() {
            if row["type"] == "shop_product" {
                faults.push(format!(
                    "{name}: goods in a client template ({})",
                    row["key"]
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Every «نمونه» a client template shows is one the first-run checklist
/// finds, or the truthful «نمونه‌کار».
#[test]
fn every_sample_phrase_of_a_client_template_is_one_the_checklist_knows() {
    fn unknown(value: &Value, at: &str, faults: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                for (key, v) in map {
                    unknown(v, &format!("{at}.{key}"), faults);
                }
            }
            Value::Array(list) => {
                for (i, v) in list.iter().enumerate() {
                    unknown(v, &format!("{at}[{i}]"), faults);
                }
            }
            Value::String(s) => {
                let mut rest = s.replace("نمونه‌کار", "");
                for mark in SAMPLE_MARKS {
                    rest = rest.replace(mark, "");
                }
                if rest.contains("نمونه") {
                    faults.push(format!("{at}: {s}"));
                }
            }
            _ => {}
        }
    }
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut faults = Vec::new();
    for entry in fs::read_dir(packs).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(text) = fs::read_to_string(dir.join("pack.json")) else {
            continue;
        };
        let pack: Value = serde_json::from_str(&text).unwrap();
        if pack["demo_only"] == true {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        // What a visitor reads; directions and the assistant's notes are not.
        for part in ["pages", "posts", "site", "chrome", "seed"] {
            unknown(&pack[part], &format!("{name}.{part}"), &mut faults);
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// A template promises nothing in the owner's name: these words only ever
/// state a promise, so no client template carries them.
#[test]
fn no_client_template_promises_a_guarantee_a_return_or_anything_free() {
    let packs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut faults = Vec::new();
    for entry in fs::read_dir(packs).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(text) = fs::read_to_string(dir.join("pack.json")) else {
            continue;
        };
        let pack: Value = serde_json::from_str(&text).unwrap();
        if pack["demo_only"] == true {
            continue;
        }
        for word in ["تضمین", "ضمانت", "رایگان", "مرجوع"] {
            if text.contains(word) {
                faults.push(format!("{}: {word}", dir.display()));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The line a public sample site shows beside each place a visitor can write.
const SAMPLE_SITE_NOTE: &str = "این سایت نمونه است؛ فرم‌ها بسته‌اند و چیزی ثبت نمی‌شود.";

#[test]
fn every_showcase_form_and_booking_has_the_sample_line_and_no_client_template_does() {
    /// Every form or booking block follows the line, in the same container.
    fn check(blocks: &[Value], at: &str, seen: &mut usize, faults: &mut Vec<String>) {
        for (i, block) in blocks.iter().enumerate() {
            if block["type"] == "form" || block["type"] == "booking" {
                *seen += 1;
                let above = i.checked_sub(1).map(|j| &blocks[j]["props"]["text"]);
                if above.is_none_or(|t| t != SAMPLE_SITE_NOTE) {
                    faults.push(format!("{at}: {}", block["id"]));
                }
            }
            if let Some(children) = block["children"].as_array() {
                check(children, at, seen, faults);
            }
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (mut seen, mut faults) = (0, Vec::new());
    for entry in fs::read_dir(root.join("showcases")).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(text) = fs::read_to_string(dir.join("pack.json")) else {
            continue;
        };
        let pack: Value = serde_json::from_str(&text).unwrap();
        for page in pack["pages"].as_array().into_iter().flatten() {
            let at = format!("{} {}", dir.display(), page["slug"]);
            for section in page["doc"]["sections"].as_array().into_iter().flatten() {
                if let Some(blocks) = section["blocks"].as_array() {
                    check(blocks, &at, &mut seen, &mut faults);
                }
            }
        }
    }
    assert!(seen > 0, "no showcase form was read");
    for entry in fs::read_dir(root.join("packs")).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(text) = fs::read_to_string(dir.join("pack.json")) else {
            continue;
        };
        if !serde_json::from_str::<Value>(&text).is_ok_and(|p| p["demo_only"] == true)
            && text.contains(SAMPLE_SITE_NOTE)
        {
            faults.push(format!("{}: the sample site line", dir.display()));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
