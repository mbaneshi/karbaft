//! The entitlement gate on the whole application: a site from the last
//! release, the paid unlock over HTTP with the fake gateway, and every path
//! that could reach the price list. Every amount here is made up.
#![cfg(feature = "shop")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{Capabilities, FakePayments},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
    wallet::{self, PriceList, UnitPrice, WalletCtx},
};
use karb_server::app::{AppState, build_app_with, build_state};
use serde_json::{Value, json};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::sync::Arc;
use tower::ServiceExt;

/// Made-up amounts, in rial.
const FAKE_PRICE: i64 = 700;
const FAKE_TOPUP: i64 = 500_000;

/// The newest migration of the last release, v0.18.23.
const LAST_RELEASE: i64 = 20261222180000;
/// `site_modules` as a server built from v0.18.23 wrote it on first start.
const LAST_RELEASE_MODULES: &[&str] = &[
    "site",
    "faq",
    "leads",
    "crm",
    "fleet",
    "knowledge",
    "appointments",
    "shop",
    "licenses",
    "journeys",
    "seo",
    "redirects",
    "aliases",
];

fn purchase_shop() -> Value {
    json!({"feature": "module:shop", "unit": "30d", "amount_rial": FAKE_PRICE})
}

fn modules() -> Vec<Box<dyn Module>> {
    let mut m: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    m.extend(karb_modules::all());
    m
}

fn sold(module: &str) -> UnitPrice {
    UnitPrice {
        capability: format!("feature:module:{module}"),
        unit: "30d".into(),
        rial_per_unit: FAKE_PRICE,
    }
}

/// Stores a price list the way the operator's command does.
async fn operator_sells(data_dir: &std::path::Path, units: Vec<UnitPrice>) {
    let pool = karb_core::db::open(data_dir).await.unwrap();
    let ctx = Ctx::system(Actor::system());
    let list = PriceList {
        units,
        ..PriceList::default()
    };
    wallet::set_prices(&WalletCtx::new(&pool, &ctx), &list)
        .await
        .unwrap();
    pool.close().await;
}

/// A database holding the last release's schema and module rows.
async fn last_release_site(data_dir: &std::path::Path) {
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join(karb_core::db::DB_FILE))
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePool::connect_with(options).await.unwrap();
    // Released migrations are frozen, so these are the release's own.
    let mut old = sqlx::migrate::Migrator::DEFAULT;
    old.migrations = karb_core::db::MIGRATOR
        .iter()
        .filter(|m| m.version <= LAST_RELEASE)
        .cloned()
        .collect::<Vec<_>>()
        .into();
    old.run(&pool).await.unwrap();
    for module in LAST_RELEASE_MODULES {
        sqlx::query(
            "INSERT INTO site_modules (module, enabled, reason, updated_at)
             VALUES (?, 1, NULL, '2026-12-22T00:00:00.000Z')",
        )
        .bind(module)
        .execute(&pool)
        .await
        .unwrap();
    }
    pool.close().await;
}

#[tokio::test]
async fn a_site_from_the_last_release_keeps_everything_that_was_on() {
    let dir = tempfile::tempdir().unwrap();
    last_release_site(dir.path()).await;
    let state = build_state(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    let on = |s: &AppState| -> Vec<bool> {
        LAST_RELEASE_MODULES
            .iter()
            .filter(|m| karb_modules_has(s, m))
            .map(|m| s.modules.is_enabled(m))
            .collect()
    };
    assert!(on(&state).iter().all(|on| *on), "{}", state.modules.list());
    state.pool.close().await;

    // Selling every one of them later still takes nothing from this site.
    // The kernel's own module is not one to sell.
    let sellable = LAST_RELEASE_MODULES.iter().filter(|m| **m != "site");
    let units = sellable.map(|m| sold(m)).collect();
    operator_sells(dir.path(), units).await;
    let state = build_state(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    assert!(on(&state).iter().all(|on| *on), "{}", state.modules.list());
    let listed = state.modules.list();
    assert!(
        listed
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m.get("locked").is_none())
    );
}

fn karb_modules_has(state: &AppState, id: &str) -> bool {
    let list = state.modules.list();
    list.as_array().unwrap().iter().any(|m| m["id"] == id)
}

struct T {
    app: Router,
    state: AppState,
    gateway: Arc<FakePayments>,
    cookie: String,
    _dir: tempfile::TempDir,
}

/// A new site where the operator sells the shop, with its owner signed in.
async fn shop_on_sale() -> T {
    let dir = tempfile::tempdir().unwrap();
    operator_sells(dir.path(), vec![sold("shop")]).await;
    let gateway = Arc::new(FakePayments::default());
    let caps = Capabilities::default().with_payments(gateway.clone());
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules(), caps)
        .await
        .unwrap();
    let password = format!("{:032x}", rand::random::<u128>());
    create_user(&state.pool, "admin", &password, "admin")
        .await
        .unwrap();
    let login = json!({"username": "admin", "password": password});
    let res = app
        .clone()
        .oneshot(req("POST", "/v1/auth/login", None, Some(login)))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    T {
        app,
        state,
        gateway,
        cookie,
        _dir: dir,
    }
}

fn req(method: &str, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

impl T {
    async fn call(&self, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let res = self
            .app
            .clone()
            .oneshot(req(method, uri, Some(&self.cookie), body))
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, body)
    }

    async fn shop(&self) -> Value {
        let (_, list) = self.call("GET", "/v1/modules", None).await;
        let mut items = list.as_array().unwrap().iter();
        items.find(|m| m["id"] == "shop").unwrap().clone()
    }

    async fn public_status(&self) -> StatusCode {
        self.call("GET", "/products", None).await.0
    }

    async fn buy(&self) -> (StatusCode, Value) {
        let input = purchase_shop();
        let uri = "/v1/commands/entitlement.purchase";
        self.call("POST", uri, Some(input)).await
    }

    async fn run_as_system(&self, perm: &str, name: &str) {
        let ctx = Ctx::system(Actor::job(&[perm]));
        self.state
            .commands
            .run(&ctx, name, json!({}))
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn the_owner_sees_the_lock_pays_with_a_test_payment_and_the_shop_answers() {
    let t = shop_on_sale().await;
    let shop = t.shop().await;
    assert_eq!(shop["enabled"], false);
    assert_eq!(shop["locked"]["unit"], "feature:module:shop");
    assert_eq!(t.public_status().await, StatusCode::NOT_FOUND);

    let topup = json!({"amount_rial": FAKE_TOPUP});
    let (status, start) = t.call("POST", "/v1/wallet/topup", Some(topup)).await;
    assert_eq!(status, StatusCode::OK);
    let track = start["track_id"].as_str().unwrap();
    t.gateway.pay(track);
    let back = format!("/pay/callback?trackId={track}");
    assert_eq!(t.call("GET", &back, None).await.0, StatusCode::SEE_OTHER);

    let (status, out) = t.buy().await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_eq!(t.shop().await["enabled"], true);
    assert_eq!(t.public_status().await, StatusCode::OK);
    let (_, wallet) = t.call("GET", "/v1/wallet", None).await;
    assert_eq!(wallet["balance_rial"], FAKE_TOPUP - FAKE_PRICE);

    // The end has passed.
    sqlx::query(
        "UPDATE site_entitlement SET starts_at = '2020-01-01T00:00:00.000Z',
         expires_at = '2020-02-01T00:00:00.000Z'",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    t.run_as_system("entitlement:system", "entitlement.expire")
        .await;
    assert_eq!(t.shop().await["reason"], "entitlement.expired:module:shop");
    assert_eq!(t.public_status().await, StatusCode::NOT_FOUND);
    assert_eq!(t.buy().await.0, StatusCode::OK);
    assert_eq!(t.public_status().await, StatusCode::OK);
}

/// The price list decides what is sold and the rows what is held: only the
/// operator writes either without paying.
/// The owner holds every permission of the site and tries each way in.
#[tokio::test]
async fn the_site_owner_has_no_way_to_raise_their_own_access() {
    let t = shop_on_sale().await;
    let stored = || async {
        sqlx::query_scalar::<_, String>("SELECT value FROM wallet_price_list WHERE id = 1")
            .fetch_one(&t.state.pool)
            .await
            .unwrap()
    };
    let before = stored().await;

    // No command over HTTP writes it.
    let (_, commands) = t.call("GET", "/v1/commands", None).await;
    for c in commands.as_array().unwrap() {
        let name = c["name"].as_str().unwrap();
        assert!(!name.contains("price"), "{name}");
        // The rest of the wallet's commands move holds, never prices.
        assert!(
            !name.starts_with("wallet.")
                || name == "wallet.topup_request"
                || name.starts_with("wallet.hold."),
            "{name}"
        );
    }
    let empty = json!({"units": []});
    let row = json!({"data": {"value": "{}"}});
    let tries: Vec<(&str, &str, Value)> = vec![
        ("POST", "/v1/commands/wallet.prices.set", empty.clone()),
        ("POST", "/v1/commands/wallet_price_list.create", row.clone()),
        ("POST", "/v1/commands/wallet_price_list.update", row.clone()),
        ("POST", "/v1/entities/wallet_price_list", row),
        ("PUT", "/v1/wallet", empty.clone()),
        ("POST", "/v1/wallet/prices", empty.clone()),
        (
            "PUT",
            "/v1/settings/wallet",
            json!({"version": 0, "value": empty}),
        ),
        (
            "POST",
            "/v1/daftar/query",
            json!({"sql": "DELETE FROM wallet_price_list"}),
        ),
    ];
    for (method, uri, body) in tries {
        let (status, _) = t.call(method, uri, Some(body)).await;
        assert!(status.is_client_error(), "{method} {uri}: {status}");
    }

    // A pack carries no price list.
    let pack =
        serde_json::to_value(karb_server::pack::by_name(karb_server::pack::names()[0]).unwrap())
            .unwrap();
    for key in ["wallet", "prices", "units"] {
        let mut with = pack.clone();
        with[key] = json!({"units": []});
        assert!(serde_json::from_value::<karb_server::pack::Pack>(with).is_err());
    }
    let mut seeded = karb_server::pack::by_name(karb_server::pack::names()[0]).unwrap();
    seeded.seed = vec![
        serde_json::from_value(
            json!({"type": "wallet_price_list", "key": "value", "data": {"value": "{}"}}),
        )
        .unwrap(),
    ];
    let vars = karb_server::pack::PackVars::default();
    let applied = karb_server::pack::apply(&t.state, &seeded, &vars, true).await;
    let error = applied.expect_err("the seed row is refused").to_string();
    assert!(error.contains("wallet_price_list"), "{error}");

    // Nor can the owner give the site the feature itself.
    let grant = json!({"feature": "module:shop"});
    let on = json!({"module": "shop", "enabled": true});
    let data = json!({"data": {"feature": "module:shop", "source": "grant"}});
    let insert = "INSERT INTO site_entitlement (feature, source, ref, starts_at) \
                  VALUES ('module:shop', 'grant', 'x', '2020-01-01T00:00:00.000Z')";
    let tries: Vec<(&str, &str, Value)> = vec![
        ("POST", "/v1/commands/entitlement.grant", grant.clone()),
        ("POST", "/v1/commands/entitlement.purchase", purchase_shop()),
        ("POST", "/v1/commands/modules.set_enabled", on),
        ("POST", "/v1/commands/site_entitlement.create", data.clone()),
        ("POST", "/v1/entities/site_entitlement", data),
        ("POST", "/v1/daftar/query", json!({"sql": insert})),
    ];
    for (method, uri, body) in tries {
        let (status, _) = t.call(method, uri, Some(body)).await;
        assert!(status.is_client_error(), "{method} {uri}: {status}");
    }
    let mut seeded = karb_server::pack::by_name(karb_server::pack::names()[0]).unwrap();
    seeded.seed = vec![serde_json::from_value(
        json!({"type": "site_entitlement", "key": "feature", "data": {"feature": "module:shop"}}),
    )
    .unwrap()];
    let vars = karb_server::pack::PackVars::default();
    assert!(
        karb_server::pack::apply(&t.state, &seeded, &vars, true)
            .await
            .is_err()
    );

    assert_eq!(stored().await, before);
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_entitlement")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    assert_eq!(t.shop().await["enabled"], false);
}

/// Signs in a new user holding exactly `perms`.
async fn member(t: &T, name: &str, perms: &str) -> String {
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?1, ?1, ?2)")
        .bind(name)
        .bind(perms)
        .execute(&t.state.pool)
        .await
        .unwrap();
    let password = format!("{:032x}", rand::random::<u128>());
    create_user(&t.state.pool, name, &password, name)
        .await
        .unwrap();
    let login = json!({"username": name, "password": password});
    let res = t
        .app
        .clone()
        .oneshot(req("POST", "/v1/auth/login", None, Some(login)))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    cookie.split(';').next().unwrap().to_owned()
}

async fn text(t: &T, uri: &str, cookie: Option<&str>) -> (StatusCode, String) {
    let res = t
        .app
        .clone()
        .oneshot(req("GET", uri, cookie, None))
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// A made-up amount that cannot turn up by chance in an id or a time.
const MARKED_PRICE: i64 = 918_273_645;

/// The reads that could carry a price.
const PRICE_READS: &[&str] = &[
    "/",
    "/products",
    "/sitemap.xml",
    "/v1/site/info",
    "/v1/modules",
    "/v1/commands",
    "/v1/schema",
    "/v1/overview",
    "/v1/wallet",
    "/v1/wallet/ledger",
    "/v1/ai/usage",
    "/v1/daftar/tables",
    "/v1/daftar/tables/wallet_price_list/rows",
    "/v1/daftar/tables/wallet_price_list/rows/1",
    "/v1/daftar/tables/wallet_price_list/rows/1/history",
    "/v1/daftar/tables/ledger_entry/rows",
    "/v1/daftar/tables/event_log/rows",
    "/v1/daftar/tables/wallet/rows",
    "/v1/daftar/tables/wallet_hold/rows",
];

async fn carriers(t: &T, cookie: Option<&str>) -> Vec<&'static str> {
    let mut found = Vec::new();
    for uri in PRICE_READS {
        if text(t, uri, cookie)
            .await
            .1
            .contains(&MARKED_PRICE.to_string())
        {
            found.push(*uri);
        }
    }
    found
}

/// A feature's price is read only by someone who may pay it from the wallet.
#[tokio::test]
async fn a_feature_price_reaches_only_someone_who_may_spend() {
    let t = shop_on_sale().await;
    let ctx = Ctx::system(Actor::system());
    let mut unit = sold("shop");
    unit.rial_per_unit = MARKED_PRICE;
    let list = PriceList {
        units: vec![unit],
        ..PriceList::default()
    };
    wallet::set_prices(&WalletCtx::new(&t.state.pool, &ctx), &list)
        .await
        .unwrap();
    let clerk = member(&t, "clerk", r#"["page:read"]"#).await;
    let books = member(&t, "books", r#"["wallet:read","modules:read"]"#).await;

    let check = || async {
        assert_eq!(carriers(&t, None).await, Vec::<&str>::new(), "anonymous");
        assert_eq!(
            carriers(&t, Some(&clerk)).await,
            Vec::<&str>::new(),
            "clerk"
        );
    };
    check().await;
    // Reading the wallet is not spending from it: no price on sale.
    assert_eq!(
        carriers(&t, Some(&books)).await,
        Vec::<&str>::new(),
        "books"
    );
    let owner = carriers(&t, Some(&t.cookie)).await;
    assert!(owner.contains(&"/v1/wallet"), "{owner:?}");

    // Once paid, the amount is in the ledger, which only a wallet reader sees.
    let paid = MARKED_PRICE + FAKE_TOPUP;
    wallet::topup(&WalletCtx::new(&t.state.pool, &ctx), paid, "test")
        .await
        .unwrap();
    let shown = json!({"feature": "module:shop", "unit": "30d", "amount_rial": MARKED_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    assert_eq!(t.call("POST", uri, Some(shown)).await.0, StatusCode::OK);
    check().await;
    let books = carriers(&t, Some(&books)).await;
    assert!(books.contains(&"/v1/wallet/ledger"), "{books:?}");
}

#[tokio::test]
async fn a_price_list_with_another_period_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let mut unit = sold("shop");
    unit.unit = "7d".into();
    let list = PriceList {
        units: vec![unit],
        ..PriceList::default()
    };
    sqlx::query(
        "INSERT INTO wallet_price_list (id, value, version, updated_by, updated_at)
         VALUES (1, ?, 1, 'x', 'x')",
    )
    .bind(serde_json::to_string(&list).unwrap())
    .execute(&pool)
    .await
    .unwrap();
    pool.close().await;
    let r = build_state(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await;
    let error = r.err().expect("the start is refused").to_string();
    assert!(error.contains("30d or 365d"), "{error}");
}

/// What the demo builder runs on a new site: a pack whose modules are sold.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_pack_applies_on_a_new_site_with_priced_modules() {
    use karb_server::pack::{self, PackVars};
    let dir = tempfile::tempdir().unwrap();
    operator_sells(dir.path(), vec![sold("appointments"), sold("leads")]).await;
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    let dental = pack::from_path(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/dental"
    )))
    .unwrap();
    for dry_run in [true, false] {
        let lines: Vec<String> = pack::apply(&state, &dental, &PackVars::default(), dry_run)
            .await
            .unwrap_or_else(|e| panic!("{e:#}"))
            .iter()
            .map(ToString::to_string)
            .collect();
        for module in ["appointments", "leads"] {
            let said = format!("= module {module} off (not unlocked");
            assert!(lines.iter().any(|l| l.starts_with(&said)), "{lines:?}");
            assert!(!state.modules.is_enabled(module));
        }
        let skipped = "(not added: appointments is not unlocked)";
        assert!(lines.iter().any(|l| l.ends_with(skipped)), "{lines:?}");
    }
    // The pages are there and answer; nothing was given away.
    for page in dental.pages.iter().filter(|p| p.published) {
        let slug = page.slug.as_str();
        let uri = if slug == "home" {
            "/".to_owned()
        } else {
            format!("/{slug}")
        };
        let res = app
            .clone()
            .oneshot(req("GET", &uri, None, None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
    }
    let held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_entitlement")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(held, 0);

    // Once unlocked, the same pack adds the rows it left out.
    let operator = Ctx::system(Actor::job(&["entitlement:grant"]));
    let input = json!({"feature": "module:appointments"});
    state
        .commands
        .run(&operator, "entitlement.grant", input)
        .await
        .unwrap();
    let lines = pack::apply(&state, &dental, &PackVars::default(), false)
        .await
        .unwrap();
    assert!(
        lines
            .iter()
            .any(|c| c.to_string() == "+ seed location main"),
    );
}

#[tokio::test]
async fn a_price_for_a_name_nothing_asks_stops_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let mut unit = sold("shop");
    unit.capability = "feature:shop.checkout".into();
    let list = PriceList {
        units: vec![unit],
        ..PriceList::default()
    };
    sqlx::query(
        "INSERT INTO wallet_price_list (id, value, version, updated_by, updated_at)
         VALUES (1, ?, 1, 'x', 'x')",
    )
    .bind(serde_json::to_string(&list).unwrap())
    .execute(&pool)
    .await
    .unwrap();
    pool.close().await;
    let r = build_state(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await;
    let error = r.err().expect("the start is refused").to_string();
    assert!(error.contains("shop.checkout"), "{error}");
}
