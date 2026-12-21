//! One table of field messages (UI primitives stage 4b, #670): the visitor's
//! wording for each field error code lives once, in the server, and the
//! dashboard's rows for the same codes are generated from it. Refresh the
//! dashboard's copy with
//! `UPDATE_FIXTURES=1 cargo test -p karb-server --test field_messages`.

use karb_core::text::Lang;
use karb_server::action::{FIELD_CODES, FIELD_FALLBACK, field_message};
use karb_server::wording::t;
use serde_json::{Map, Value, json};
use std::path::PathBuf;

fn copy_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/dashboard/src/lib/messages/field-codes.json")
}

/// `{code: {fa, en}}` for every code of the table, and the fallback under "".
fn copy() -> String {
    let row = |key: &str| json!({"fa": t(Lang::Fa, key), "en": t(Lang::En, key)});
    let mut m = Map::new();
    for (code, key) in FIELD_CODES {
        m.insert((*code).to_owned(), row(key));
    }
    m.insert(String::new(), row(FIELD_FALLBACK));
    serde_json::to_string_pretty(&Value::Object(m)).unwrap() + "\n"
}

#[test]
fn the_dashboard_copy_of_the_visitor_messages_is_current() {
    let want = copy();
    let path = copy_path();
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "{} is stale; run UPDATE_FIXTURES=1 cargo test -p karb-server --test field_messages",
        path.display()
    );
}

#[test]
fn booking_and_forms_use_the_one_table() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    for file in ["booking.rs", "forms.rs", "module_pages.rs"] {
        let src = std::fs::read_to_string(dir.join(file)).unwrap();
        for key in FIELD_CODES.iter().map(|(_, k)| *k).chain([FIELD_FALLBACK]) {
            assert!(!src.contains(&format!("\"{key}\"")), "{file} names {key}");
        }
    }
}

#[test]
fn every_code_reads_in_every_language() {
    for lang in [Lang::Fa, Lang::Ar, Lang::En] {
        for (code, key) in FIELD_CODES {
            assert_eq!(field_message(lang, code), t(lang, key), "{code}");
        }
        assert_eq!(field_message(lang, "nope"), t(lang, FIELD_FALLBACK));
    }
    assert_eq!(
        field_message(Lang::Fa, "consent"),
        "برای ثبت درخواست، این گزینه را تیک بزنید."
    );
}
