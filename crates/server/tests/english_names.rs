//! An English dashboard shows no Persian from the program. The names are
//! served in Persian, and the dashboard holds their English
//! (`web/dashboard/src/lib/serverNames.ts`). This test asks a running program
//! for those reads and names every text that has no entry, so a new field
//! cannot be forgotten. The rules below are the dashboard's.

use axum::{
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use tower::ServiceExt;

const SHOWN: [&str; 10] = [
    "label",
    "label_plural",
    "title",
    "description",
    "hint",
    "text",
    "x-label",
    "x-labels",
    "x-hint",
    "x-description",
];

/// A form's button text when the page sets none: visitors read it in the
/// site's language and it is saved with the page, so the dashboard's language
/// does not change it.
const SITE_TEXT: &str = ".submit_label.default";

const DASHBOARD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/dashboard/src/lib");

fn persian(s: &str) -> bool {
    s.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c))
}

/// Every Persian text of `v`, with whether the dashboard would translate it
/// where it stands.
fn texts(v: &Value, at: &str, shown: bool, sample: bool, out: &mut Vec<(String, String, bool)>) {
    match v {
        Value::String(s) if persian(s) => out.push((at.into(), s.clone(), shown || sample)),
        Value::Array(a) => a.iter().for_each(|x| texts(x, at, shown, sample, out)),
        Value::Object(o) => {
            for (k, x) in o {
                let held = SHOWN.contains(&k.as_str())
                    && (x.is_string() || x.is_array() || k == "x-labels");
                // Inside a map of texts the keys are the stored choices.
                let held = held || (shown && at.ends_with(".x-labels"));
                texts(
                    x,
                    &format!("{at}.{k}"),
                    held,
                    sample || k == "fixtures",
                    out,
                );
            }
        }
        _ => {}
    }
}

/// Whether `fa` is what the pattern `key` (`{}` or `{=}` for the gaps) composes.
fn composed(key: &str, fa: &str, names: &BTreeMap<String, String>) -> bool {
    let mut parts = key.split("{}").flat_map(|p| p.split("{=}"));
    let Some(mut rest) = fa.strip_prefix(parts.next().unwrap_or_default()) else {
        return false;
    };
    let gaps: Vec<bool> = key
        .match_indices('{')
        .map(|(i, _)| key[i..].starts_with("{=}"))
        .collect();
    for (keep, part) in gaps.into_iter().zip(parts) {
        let end = if part.is_empty() {
            Some(rest.len())
        } else {
            rest.find(part)
        };
        let Some(end) = end else { return false };
        let held = &rest[..end];
        // A name inside a sentence needs its own entry; a number does not.
        if !keep
            && persian(held)
            && !names.contains_key(held)
            && held.chars().any(char::is_alphabetic)
        {
            return false;
        }
        rest = &rest[end + part.len()..];
    }
    rest.is_empty()
}

/// Every English name the dashboard has: the shared file, and each module's own
/// in its folder (`routes/<module>/names/en.json`). The folders are looked up, so
/// a module that brings its names is not entered here.
fn dictionary() -> BTreeMap<String, String> {
    let read = |file: &str| -> BTreeMap<String, String> {
        serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
    };
    let mut all = read(&format!("{DASHBOARD}/messages/en/server-names.json"));
    for folder in std::fs::read_dir(format!("{DASHBOARD}/../routes")).unwrap() {
        let file = folder.unwrap().path().join("names/en.json");
        if !file.exists() {
            continue;
        }
        for (fa, en) in read(file.to_str().unwrap()) {
            let other = all.insert(fa.clone(), en.clone());
            assert!(
                other.as_ref().is_none_or(|o| *o == en),
                "{fa} has two English names: {other:?} and {en} ({})",
                file.display()
            );
        }
    }
    all
}

#[test]
fn the_dashboard_and_this_test_read_the_same_list() {
    let code = std::fs::read_to_string(format!("{DASHBOARD}/serverNames.ts")).unwrap();
    for name in SHOWN {
        assert!(code.contains(&format!("'{name}'")), "{name}");
    }
    for path in paths() {
        assert!(code.contains(&format!("'{path}'")), "{path}");
    }
}

#[test]
fn an_english_entry_is_english() {
    for (fa, en) in dictionary() {
        assert!(!persian(&en), "{fa} => {en}");
    }
}

fn paths() -> [&'static str; 7] {
    [
        "/v1/schema",
        "/v1/modules",
        "/v1/views",
        "/v1/compositions/shipped",
        "/v1/daftar/tables",
        "/v1/mcp/types",
        "/v1/api/names",
    ]
}

#[tokio::test]
async fn every_served_name_has_english() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let login = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "admin", "password": "pw-123456"}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(login).await.unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();

    let names = dictionary();
    let patterns: Vec<&String> = names.keys().filter(|k| k.contains('{')).collect();
    let mut missing = BTreeSet::new();
    let mut unreachable = BTreeSet::new();
    let mut read = 0;
    for path in paths() {
        let get = Request::get(path)
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(get).await.unwrap();
        // A build without a module has no route for its read.
        if res.status() == 404 {
            continue;
        }
        assert!(res.status().is_success(), "{path}: {}", res.status());
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let mut out = Vec::new();
        texts(
            &serde_json::from_slice(&body).unwrap(),
            path,
            false,
            false,
            &mut out,
        );
        read += out.len();
        for (at, fa, translated) in out {
            if at.ends_with(SITE_TEXT) {
                continue;
            }
            if !translated {
                unreachable.insert(format!("{at}: {fa}"));
            } else if !names.contains_key(&fa) && !patterns.iter().any(|p| composed(p, &fa, &names))
            {
                missing.insert(fa);
            }
        }
    }
    assert!(read > 500, "the reads answered almost nothing: {read}");
    assert!(
        unreachable.is_empty(),
        "Persian at a key the dashboard does not translate:\n{}",
        unreachable.into_iter().collect::<Vec<_>>().join("\n")
    );
    assert!(
        missing.is_empty(),
        "add these to web/dashboard/src/lib/messages/en/server-names.json:\n{}",
        missing.into_iter().collect::<Vec<_>>().join("\n")
    );
}
