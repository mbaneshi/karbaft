//! A pack that carries prices names its currency (ADR 0609, decision 6):
//! `karb pack apply` refuses a pack whose currency differs from the site's,
//! before it writes anything. A pack that carries no price names none and
//! applies on any site.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{
    config::Config, module::Capabilities, module::Module, money::Currency, site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    pack::{self, PackVars},
    pack_demo::{self, Demo},
};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn packs_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

/// A site made in `currency` (the config key is read on the new database).
async fn site_in(currency: Option<Currency>) -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let config = Config {
        currency,
        ..Config::minimal(dir.path())
    };
    let (_app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    (state, dir)
}

fn vars() -> PackVars {
    PackVars::default()
}

fn pack_named(id: &str, currency: Option<Currency>) -> pack::Pack {
    let mut p = pack::from_path(&packs_root().join(id)).unwrap();
    p.demo_only = false;
    p.currency = currency;
    p
}

async fn settings_rows(state: &AppState) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(r#"SELECT "group", value FROM settings ORDER BY "group""#)
        .fetch_all(&state.read_pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_pack_in_another_currency_than_the_site_is_refused_and_writes_nothing() {
    for (site, pack_currency) in [
        (Some(Currency::EUR), Currency::IRR),
        (None, Currency::EUR),
        (Some(Currency::EUR), Currency::USD),
    ] {
        let (state, _d) = site_in(site).await;
        let p = pack_named("one-page", Some(pack_currency));
        let before = settings_rows(&state).await;
        for dry_run in [true, false] {
            let err = pack::apply(&state, &p, &vars(), dry_run)
                .await
                .unwrap_err()
                .to_string();
            let site_code = site.unwrap_or(Currency::IRR).code();
            assert!(
                err.contains(pack_currency.code()) && err.contains(site_code),
                "the refusal names both currencies: {err}"
            );
        }
        assert_eq!(
            settings_rows(&state).await,
            before,
            "a refused apply wrote a setting"
        );
    }
}

#[tokio::test]
async fn a_pack_in_the_sites_currency_applies() {
    for (site, pack_currency) in [
        (Some(Currency::EUR), Currency::EUR),
        (None, Currency::IRR),
        (Some(Currency::IRR), Currency::IRR),
    ] {
        let (state, _d) = site_in(site).await;
        let p = pack_named("one-page", Some(pack_currency));
        pack::apply(&state, &p, &vars(), false).await.unwrap();
    }
}

#[tokio::test]
async fn a_pack_that_names_no_currency_applies_on_any_site() {
    for site in [None, Some(Currency::EUR), Some(Currency::USD)] {
        let (state, _d) = site_in(site).await;
        let p = pack_named("one-page", None);
        pack::apply(&state, &p, &vars(), false).await.unwrap();
    }
}

#[tokio::test]
async fn a_demo_of_another_currency_than_its_pack_is_refused() {
    let (state, _d) = site_in(Some(Currency::EUR)).await;
    let mut p = pack_named("one-page", Some(Currency::EUR));
    let demo = Demo {
        currency: Some(Currency::IRR),
        ..Demo::default()
    };
    let err = pack_demo::effective(&p, &demo).unwrap_err().to_string();
    assert!(err.contains("EUR") && err.contains("IRR"), "{err}");
    // A demo that names the currency of a pack that names none sets it, so the
    // site check sees it.
    p.currency = None;
    let eff = pack_demo::effective(&p, &demo).unwrap();
    assert_eq!(eff.currency, Some(Currency::IRR));
    let err = pack::apply(&state, &eff, &vars(), true)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("IRR") && err.contains("EUR"), "{err}");
}

/// Every key, at any depth, whose name ends in `_rial`.
fn rial_keys(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if k.ends_with("_rial") {
                    out.push(k.clone());
                }
                rial_keys(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| rial_keys(x, out)),
        _ => {}
    }
}

/// The floor under decision 6: a shipped pack or demo that carries a `*_rial`
/// amount says `"currency": "IRR"`, so it is refused on a site in another
/// currency instead of putting rials where cents are counted.
#[test]
fn every_shipped_pack_and_demo_with_prices_names_rial() {
    let mut checked = 0;
    for entry in std::fs::read_dir(packs_root()).unwrap() {
        let dir = entry.unwrap().path();
        for file in ["pack.json", "demo.json"] {
            let path = dir.join(file);
            if !path.is_file() {
                continue;
            }
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let mut keys = Vec::new();
            rial_keys(&v, &mut keys);
            if keys.is_empty() {
                continue;
            }
            checked += 1;
            assert_eq!(
                v.get("currency").and_then(Value::as_str),
                Some("IRR"),
                "{} carries {:?} and must say \"currency\": \"IRR\"",
                path.display(),
                keys
            );
        }
    }
    assert!(checked >= 4, "the demo files with prices were not found");
}
