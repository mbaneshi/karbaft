//! The foreign payment blocks, `[ifthenpay]` and `[stripe]`, from a config file to a working
//! provider, against a fake server on 127.0.0.1. No real account, no real key: the keys are made
//! here, and the tests prove that what reaches the fake is the content of the key file.

use axum::{
    Json, Router,
    extract::{Query, State},
    http::HeaderMap,
    routing::get,
};
use karb_core::capability::Inquiry;
use karb_core::config::Config;
use karb_server::app::capabilities;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

fn rand_tail() -> String {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{n:x}")
}

/// A fake server that remembers what it was sent.
#[derive(Clone, Default)]
struct Seen {
    bearer: Arc<Mutex<Vec<String>>>,
    queries: Arc<Mutex<Vec<HashMap<String, String>>>>,
}

async fn fake(seen: Seen) -> url::Url {
    async fn stripe_session(State(s): State<Seen>, h: HeaderMap) -> Json<Value> {
        let auth = h
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        s.bearer.lock().unwrap().push(auth.to_owned());
        Json(
            json!({"id":"cs_paid","status":"complete","payment_status":"paid",
            "amount_total":4500,"currency":"eur","payment_intent":"pi_1",
            "client_reference_id":"order:7"}),
        )
    }
    async fn mbway_status(
        State(s): State<Seen>,
        Query(q): Query<HashMap<String, String>>,
    ) -> Json<Value> {
        s.queries.lock().unwrap().push(q);
        Json(json!({"Status":"000"}))
    }
    let app = Router::new()
        .route("/v1/checkout/sessions/{id}", get(stripe_session))
        .route("/spg/payment/mbway/status", get(mbway_status))
        .with_state(seen);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    format!("http://{addr}/").parse().unwrap()
}

struct Site {
    dir: tempfile::TempDir,
}

impl Site {
    fn new() -> Site {
        Site {
            dir: tempfile::tempdir().unwrap(),
        }
    }
    fn key(&self, name: &str, content: &str) -> PathBuf {
        let p = self.dir.path().join(name);
        std::fs::write(&p, content).unwrap();
        p
    }
    /// The config text, then loaded the way the program loads it.
    fn load(&self, body: &str) -> anyhow::Result<Config> {
        let path = self.dir.path().join("site.toml");
        let head = format!(
            "data_dir = \"{}\"\nbind = \"127.0.0.1:0\"\nbase_url = \"http://x/\"\n",
            self.dir.path().join("data").display()
        );
        std::fs::write(&path, head + body).unwrap();
        Config::load_with_credentials(&path, None)
    }
}

fn q(p: &Path) -> String {
    p.display().to_string()
}

#[tokio::test]
async fn the_stripe_block_gives_a_provider_that_uses_the_key_file() {
    let (secret, hook) = (
        format!("sk_test_{}", rand_tail()),
        format!("whsec_{}", rand_tail()),
    );
    let seen = Seen::default();
    let base = fake(seen.clone()).await;
    let site = Site::new();
    let (k, w) = (
        site.key("stripe.key", &format!("{secret}\n")),
        site.key("hook.key", &hook),
    );
    let config = site
        .load(&format!(
            "lane = \"foreign\"\n[stripe]\nsecret_key_file = \"{}\"\nwebhook_secret_file = \"{}\"\napi_version = \"2000-01-01.test\"\napi_base = \"{base}\"\n",
            q(&k),
            q(&w)
        ))
        .unwrap();
    let caps = capabilities(&config).unwrap();
    let p = caps.payments().unwrap();
    assert_eq!(p.id(), "stripe");
    let s = p.verify_money("cs_paid").await.unwrap();
    assert_eq!(s.amount.minor_units, 4500);
    assert_eq!(seen.bearer.lock().unwrap()[0], format!("Bearer {secret}"));
    let shown = format!("{config:?} {caps:?}");
    assert!(
        !shown.contains(&secret) && !shown.contains(&hook),
        "{shown}"
    );
}

#[tokio::test]
async fn the_ifthenpay_block_gives_a_provider_that_uses_the_key_file() {
    let key = format!("mbway-{}", rand_tail());
    let seen = Seen::default();
    let base = fake(seen.clone()).await;
    let site = Site::new();
    let k = site.key("mbway.key", &key);
    let config = site
        .load(&format!(
            "lane = \"foreign\"\n[ifthenpay]\nmbway_key_file = \"{}\"\napi_base = \"{base}\"\n",
            q(&k)
        ))
        .unwrap();
    let caps = capabilities(&config).unwrap();
    let p = caps.payments().unwrap();
    assert_eq!(p.id(), "ifthenpay");
    assert!(matches!(
        p.inquire("mbway:req-1:4500").await.unwrap(),
        Inquiry::Verified(_)
    ));
    let sent = seen.queries.lock().unwrap()[0].clone();
    assert_eq!(sent["mbWayKey"], key);
    assert_eq!(sent["requestId"], "req-1");
    assert!(!format!("{config:?} {caps:?}").contains(&key));
}

#[test]
fn a_bare_key_name_is_read_from_the_sites_key_folder() {
    let site = Site::new();
    let dir = site.dir.path().join("site.d");
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("stripe.key"), "sk_test_abc").unwrap();
    let config = site
        .load(
            "lane = \"foreign\"\n[stripe]\nsecret_key_file = \"stripe.key\"\napi_version = \"v\"\n",
        )
        .unwrap();
    assert!(capabilities(&config).unwrap().has("payments"));
    // A name that leaves its folder is refused.
    let err = site
        .load("lane = \"foreign\"\n[stripe]\nsecret_key_file = \"../x.key\"\napi_version = \"v\"\n")
        .unwrap_err();
    assert!(
        format!("{err:#}").contains("[stripe] secret_key_file"),
        "{err:#}"
    );
}

#[test]
fn the_foreign_blocks_are_refused_on_a_site_of_the_other_lane() {
    let site = Site::new();
    let k = q(&site.key("k.key", "sk_test_x"));
    for (block, body) in [
        (
            "[stripe]",
            format!("[stripe]\nsecret_key_file = \"{k}\"\napi_version = \"v\"\n"),
        ),
        (
            "[ifthenpay]",
            format!("[ifthenpay]\nmbway_key_file = \"{k}\"\n"),
        ),
    ] {
        // No lane key means the default lane; the explicit one is the same.
        for lane in ["", "lane = \"iran\"\n"] {
            let err = site.load(&format!("{lane}{body}")).unwrap_err();
            let text = format!("{err:#}");
            assert!(
                text.contains(block) && text.contains("foreign-lane"),
                "{text}"
            );
            assert!(!text.contains("sk_test_x"), "{text}");
        }
        assert!(site.load(&format!("lane = \"foreign\"\n{body}")).is_ok());
    }
}

#[test]
fn a_block_with_a_wrong_key_or_a_wrong_shape_is_refused_without_quoting_a_value() {
    let site = Site::new();
    let k = q(&site.key("k.key", "sk_test_secretvalue"));
    let cases = [
        (
            format!(
                "[stripe]\nsecret_key_file = \"{k}\"\napi_version = \"v\"\nsecret = \"sk_test_oops\"\n"
            ),
            "unknown key `secret` in [stripe]",
        ),
        (
            "[stripe]\napi_version = \"v\"\n".to_owned(),
            "[stripe] secret_key_file is missing",
        ),
        (
            format!("[stripe]\nsecret_key_file = \"{k}\"\n"),
            "[stripe] api_version is missing",
        ),
        (
            format!(
                "[stripe]\nsecret_key_file = \"{k}\"\napi_version = \"v\"\nallow_live = \"yes\"\n"
            ),
            "[stripe] allow_live must be true or false",
        ),
        (
            format!(
                "[stripe]\nsecret_key_file = \"{k}\"\napi_version = \"v\"\napi_base = \"not a url\"\n"
            ),
            "[stripe] api_base is not a valid url",
        ),
        (
            format!("[ifthenpay]\nmbway_key_file = \"{k}\"\ncolour = \"x\"\n"),
            "unknown key `colour` in [ifthenpay]",
        ),
        (
            "[ifthenpay]\nbackoffice_key_file = \"b.key\"\n".to_owned(),
            "[ifthenpay] needs `mbway_key_file` or `multibanco_key_file`",
        ),
        (
            format!("[ifthenpay]\nmbway_key_file = \"{k}\"\ntimeout_secs = 0\n"),
            "[ifthenpay] timeout_secs must be a positive integer",
        ),
        ("stripe = 3\n".to_owned(), "[stripe] must be a table"),
    ];
    for (body, expect) in cases {
        let err = site
            .load(&format!("lane = \"foreign\"\n{body}"))
            .unwrap_err();
        let text = format!("{err:#}");
        assert!(text.contains(expect), "want `{expect}` in: {text}");
        assert!(
            !text.contains("sk_test_oops") && !text.contains("sk_test_secretvalue"),
            "{text}"
        );
    }
}

#[test]
fn a_missing_or_empty_key_file_stops_the_start_and_names_the_setting() {
    let site = Site::new();
    let gone = site.dir.path().join("gone.key");
    let config = site
        .load(&format!(
            "lane = \"foreign\"\n[stripe]\nsecret_key_file = \"{}\"\napi_version = \"v\"\n",
            q(&gone)
        ))
        .unwrap();
    let err = capabilities(&config).unwrap_err().to_string();
    assert!(err.contains("[stripe] secret_key_file"), "{err}");
    let empty = site.key("empty.key", " \n");
    let config = site
        .load(&format!(
            "lane = \"foreign\"\n[ifthenpay]\nmbway_key_file = \"{}\"\n",
            q(&empty)
        ))
        .unwrap();
    let err = capabilities(&config).unwrap_err().to_string();
    assert!(
        err.contains("[ifthenpay] mbway_key_file") && err.contains("is empty"),
        "{err}"
    );
}

#[test]
fn a_live_stripe_key_needs_the_switch() {
    let site = Site::new();
    let live = site.key("live.key", "sk_live_notreal");
    let body = |allow: &str| {
        format!(
            "lane = \"foreign\"\n[stripe]\nsecret_key_file = \"{}\"\napi_version = \"v\"\n{allow}",
            q(&live)
        )
    };
    let refused = capabilities(&site.load(&body("")).unwrap())
        .unwrap_err()
        .to_string();
    assert!(refused.contains("live"), "{refused}");
    assert!(!refused.contains("sk_live_notreal"), "{refused}");
    assert!(capabilities(&site.load(&body("allow_live = true\n")).unwrap()).is_ok());
}

#[test]
fn a_site_has_one_payment_provider() {
    let site = Site::new();
    let k = q(&site.key("k.key", "sk_test_x"));
    let stripe = format!("[stripe]\nsecret_key_file = \"{k}\"\napi_version = \"v\"\n");
    let ifthenpay = format!("[ifthenpay]\nmbway_key_file = \"{k}\"\n");
    let zibal = "[zibal]\nmerchant = \"zibal\"\n";
    let zarinpal = "[zarinpal]\nmerchant = \"00000000-0000-0000-0000-000000000000\"\n";
    for pair in [
        [stripe.as_str(), ifthenpay.as_str()],
        [stripe.as_str(), zibal],
        [ifthenpay.as_str(), zarinpal],
        [zibal, zarinpal],
    ] {
        let config = site
            .load(&format!("lane = \"foreign\"\n{}{}", pair[0], pair[1]))
            .unwrap();
        let err = capabilities(&config).unwrap_err().to_string();
        assert!(err.contains("a site has one payment provider"), "{err}");
    }
}

/// What starts today must start tomorrow: a site with only `[zibal]`, or only `[zarinpal]`, loads
/// on either lane, and on a foreign site it also gets its provider, unchanged. (An Iranian-lane
/// site is only loaded here: a site installs its brand for the whole process, so one of each lane
/// cannot start in this file; the unit tests in app.rs start the Iranian-lane ones.)
#[test]
fn a_config_with_only_zibal_or_only_zarinpal_still_starts() {
    let site = Site::new();
    for (block, id) in [
        ("[zibal]\nmerchant = \"zibal\"\n", "zibal"),
        (
            "[zarinpal]\nmerchant = \"00000000-0000-0000-0000-000000000000\"\n",
            "zarinpal",
        ),
    ] {
        let iran = site.load(block).unwrap();
        assert!(iran.zibal.is_some() || iran.zarinpal.is_some());
        let foreign = site.load(&format!("lane = \"foreign\"\n{block}")).unwrap();
        assert_eq!(capabilities(&foreign).unwrap().payments().unwrap().id(), id);
    }
}
