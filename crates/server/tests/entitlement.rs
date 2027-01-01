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
    auth::{Actor, ActorKind, create_user},
    capability::{Capabilities, FakePayments},
    config::Config,
    ctx::Ctx,
    module::Module,
    wallet::{self, PriceList, UnitPrice, WalletCtx},
};
use karb_server::app::{AppState, build_app_with, build_state};
use karb_site::SiteModule;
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
    on_sale(&["shop"]).await
}

/// A new site selling `modules`.
async fn on_sale(sells: &[&str]) -> T {
    let dir = tempfile::tempdir().unwrap();
    operator_sells(dir.path(), sells.iter().map(|m| sold(m)).collect()).await;
    let config = Config::minimal(dir.path());
    start(dir, config).await
}

/// The site in `dir`, started, with its owner signed in.
async fn start(dir: tempfile::TempDir, config: Config) -> T {
    start_with(dir, config, modules()).await
}

/// [`start`] with these modules.
async fn start_with(dir: tempfile::TempDir, config: Config, modules: Vec<Box<dyn Module>>) -> T {
    let gateway = Arc::new(FakePayments::default());
    let caps = Capabilities::default().with_payments(gateway.clone());
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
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
    assert!(t.shop().await["paid_until"].is_string());
    assert_eq!(t.public_status().await, StatusCode::OK);
    let (_, wallet) = t.call("GET", "/v1/reads/kernel.wallet", None).await;
    assert_eq!(wallet["wallet"]["balance_rial"], FAKE_TOPUP - FAKE_PRICE);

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
    assert!(t.shop().await.get("paid_until").is_none());
    assert_eq!(t.public_status().await, StatusCode::NOT_FOUND);
    assert_eq!(t.buy().await.0, StatusCode::OK);
    assert_eq!(t.public_status().await, StatusCode::OK);
}

/// The daily pass may wait for the database behind a payment. It judges by
/// the time it got its turn: what was given while it waited has begun.
#[tokio::test]
async fn the_daily_pass_keeps_on_what_was_given_while_it_waited() {
    let t = shop_on_sale().await;
    assert_eq!(t.shop().await["enabled"], json!(false));
    let mut giving = t.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let state = t.state.clone();
    let pass = tokio::spawn(async move {
        let ctx = Ctx::system(Actor::job(&["entitlement:system"]));
        let commands = &state.commands;
        commands.run(&ctx, "entitlement.expire", json!({})).await
    });
    // Long enough for the pass to stand in the queue.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    sqlx::query(
        "INSERT INTO site_entitlement (feature, source, ref, starts_at)
         VALUES ('module:shop', 'grant', 'test', ?)",
    )
    .bind(karb_core::clock::to_db(chrono::Utc::now()))
    .execute(&mut *giving)
    .await
    .unwrap();
    giving.commit().await.unwrap();
    pass.await.unwrap().unwrap();
    assert_eq!(t.shop().await["enabled"], json!(true));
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
    let pack = serde_json::to_value(
        karb_server::pack::by_name(karb_server::pack::names()[0])
            .unwrap()
            .unwrap(),
    )
    .unwrap();
    for key in ["wallet", "prices", "units"] {
        let mut with = pack.clone();
        with[key] = json!({"units": []});
        assert!(serde_json::from_value::<karb_server::pack::Pack>(with).is_err());
    }
    let mut seeded = karb_server::pack::by_name(karb_server::pack::names()[0])
        .unwrap()
        .unwrap();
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
    let mut seeded = karb_server::pack::by_name(karb_server::pack::names()[0])
        .unwrap()
        .unwrap();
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
    "/v1/reads/kernel.wallet",
    "/v1/reads/kernel.wallet_features",
    "/v1/reads/kernel.wallet_ledger",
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
    assert!(
        owner.contains(&"/v1/reads/kernel.wallet_features"),
        "{owner:?}"
    );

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
    assert!(
        books.contains(&"/v1/reads/kernel.wallet_ledger"),
        "{books:?}"
    );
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
    // The last round is a second apply, on a site that now has a theme.
    for dry_run in [true, false, false] {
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
    // Bought, with nothing filled in yet: the page says it is not open, no
    // menu leads there, and the panel knows where the owner starts.
    let read = async |uri: &str| {
        let res = app
            .clone()
            .oneshot(req("GET", uri, None, None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        let body = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(body.to_vec()).unwrap()
    };
    let setup = async || {
        let mut list = state.modules.list();
        karb_server::readiness::describe(&state, &mut list).await;
        let list = list.as_array().unwrap().clone();
        let found = list.into_iter().find(|m| m["id"] == "appointments");
        found.unwrap()["setup"].clone()
    };
    const NOT_OPEN: &str = "این بخش هنوز باز نشده است.";
    let link = "href=\"/nobat\"";
    assert!(read("/nobat").await.contains(NOT_OPEN));
    let home = read("/about").await;
    let header = &home[..home.find("</nav>").unwrap()];
    assert!(!header.contains(link), "{header}");
    assert_eq!(setup().await, json!({"path": "/e/location"}));

    let lines = pack::apply(&state, &dental, &PackVars::default(), false)
        .await
        .unwrap();
    assert!(
        lines
            .iter()
            .any(|c| c.to_string() == "+ seed location main"),
    );
    assert_eq!(setup().await, Value::Null);
    assert!(!read("/nobat").await.contains(NOT_OPEN));
    let home = read("/about").await;
    assert!(home[..home.find("</nav>").unwrap()].contains(link));
}

/// Booking only sends its confirmation through the CRM and shows none of its
/// rows: a CRM that is sold and not paid for closes no booking page.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_locked_crm_leaves_the_booking_page_open() {
    use karb_server::pack::{self, PackVars};
    let t = on_sale(&["crm"]).await;
    let dental = pack::from_path(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/dental"
    )))
    .unwrap();
    pack::apply(&t.state, &dental, &PackVars::default(), false)
        .await
        .unwrap();
    assert!(t.state.modules.withheld("crm"));
    assert!(t.state.modules.shows("appointments"));
    let (status, page) = text(&t, "/nobat", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!page.contains("این بخش هنوز باز نشده است."), "{page}");
    let (_, about) = text(&t, "/about", None).await;
    assert!(about[..about.find("</nav>").unwrap()].contains("href=\"/nobat\""));
}

/// The shop and the licence pages: the same rule for a module with pages of
/// its own.
#[cfg(feature = "licenses")]
#[tokio::test]
async fn a_bought_module_with_nothing_in_it_is_not_open_yet() {
    // Licences that are not sold here are as they were.
    let free = shop_on_sale().await;
    let (status, _) = text(&free, "/licenses", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let t = on_sale(&["shop", "licenses", "journeys"]).await;
    let operator = Ctx::system(Actor::job(&["entitlement:grant"]));
    for module in ["shop", "licenses", "journeys"] {
        let input = json!({"feature": format!("module:{module}")});
        t.state
            .commands
            .run(&operator, "entitlement.grant", input)
            .await
            .unwrap();
        let input = json!({"module": module, "enabled": true});
        let uri = "/v1/commands/modules.set_enabled";
        assert_eq!(t.call("POST", uri, Some(input)).await.0, StatusCode::OK);
    }
    for uri in ["/products", "/licenses", "/assessment?l=x"] {
        let (status, page) = text(&t, uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(page.contains("این بخش هنوز باز نشده است."), "{uri}");
    }
    let (_, list) = t.call("GET", "/v1/modules", None).await;
    let setup = |id: &str| {
        let list = list.as_array().unwrap();
        list.iter().find(|m| m["id"] == id).unwrap()["setup"].clone()
    };
    assert_eq!(setup("shop"), json!({"path": "/e/shop_category"}));
    // No panel screen: the operator loads the licences.
    assert_eq!(setup("licenses"), json!({"path": null}));
    assert_eq!(setup("journeys"), json!({"path": null}));
    assert_eq!(setup("leads"), Value::Null);
}

/// The server says no as well as the sheet: nothing is charged for a module
/// whose rows the panel cannot enter.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn a_module_that_could_not_be_filled_is_not_sold() {
    let t = on_sale(&["licenses", "journeys"]).await;
    let system = Ctx::system(Actor::system());
    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let before = wallet::status(&t.state.pool).await.unwrap().balance_rial;
    let uri = "/v1/commands/entitlement.purchase";
    let buy = |module: &str| json!({"feature": format!("module:{module}"), "unit": "30d", "amount_rial": FAKE_PRICE});
    for module in ["licenses", "journeys"] {
        let (status, body) = t.call("POST", uri, Some(buy(module))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert!(body.to_string().contains("nothing_to_sell"), "{body}");
        // In the module's own words.
        assert!(body.to_string().contains("فهرست مجوزها"), "{body}");
    }
    assert_eq!(
        wallet::status(&t.state.pool).await.unwrap().balance_rial,
        before
    );
    let held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_entitlement")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(held, 0);

    let batch = json!({"licenses": [{
        "id": "1", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    // Locked: not from a signed-in person or an assistant, whatever they hold.
    for kind in [ActorKind::Human, ActorKind::Agent] {
        let ctx = Ctx::system(Actor {
            kind,
            ..Actor::job(&["licenses:manage"])
        });
        let run = t.state.commands.run(&ctx, "licenses.import", batch.clone());
        let got = run.await.expect_err("refused while locked").code();
        // An assistant is stopped earlier, since it may never import.
        let want = if kind == ActorKind::Human {
            "module.disabled"
        } else {
            "auth.forbidden"
        };
        assert_eq!(got, want, "{kind:?}");
    }
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    t.state
        .commands
        .run(&operator, "licenses.import", batch)
        .await
        .unwrap();
    assert!(!t.state.modules.is_enabled("licenses"));
    assert_eq!(text(&t, "/licenses", None).await.0, StatusCode::NOT_FOUND);
    let (status, body) = t.call("POST", uri, Some(buy("licenses"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, page) = text(&t, "/licenses", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("پروانه نمونه"), "{page}");
}

/// What a module's page reads from another module is that module's content:
/// while the other one is locked, the page is not served, no menu leads to it
/// and it is not sold.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn a_page_that_reads_a_locked_module_shows_none_of_it() {
    let t = on_sale(&["licenses", "journeys"]).await;
    let batch = json!({"licenses": [{
        "id": "1", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let run = t.state.commands.run(&operator, "licenses.import", batch);
    run.await.unwrap();
    // Journeys is the owner's; the licences are not.
    let system = Ctx::system(Actor::system());
    let grant = json!({"feature": "module:journeys"});
    let granter = Ctx::system(Actor::job(&["entitlement:grant"]));
    let run = t.state.commands.run(&granter, "entitlement.grant", grant);
    run.await.unwrap();
    assert!(t.state.modules.is_enabled("journeys"));

    let (_, got) = t.call("GET", "/v1/settings/chrome", None).await;
    let mut value = got["value"].clone();
    let paths = ["/assessment", "/roadmap", "/licenses"];
    value["menu"] = paths
        .iter()
        .map(|p| json!({"label": format!("پیوند{p}"), "href": p}))
        .collect();
    let put = json!({"value": value, "version": got["version"]});
    let (status, body) = t.call("PUT", "/v1/settings/chrome", Some(put)).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let uris = [
        "/assessment",
        "/assessment?l=1",
        "/roadmap?l=1&who=person",
        "/licenses",
        "/licenses/1",
    ];
    for uri in uris {
        let (status, page) = text(&t, uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert!(!page.contains("پروانه نمونه"), "{uri}");
    }
    let (_, home) = text(&t, "/", None).await;
    for path in paths {
        assert!(!home.contains(&format!("href=\"{path}\"")), "{path}");
    }
    let (_, map) = text(&t, "/sitemap.xml", None).await;
    for path in paths {
        assert!(!map.contains(path), "{path}");
    }

    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let buy = json!({"feature": "module:licenses", "unit": "30d", "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (status, body) = t.call("POST", uri, Some(buy)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for uri in uris {
        assert_eq!(text(&t, uri, None).await.0, StatusCode::OK, "{uri}");
    }
    let (_, home) = text(&t, "/", None).await;
    for path in paths {
        assert!(home.contains(&format!("href=\"{path}\"")), "{path}");
    }
}

/// When the paid period of the licences ends, the journeys made of them close
/// with them, and open again with the next one. The named read adds nothing.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn journeys_close_and_open_with_the_licences_paid_period() {
    let t = on_sale(&["licenses", "journeys"]).await;
    let batch = json!({"licenses": [{
        "id": "1", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let run = t.state.commands.run(&operator, "licenses.import", batch);
    run.await.unwrap();
    grant(&t, "licenses").await;
    grant(&t, "journeys").await;
    let uris = [
        "/assessment",
        "/assessment?q=پروانه",
        "/assessment?l=1",
        "/roadmap?l=1",
    ];
    let answers = async |want: StatusCode, when: &str| {
        for uri in uris {
            assert_eq!(text(&t, uri, None).await.0, want, "{uri} {when}");
        }
    };
    answers(StatusCode::OK, "while it is paid").await;
    sqlx::query(
        "UPDATE site_entitlement SET expires_at = '2000-01-01T00:00:00.000Z'
         WHERE feature = 'module:licenses'",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    t.run_as_system("entitlement:system", "entitlement.expire")
        .await;
    assert!(!t.state.modules.is_enabled("licenses"), "it has ended");
    assert!(t.state.modules.is_enabled("journeys"));
    answers(StatusCode::NOT_FOUND, "after it ended").await;
    grant(&t, "licenses").await;
    answers(StatusCode::OK, "when it is paid again").await;
}

/// A module whose pages show a locked module's rows is not sold: what was
/// paid for would show nothing.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn what_reads_a_locked_module_is_not_sold_before_it() {
    let t = on_sale(&["licenses", "journeys"]).await;
    let batch = json!({"licenses": [{
        "id": "1", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let run = t.state.commands.run(&operator, "licenses.import", batch);
    run.await.unwrap();
    let system = Ctx::system(Actor::system());
    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let buy = |module: &str| json!({"feature": format!("module:{module}"), "unit": "30d", "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (status, body) = t.call("POST", uri, Some(buy("journeys"))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("nothing_to_sell"), "{body}");
    for module in ["licenses", "journeys"] {
        let (status, body) = t.call("POST", uri, Some(buy(module))).await;
        assert_eq!(status, StatusCode::OK, "{module}: {body}");
    }
}

/// The made-up licences a pack's demo loads are not a catalogue: a site that
/// holds nothing else has nothing to sell.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn sample_licences_do_not_count_as_loaded() {
    let t = on_sale(&["licenses", "journeys"]).await;
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let load = |id: &str| {
        json!({"licenses": [{
            "id": id, "title": "پروانه نمونه", "sector": "صنفی",
            "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
            "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
        }]})
    };
    let run = t
        .state
        .commands
        .run(&operator, "licenses.import", load("nemooneh-01"));
    run.await.unwrap();
    let system = Ctx::system(Actor::system());
    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let buy = json!({"feature": "module:licenses", "unit": "30d", "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (status, body) = t.call("POST", uri, Some(buy.clone())).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("nothing_to_sell"), "{body}");
    let run = t
        .state
        .commands
        .run(&operator, "licenses.import", load("1"));
    run.await.unwrap();
    let (status, body) = t.call("POST", uri, Some(buy)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// Two purchases of one feature at the same moment pay once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_purchases_at_once_pay_once() {
    let t = shop_on_sale().await;
    let system = Ctx::system(Actor::system());
    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let before = wallet::status(&t.state.pool).await.unwrap().balance_rial;
    let buy = json!({"feature": "module:shop", "unit": "30d", "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (a, b) = tokio::join!(
        t.call("POST", uri, Some(buy.clone())),
        t.call("POST", uri, Some(buy.clone()))
    );
    let mut got = [a.0, b.0];
    got.sort();
    assert_eq!(
        got,
        [StatusCode::OK, StatusCode::UNPROCESSABLE_ENTITY],
        "{} {}",
        a.1,
        b.1
    );
    let lost = if a.0 == StatusCode::OK { b.1 } else { a.1 };
    assert!(lost.to_string().contains("already_held"), "{lost}");
    let after = wallet::status(&t.state.pool).await.unwrap().balance_rial;
    assert_eq!(before - after, FAKE_PRICE);
    let held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM site_entitlement")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(held, 1);
}

/// With no price, nothing changes for any site: no module is locked or asked
/// to be filled, and an owner's own switch hides no more than it did.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn with_no_price_nothing_changes_for_any_site() {
    let t = on_sale(&[]).await;
    let (_, list) = t.call("GET", "/v1/modules", None).await;
    for m in list.as_array().unwrap() {
        assert!(m.get("locked").is_none() && m.get("setup").is_none(), "{m}");
    }
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let batch = json!({"licenses": [{
        "id": "nemooneh-01", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let run = t.state.commands.run(&operator, "licenses.import", batch);
    run.await.unwrap();
    let off = json!({"module": "licenses", "enabled": false});
    let (status, body) = t
        .call("POST", "/v1/commands/modules.set_enabled", Some(off))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(text(&t, "/licenses", None).await.0, StatusCode::NOT_FOUND);
    for uri in [
        "/assessment?l=nemooneh-01",
        "/roadmap?l=nemooneh-01&who=person",
    ] {
        assert_eq!(text(&t, uri, None).await.0, StatusCode::OK, "{uri}");
    }
}

/// A line can outlive what it names: a rename, a module dropped, a build
/// without its cargo feature.
#[tokio::test]
async fn a_price_for_a_name_this_build_lacks_is_ignored_and_shown() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let mut gone = sold("shop");
    gone.capability = "feature:shop.checkout".into();
    let list = PriceList {
        units: vec![gone, sold("shop")],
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

    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .expect("the site starts");
    assert!(
        !state.modules.is_enabled("shop"),
        "the good line still sells"
    );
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
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    let res = app
        .oneshot(req(
            "GET",
            "/v1/reads/kernel.wallet_features",
            Some(&cookie),
            None,
        ))
        .await
        .unwrap();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let wallet: Value = serde_json::from_slice(&body).unwrap();
    let names: Vec<&str> = wallet["features"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|u| u["capability"].as_str())
        .collect();
    assert_eq!(names, ["feature:module:shop"]);
    state.pool.close().await;

    // The operator's commands: shown when read, refused when set.
    let config = dir.path().join("karb.toml");
    std::fs::write(
        &config,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.path().display().to_string()
        ),
    )
    .unwrap();
    let karb = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_karb"))
            .args(args)
            .arg("--config")
            .arg(&config)
            .output()
            .unwrap()
    };
    let shown = karb(&["wallet", "prices", "show"]);
    let text = String::from_utf8_lossy(&shown.stdout);
    let err = String::from_utf8_lossy(&shown.stderr);
    assert!(shown.status.success(), "{err}");
    let said = "# ignored, this build has no such feature: \"feature:shop.checkout\"";
    assert!(text.contains(said), "{text}");
    let file = dir.path().join("prices.toml");
    std::fs::write(&file, toml::to_string(&list).unwrap()).unwrap();
    let set = karb(&["wallet", "prices", "set", "--file", file.to_str().unwrap()]);
    assert!(!set.status.success());
    assert!(String::from_utf8_lossy(&set.stderr).contains("shop.checkout"));
}

async fn grant(t: &T, module: &str) {
    let operator = Ctx::system(Actor::job(&["entitlement:grant"]));
    let input = json!({"feature": format!("module:{module}")});
    t.state
        .commands
        .run(&operator, "entitlement.grant", input)
        .await
        .unwrap();
    let input = json!({"module": module, "enabled": true});
    let uri = "/v1/commands/modules.set_enabled";
    assert_eq!(t.call("POST", uri, Some(input)).await.0, StatusCode::OK);
}

/// A module that is on while what it reads is locked says what it waits for.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn a_module_reading_a_locked_one_says_what_it_waits_for() {
    let t = on_sale(&["licenses", "journeys"]).await;
    grant(&t, "journeys").await;
    let waits = async || {
        let (_, list) = t.call("GET", "/v1/modules", None).await;
        let list = list.as_array().unwrap().clone();
        let of = |id: &str| list.iter().find(|m| m["id"] == id).unwrap().clone();
        (of("licenses"), of("journeys"))
    };
    let (licences, journeys) = waits().await;
    assert_eq!(journeys["waits_for"], licences["label"], "{journeys}");
    assert_eq!(licences.get("waits_for"), None);
    grant(&t, "licenses").await;
    assert_eq!(waits().await.1.get("waits_for"), None);
}

/// A site whose licences are all samples says so where the pages would be.
#[cfg(feature = "licenses")]
#[tokio::test]
async fn pages_holding_only_samples_say_so() {
    let t = on_sale(&["licenses"]).await;
    grant(&t, "licenses").await;
    let sample = json!({"licenses": [{
        "id": "nemooneh-01", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let run = t.state.commands.run(&operator, "licenses.import", sample);
    run.await.unwrap();
    let (status, page) = text(&t, "/licenses", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("فعلاً فقط نمونه‌ها"), "{page}");
}

/// Journeys show the licences' rows, so they say of them what the licences do.
/// One real licence, and they are not only samples.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn journeys_holding_only_samples_say_so_until_one_is_real() {
    let t = on_sale(&["licenses", "journeys"]).await;
    let operator = Ctx::system(Actor::job(&["entitlement:grant", "licenses:manage"]));
    for module in ["licenses", "journeys"] {
        grant(&t, module).await;
    }
    let licence = |id: &str| {
        json!({"licenses": [{
            "id": id, "title": "پروانه نمونه", "sector": "صنفی",
            "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
            "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
        }]})
    };
    let says = async |module: &str| {
        let work = t.state.modules.readiness();
        let (_, work) = work.into_iter().find(|(id, _)| id == module).unwrap();
        work.only_samples().await.unwrap()
    };
    // Nothing at all is not "only samples".
    assert!(!says("journeys").await);
    let sample = licence("nemooneh-01");
    let run = t.state.commands.run(&operator, "licenses.import", sample);
    run.await.unwrap();
    let (status, page) = text(&t, "/assessment?l=nemooneh-01", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains("فعلاً فقط نمونه‌ها"), "{page}");

    let real = licence("real-01");
    let run = t.state.commands.run(&operator, "licenses.import", real);
    run.await.unwrap();
    assert!(!says("licenses").await);
    assert!(!says("journeys").await);
}

/// A demo writes nothing into a locked module, and says which rows it left
/// out, so removing the demo leaves nothing behind after a purchase.
#[cfg(all(
    feature = "licenses",
    feature = "journeys",
    feature = "redirects",
    feature = "seo",
    feature = "aliases"
))]
#[tokio::test]
async fn a_demo_loads_nothing_into_a_locked_module() {
    use karb_server::pack::{self, PackVars};
    use karb_server::pack_demo::{self, Demo};
    let t = on_sale(&["shop", "licenses", "journeys"]).await;
    let showcase = pack::from_path(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/showcase"
    )))
    .unwrap();
    let demo = Demo::of(&showcase).unwrap().unwrap();
    let apply = async |dry_run| {
        let changes = pack_demo::apply(
            &t.state,
            &showcase,
            &PackVars::default(),
            Some(&demo),
            dry_run,
        )
        .await;
        let lines: Vec<String> = changes.unwrap().iter().map(|c| c.to_string()).collect();
        lines
    };
    let preview = apply(true).await;
    let lines = apply(false).await;
    assert_eq!(preview, lines, "the dry run says what the apply does");
    for want in [
        "= import licence-catalogue (not added: licenses is not unlocked)",
        "= demo shop_request demo-request-1 (not added: shop is not unlocked)",
    ] {
        assert!(lines.iter().any(|l| l.contains(want)), "{want}: {lines:?}");
    }
    for table in ["licenses_license", "shop_shop_product", "shop_shop_request"] {
        let count: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
                .fetch_one(&t.state.pool)
                .await
                .unwrap();
        assert_eq!(count, 0, "{table}");
    }
}

/// The rows of a module the site was never given are not the owner's to read:
/// the data browser keeps their count and nothing else. Once given, also after
/// it has ended, the owner reads and exports them.
#[cfg(feature = "licenses")]
#[tokio::test]
async fn rows_of_a_module_never_granted_are_counted_not_shown() {
    let t = on_sale(&["licenses"]).await;
    let batch = json!({"licenses": [{
        "id": "1", "title": "پروانه فروشی", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let run = t.state.commands.run(&operator, "licenses.import", batch);
    run.await.unwrap();
    let rows = "/v1/daftar/tables/licenses_license/rows";
    let export = || json!({"table": "licenses_license"});
    let query = || json!({"sql": "SELECT title FROM licenses_license"});

    let (status, list) = t.call("GET", "/v1/daftar/tables", None).await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let found = list["tables"].as_array().unwrap().iter();
    let mut found = found.filter(|x| x["name"] == "licenses_license");
    assert_eq!(found.next().unwrap()["rows"], 1);
    let (status, body) = t.call("GET", rows, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = t.call("POST", "/v1/daftar/export", Some(export())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    let (status, body) = t.call("POST", "/v1/daftar/query", Some(query())).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["rows"], json!([[null]]), "{body}");

    grant(&t, "licenses").await;
    sqlx::query("UPDATE site_entitlement SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let system = Ctx::system(Actor::job(&["entitlement:system"]));
    let expire = t
        .state
        .commands
        .run(&system, "entitlement.expire", json!({}));
    expire.await.unwrap();
    assert!(!t.state.modules.is_enabled("licenses"), "it has ended");
    let (status, body) = t.call("GET", rows, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, body) = t.call("POST", "/v1/daftar/query", Some(query())).await;
    assert_eq!(body["rows"], json!([["پروانه فروشی"]]), "{body}");
}

/// The site's export leaves out the same rows.
#[cfg(feature = "shop")]
#[tokio::test]
async fn the_site_export_leaves_out_a_module_never_granted() {
    let t = on_sale(&["shop"]).await;
    let data = json!({"name": "دسته", "slug": "daste", "published": true}).to_string();
    sqlx::query(
        "INSERT INTO shop_shop_category (id, version, data, search_key, created_at, updated_at)
         VALUES ('c1', 1, ?, '', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
    )
    .bind(data)
    .execute(&t.state.pool)
    .await
    .unwrap();
    let path = "records/shop_category/c1.json";
    let tree = karb_server::home::tree(&t.state).await.unwrap();
    assert!(!tree.contains_key(path), "{:?}", tree.keys());
    grant(&t, "shop").await;
    let tree = karb_server::home::tree(&t.state).await.unwrap();
    assert!(tree.contains_key(path), "{:?}", tree.keys());
}

/// `karb wallet prices set` beside a running site. Off this thread: the site
/// may be in the middle of a write, and has to go on for the command to get
/// its turn.
async fn set_prices(
    file: &std::path::Path,
    config: &std::path::Path,
    more: &[&str],
) -> std::process::Output {
    let mut karb = std::process::Command::new(env!("CARGO_BIN_EXE_karb"));
    karb.args(["wallet", "prices", "set", "--file"])
        .arg(file)
        .args(more)
        .arg("--config")
        .arg(config);
    tokio::task::spawn_blocking(move || karb.output().unwrap())
        .await
        .unwrap()
}

/// The first price of a module that is off today is stored only with the
/// operator's word on whether this site is given it or sold it.
#[tokio::test]
async fn the_first_price_of_a_module_that_is_off_needs_grant_or_sell() {
    for (choice, granted) in [("grant", 1), ("sell", 0)] {
        let t = on_sale(&[]).await;
        let off = json!({"module": "shop", "enabled": false});
        let uri = "/v1/commands/modules.set_enabled";
        assert_eq!(t.call("POST", uri, Some(off)).await.0, StatusCode::OK);
        let config = t._dir.path().join("karb.toml");
        std::fs::write(
            &config,
            format!(
                "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
                t._dir.path().display().to_string()
            ),
        )
        .unwrap();
        let file = t._dir.path().join("prices.toml");
        let list = PriceList {
            units: vec![sold("shop")],
            ..PriceList::default()
        };
        std::fs::write(&file, toml::to_string(&list).unwrap()).unwrap();
        let set = async |more: &[&str]| set_prices(&file, &config, more).await;
        let refused = set(&[]).await;
        let err = String::from_utf8_lossy(&refused.stderr);
        assert!(!refused.status.success() && err.contains("shop"), "{err}");
        let stored: String = sqlx::query_scalar("SELECT value FROM wallet_price_list")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        assert!(!stored.contains("module:shop"), "{stored}");

        let done = set(&["--off-modules", choice]).await;
        let err = String::from_utf8_lossy(&done.stderr);
        assert!(done.status.success(), "{err}");
        let rows: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM site_entitlement
             WHERE feature = 'module:shop' AND revoked_at IS NULL",
        )
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
        assert_eq!(rows, granted, "{choice}");
        let on: i64 = sqlx::query_scalar("SELECT enabled FROM site_modules WHERE module = 'shop'")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        assert_eq!(on, 0, "it stays off");
        // Priced now, so a later list asks nothing.
        assert!(set(&[]).await.status.success());
    }
}

const CATEGORIES: &str = "/v1/daftar/tables/shop_shop_category/rows";

async fn category_row(pool: &SqlitePool) {
    let data = json!({"name": "دسته", "slug": "daste", "published": true}).to_string();
    sqlx::query(
        "INSERT INTO shop_shop_category (id, version, data, search_key, created_at, updated_at)
         VALUES ('c1', 1, ?, '', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
    )
    .bind(data)
    .execute(pool)
    .await
    .unwrap();
}

/// A site as the upgrade finds it, the shop switched off by its owner.
async fn before_the_upgrade(with_rows: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let state = build_state(
        Config::minimal(dir.path()),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    if with_rows {
        category_row(&state.pool).await;
    }
    for sql in [
        "UPDATE site_modules SET enabled = 0, reason = NULL WHERE module = 'shop'",
        "DROP TABLE site_entitlement",
        "ALTER TABLE ai_invocation DROP COLUMN images",
        "DROP INDEX outbox_provider_id",
        "DROP INDEX outbox_delivery",
        "ALTER TABLE outbox DROP COLUMN provider",
        "ALTER TABLE outbox DROP COLUMN provider_id",
        "ALTER TABLE outbox DROP COLUMN provider_code",
        "ALTER TABLE outbox DROP COLUMN delivery",
        "ALTER TABLE outbox DROP COLUMN delivery_asked_at",
        "ALTER TABLE users DROP COLUMN active",
        "DELETE FROM _sqlx_migrations WHERE version >= 20261222200000",
    ] {
        sqlx::query(sql).execute(&state.pool).await.unwrap();
    }
    state.pool.close().await;
    dir
}

/// What a module held at the upgrade stays its owner's to read, though it is
/// sold to the site afterwards; nothing else of it is open.
#[cfg(feature = "shop")]
#[tokio::test]
async fn what_was_here_at_the_upgrade_stays_readable_when_sold() {
    for with_rows in [true, false] {
        let dir = before_the_upgrade(with_rows).await;
        operator_sells(dir.path(), vec![sold("shop")]).await;
        let config = Config::minimal(dir.path());
        let t = start(dir, config).await;

        let open = if with_rows {
            StatusCode::OK
        } else {
            StatusCode::FORBIDDEN
        };
        assert_eq!(t.call("GET", CATEGORIES, None).await.0, open);
        let export = json!({"table": "shop_shop_category"});
        let (status, _) = t.call("POST", "/v1/daftar/export", Some(export)).await;
        assert_eq!(status, open);
        let tree = karb_server::home::tree(&t.state).await.unwrap();
        assert_eq!(
            tree.contains_key("records/shop_category/c1.json"),
            with_rows
        );
        let (status, body) = t.call("GET", "/v1/entities/shop_category", None).await;
        assert_eq!(status == StatusCode::OK, with_rows, "{body}");

        let data = json!({"data": {"name": "نو", "slug": "no"}});
        let (status, body) = t
            .call("POST", "/v1/entities/shop_category", Some(data))
            .await;
        assert_eq!(body["code"], "module.disabled", "{status} {body}");
        assert_eq!(t.public_status().await, StatusCode::NOT_FOUND);
        let (status, _) = t.buy().await;
        assert_ne!(status, StatusCode::NOT_FOUND);
    }
}

/// The config file cannot ask whether a module that was off at the upgrade is
/// given or sold, so its price waits for the operator's word.
#[cfg(feature = "shop")]
#[tokio::test]
async fn a_config_price_on_a_module_off_at_the_upgrade_waits_for_a_choice() {
    let dir = before_the_upgrade(false).await;
    let data_dir = dir.path().to_owned();
    let list = PriceList {
        units: vec![sold("shop")],
        ..PriceList::default()
    };
    let text = format!(
        "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n\n{}",
        data_dir.display().to_string(),
        toml::to_string(&std::collections::BTreeMap::from([(
            "wallet",
            std::collections::BTreeMap::from([("prices", &list)])
        )]))
        .unwrap()
    );
    let path = data_dir.join("karb.toml");
    std::fs::write(&path, text).unwrap();
    let file = data_dir.join("prices.toml");
    std::fs::write(&file, toml::to_string(&list).unwrap()).unwrap();

    let t = start(dir, Config::load(&path).unwrap()).await;
    let shop = t.shop().await;
    assert!(shop.get("locked").is_none(), "{shop}");
    let on = json!({"module": "shop", "enabled": true});
    let uri = "/v1/commands/modules.set_enabled";
    assert_eq!(t.call("POST", uri, Some(on)).await.0, StatusCode::OK);
    let line = async || {
        let config = Config::load(&path).unwrap();
        let now = chrono::Utc::now();
        let report = karb_server::status::collect(&t.state.pool, &config, None, now).await;
        report.items.into_iter().find(|i| i.name == "prices")
    };
    let said = line().await.expect("status names it").detail;
    assert!(
        said.contains("shop") && said.contains("--off-modules") && !said.contains('\n'),
        "{said}"
    );

    let set = async |more: &[&str]| set_prices(&file, &path, more).await;
    assert!(!set(&[]).await.status.success());
    let done = set(&["--off-modules", "sell"]).await;
    let err = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{err}");
    assert!(line().await.is_none());

    let (_, state) = build_app_with(
        Config::load(&path).unwrap(),
        modules(),
        Capabilities::default(),
    )
    .await
    .unwrap();
    assert!(!state.modules.is_enabled("shop"), "sold, and not bought");
}

/// After a subscription ends every door reads and none writes.
#[cfg(feature = "shop")]
#[tokio::test]
async fn after_a_subscription_ends_reading_is_open_and_writing_is_refused() {
    let t = on_sale(&["shop"]).await;
    grant(&t, "shop").await;
    let fields = json!({"name": "دسته", "slug": "daste", "published": true,
        "attributes": [], "position": 0});
    let data = json!({"data": fields});
    let (status, made) = t
        .call("POST", "/v1/entities/shop_category", Some(data))
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap().to_owned();
    sqlx::query("UPDATE site_entitlement SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.run_as_system("entitlement:system", "entitlement.expire")
        .await;
    assert!(!t.state.modules.is_enabled("shop"), "it has ended");

    let one = format!("/v1/entities/shop_category/{id}");
    for uri in ["/v1/entities/shop_category", &one, CATEGORIES] {
        let (status, body) = t.call("GET", uri, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
    let export = json!({"table": "shop_shop_category"});
    let (status, _) = t.call("POST", "/v1/daftar/export", Some(export)).await;
    assert_eq!(status, StatusCode::OK);

    let data = fields.clone();
    let writes = [
        (
            "POST",
            "/v1/entities/shop_category".to_owned(),
            Some(json!({"data": data})),
        ),
        (
            "PUT",
            one.clone(),
            Some(json!({"data": data, "version": 1})),
        ),
        ("DELETE", format!("{one}?version=1"), None),
        (
            "POST",
            "/v1/commands/shop_category.create".to_owned(),
            Some(json!({"data": data})),
        ),
    ];
    for (method, uri, body) in writes {
        let (status, body) = t.call(method, &uri, body).await;
        assert_eq!(status, StatusCode::CONFLICT, "{method} {uri}: {body}");
        assert_eq!(body["code"], "subscription.ended", "{method} {uri}: {body}");
        assert!(body.to_string().contains("تمدید"), "{body}");
    }
}

/// What a site holds from the upgrade is never asked whether it is filled in:
/// a price changes nothing a visitor sees.
#[cfg(all(feature = "licenses", feature = "journeys"))]
#[tokio::test]
async fn a_price_takes_nothing_from_a_site_that_held_the_module() {
    use karb_server::pack::{self, PackVars};
    let dir = tempfile::tempdir().unwrap();
    let plain = async || {
        build_app_with(
            Config::minimal(dir.path()),
            modules(),
            Capabilities::default(),
        )
        .await
        .unwrap()
    };
    let (_, state) = plain().await;
    let dental = pack::from_path(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packs/dental"
    )))
    .unwrap();
    pack::apply(&state, &dental, &PackVars::default(), false)
        .await
        .unwrap();
    // The pack switched off what it does not use; this site has them on.
    let switch = Ctx::system(Actor::job(&["modules:write"]));
    for module in ["shop", "licenses", "journeys"] {
        let input = json!({"module": module, "enabled": true});
        let run = state.commands.run(&switch, "modules.set_enabled", input);
        run.await.unwrap();
    }
    let sample = json!({"licenses": [{
        "id": "nemooneh-01", "title": "پروانه نمونه", "sector": "صنفی",
        "source_url": "https://example.test/1", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "document", "seq": 1, "label": "شرط"}],
    }]});
    let operator = Ctx::system(Actor::job(&["licenses:manage"]));
    let run = state.commands.run(&operator, "licenses.import", sample);
    run.await.unwrap();
    // Nothing bookable, and the shop has nothing published.
    for sql in [
        "DELETE FROM appointments_availability_rule",
        "DELETE FROM appointments_availability_override",
        "DROP TABLE site_entitlement",
        "ALTER TABLE ai_invocation DROP COLUMN images",
        "DROP INDEX outbox_provider_id",
        "DROP INDEX outbox_delivery",
        "ALTER TABLE outbox DROP COLUMN provider",
        "ALTER TABLE outbox DROP COLUMN provider_id",
        "ALTER TABLE outbox DROP COLUMN provider_code",
        "ALTER TABLE outbox DROP COLUMN delivery",
        "ALTER TABLE outbox DROP COLUMN delivery_asked_at",
        "ALTER TABLE users DROP COLUMN active",
        "DELETE FROM _sqlx_migrations WHERE version >= 20261222200000",
    ] {
        sqlx::query(sql).execute(&state.pool).await.unwrap();
    }
    state.pool.close().await;

    const PAGES: [&str; 7] = [
        "/",
        "/about",
        "/nobat",
        "/products",
        "/licenses",
        "/sectors",
        "/sitemap.xml",
    ];
    let seen = async || {
        let (app, state) = plain().await;
        let mut seen = Vec::new();
        for uri in PAGES {
            let res = app
                .clone()
                .oneshot(req("GET", uri, None, None))
                .await
                .unwrap();
            let status = res.status();
            let body = res.into_body().collect().await.unwrap().to_bytes();
            seen.push((uri, status, String::from_utf8_lossy(&body).into_owned()));
        }
        let mut list = state.modules.list();
        karb_server::readiness::describe(&state, &mut list).await;
        state.pool.close().await;
        (seen, list)
    };
    let (before, _) = seen().await;
    let sells = ["appointments", "shop", "licenses", "journeys"];
    operator_sells(dir.path(), sells.iter().map(|m| sold(m)).collect()).await;
    let (after, list) = seen().await;
    for (was, is) in before.iter().zip(&after) {
        assert_eq!((was.0, was.1), (is.0, is.1));
        assert!(was.2 == is.2, "{} changed: {}", is.0, is.2);
    }
    for m in list.as_array().unwrap() {
        assert!(m.get("setup").is_none(), "{m}");
    }
}

/// The control room's module is not sold where there is no control room: it
/// would be switched off at the next start.
#[tokio::test]
async fn fleet_is_not_sold_without_a_control_room() {
    let t = on_sale(&["fleet"]).await;
    let system = Ctx::system(Actor::system());
    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let before = wallet::status(&t.state.pool).await.unwrap().balance_rial;
    let buy = json!({"feature": "module:fleet", "unit": "30d", "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (status, body) = t.call("POST", uri, Some(buy)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("اتاق کنترل"), "{body}");
    assert!(body.to_string().contains("nothing_to_sell"), "{body}");
    assert_eq!(
        wallet::status(&t.state.pool).await.unwrap().balance_rial,
        before
    );
}

/// A module no panel screen fills, that says so in a sentence of its own.
struct Unloaded;

struct UnloadedWork;

#[async_trait::async_trait]
impl karb_core::sdk::Readiness for UnloadedWork {
    async fn missing(&self) -> anyhow::Result<karb_core::sdk::Missing> {
        Ok(karb_core::sdk::Missing::NotOnPanel("unloaded.not_loaded"))
    }
}

const UNLOADED_SAYS: &str = "داده‌های این ماژول آزمایشی را فقط مدیر فنی بارگذاری می‌کند.";

const UNLOADED_WORDS: &[(&str, &[(&str, &str)])] =
    &[("fa", &[("unloaded.not_loaded", UNLOADED_SAYS)])];

impl Module for Unloaded {
    fn manifest(&self) -> &'static str {
        "id = \"unloaded\"\nversion = \"0.1.0\"\nlabel = \"unloaded\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut karb_core::sdk::ModuleBuilder) {
        m.readiness(|_db| UnloadedWork);
        m.wording(UNLOADED_WORDS);
    }
}

/// A sale is refused in the module's own words, not in another module's:
/// the server keeps no sentence about what a module lacks.
#[tokio::test]
async fn a_module_no_panel_fills_is_refused_in_its_own_words() {
    let dir = tempfile::tempdir().unwrap();
    operator_sells(dir.path(), vec![sold("unloaded")]).await;
    let config = Config::minimal(dir.path());
    let mut with = modules();
    with.push(Box::new(Unloaded));
    let t = start_with(dir, config, with).await;
    let system = Ctx::system(Actor::system());
    let wallet_ctx = WalletCtx::new(&t.state.pool, &system);
    wallet::topup(&wallet_ctx, FAKE_TOPUP, "test")
        .await
        .unwrap();
    let buy = json!({"feature": "module:unloaded", "unit": "30d", "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (status, body) = t.call("POST", uri, Some(buy)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let body = body.to_string();
    assert!(body.contains("nothing_to_sell"), "{body}");
    assert!(body.contains(UNLOADED_SAYS), "{body}");
    assert!(!body.contains("فهرست مجوزها"), "{body}");
}

/// Every row of every table, as text: what a read must leave untouched. Not
/// the tables the running site writes by itself, whatever is asked of it: its
/// heartbeat, the jobs' own bookkeeping and the scan job's position.
#[cfg(feature = "appointments")]
async fn dump(pool: &SqlitePool) -> Vec<String> {
    use sqlx::{AssertSqlSafe, Row};
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
         AND name NOT IN ('heartbeat', 'job_state', 'subscription_bookmark') ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut out = Vec::new();
    for t in tables {
        let columns: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?1)")
            .bind(&t)
            .fetch_all(pool)
            .await
            .unwrap();
        let row: Vec<String> = columns.iter().map(|c| format!("quote(\"{c}\")")).collect();
        let sql = format!("SELECT {} AS r FROM \"{t}\"", row.join(" || '|' || "));
        let mut rows: Vec<String> = sqlx::query(AssertSqlSafe(sql))
            .fetch_all(pool)
            .await
            .unwrap()
            .iter()
            .map(|r| format!("{t}: {}", r.get::<String, _>("r")))
            .collect();
        rows.sort();
        out.append(&mut rows);
    }
    out
}

#[cfg(feature = "appointments")]
const READS: &[(&str, &str)] = &[
    ("appointments", "appointment.day"),
    ("appointments", "appointment.upcoming"),
    ("appointments", "appointment.hours.get"),
    ("crm", "crm.notice.clients"),
    ("crm", "crm.notice.result"),
    ("shop", "shop_order.waiting"),
];

#[cfg(feature = "appointments")]
fn input(command: &str) -> Value {
    match command {
        "appointment.day" => json!({"date": "2030-01-05"}),
        _ => json!({}),
    }
}

#[cfg(feature = "appointments")]
async fn run(t: &T, cookie: &str, command: &str) -> (StatusCode, String) {
    let res = t
        .app
        .clone()
        .oneshot(req(
            "POST",
            &format!("/v1/commands/{command}"),
            Some(cookie),
            Some(input(command)),
        ))
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// A command that declares it only reads still answers a signed-in person
/// after the paid period, with what it said before, and changes nothing.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn after_the_end_a_signed_in_person_still_reads_and_nothing_else_does() {
    let t = on_sale(&["shop", "appointments", "crm"]).await;
    for module in ["shop", "appointments", "crm"] {
        grant(&t, module).await;
    }
    let (status, made) = t
        .call(
            "POST",
            "/v1/entities/crm_business",
            Some(json!({"data": {"name": "کلینیک الف"}})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    // A running deal makes the business a client; one doctor, one booking
    // and one new order, as rows.
    for (table, id, data) in [
        (
            "appointments_provider",
            "p1",
            json!({"name": "دکتر الف", "location": "l1"}),
        ),
        (
            "appointments_booking",
            "b1",
            json!({"provider": "p1", "status": "booked", "name": "سارا",
                "local_date": "2030-01-05", "start_at": "2030-01-05T06:00:00.000Z",
                "end_at": "2030-01-05T06:30:00.000Z"}),
        ),
        (
            "crm_crm_opportunity",
            "d1",
            json!({"title": "کلینیک الف", "business": made["id"], "stage": "active"}),
        ),
        (
            "shop_shop_order",
            "o1",
            json!({"state": "new", "payment_state": "unpaid"}),
        ),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?1, ?2, 1, '', '2020-01-01T00:00:00.000Z', '2020-01-01T00:00:00.000Z')"
        )))
        .bind(id)
        .bind(data.to_string())
        .execute(&t.state.pool)
        .await
        .unwrap();
    }

    let mut before = Vec::new();
    for (_, command) in READS {
        let (status, body) = run(&t, &t.cookie, command).await;
        assert_eq!(status, StatusCode::OK, "{command}: {body}");
        before.push(body);
    }
    for (said, row) in [(0, "سارا"), (1, "سارا"), (2, "دکتر الف"), (3, "کلینیک الف")]
    {
        assert!(before[said].contains(row), "{}", before[said]);
    }
    assert!(before[5].contains("\"new\":1"), "{}", before[5]);
    let colleague = member(&t, "colleague", "[\"faq:read\"]").await;

    sqlx::query("UPDATE site_entitlement SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.run_as_system("entitlement:system", "entitlement.expire")
        .await;
    for module in ["shop", "appointments", "crm"] {
        assert!(!t.state.modules.is_enabled(module), "{module}");
    }

    let rows = dump(&t.state.pool).await;
    for ((_, command), said) in READS.iter().zip(&before) {
        let (status, body) = run(&t, &t.cookie, command).await;
        assert_eq!(status, StatusCode::OK, "{command}: {body}");
        assert_eq!(&body, said, "{command}");

        let (status, body) = run(&t, &colleague, command).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{command}: {body}");

        let owner = Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        };
        let mut visitor = owner.clone();
        visitor.kind = ActorKind::Visitor;
        for actor in [Actor::agent_for(&owner), visitor, Actor::job(&["*:*"])] {
            let kind = actor.kind;
            let ran = t
                .state
                .commands
                .run(&Ctx::system(actor), command, input(command))
                .await;
            assert!(ran.is_err(), "{command} answered {kind:?}: {ran:?}");
        }
    }
    assert_eq!(dump(&t.state.pool).await, rows, "a read wrote something");

    // A writing command of the same module is still refused.
    let hours = json!({"days": [], "ranges": [], "check_only": true});
    let (status, body) = t
        .call("POST", "/v1/commands/appointment.hours.set", Some(hours))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "subscription.ended", "{body}");

    // The owner's own switch is not the end of a period.
    for module in ["shop", "appointments", "crm"] {
        let off = json!({"module": module, "enabled": false});
        let (status, body) = t
            .call("POST", "/v1/commands/modules.set_enabled", Some(off))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    for (_, command) in READS {
        let (status, body) = run(&t, &t.cookie, command).await;
        assert_eq!(status, StatusCode::CONFLICT, "{command}: {body}");
    }
}

/// Never bought is not an ended period.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_module_never_given_answers_no_read() {
    let t = on_sale(&["shop", "appointments", "crm"]).await;
    for (module, command) in READS {
        assert!(!t.state.modules.is_enabled(module), "{module}");
        let (status, body) = run(&t, &t.cookie, command).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{command}: {body}");
        assert!(body.contains("module.disabled"), "{command}: {body}");
    }
}

/// Lets `seconds` pass for what the site holds (its rows move back by that
/// much, the clock stays), then runs the daily pass.
async fn later(t: &T, seconds: i64) {
    let back = format!("-{seconds} seconds");
    sqlx::query(
        "UPDATE site_entitlement SET
         starts_at = strftime('%Y-%m-%dT%H:%M:%fZ', starts_at, ?1),
         expires_at = strftime('%Y-%m-%dT%H:%M:%fZ', expires_at, ?1)",
    )
    .bind(back)
    .execute(&t.state.pool)
    .await
    .unwrap();
    t.run_as_system("entitlement:system", "entitlement.expire")
        .await;
}

const DAY: i64 = 24 * 60 * 60;
/// The slack on each side of an end, far less than a day.
const MINUTE: i64 = 60;

/// A new site that sells the shop for `unit`, with money in its wallet.
async fn selling_for(unit: &str) -> T {
    let dir = tempfile::tempdir().unwrap();
    let price = UnitPrice {
        unit: unit.into(),
        ..sold("shop")
    };
    operator_sells(dir.path(), vec![price]).await;
    let config = Config::minimal(dir.path());
    let t = start(dir, config).await;
    let topup = json!({"amount_rial": FAKE_TOPUP});
    let (status, started) = t.call("POST", "/v1/wallet/topup", Some(topup)).await;
    assert_eq!(status, StatusCode::OK, "{started}");
    let track = started["track_id"].as_str().unwrap();
    t.gateway.pay(track);
    let back = format!("/pay/callback?trackId={track}");
    assert_eq!(t.call("GET", &back, None).await.0, StatusCode::SEE_OTHER);
    t
}

async fn buy_for(t: &T, unit: &str) {
    let input = json!({"feature": "module:shop", "unit": unit, "amount_rial": FAKE_PRICE});
    let uri = "/v1/commands/entitlement.purchase";
    let (status, out) = t.call("POST", uri, Some(input)).await;
    assert_eq!(status, StatusCode::OK, "{out}");
}

/// What was paid for is open until the last minute of the period, and closed
/// a minute after it.
async fn open_for_exactly(unit: &str, days: i64) {
    let t = selling_for(unit).await;
    buy_for(&t, unit).await;
    later(&t, days * DAY - MINUTE).await;
    assert_eq!(
        t.public_status().await,
        StatusCode::OK,
        "bought for {unit}: closed before {days} days had passed"
    );
    later(&t, 2 * MINUTE).await;
    assert_eq!(
        t.public_status().await,
        StatusCode::NOT_FOUND,
        "bought for {unit}: still open after {days} days"
    );
}

#[tokio::test]
async fn a_year_bought_is_open_for_365_days() {
    open_for_exactly("365d", 365).await;
}

#[tokio::test]
async fn a_month_bought_is_open_for_30_days() {
    open_for_exactly("30d", 30).await;
}

/// Renewing a day early adds a whole period after the one still running.
#[tokio::test]
async fn a_renewal_before_the_end_loses_no_day_and_gives_none() {
    for (unit, days) in [("30d", 30), ("365d", 365)] {
        let t = selling_for(unit).await;
        buy_for(&t, unit).await;
        later(&t, (days - 1) * DAY).await;
        buy_for(&t, unit).await;
        // The day that was left, then the whole new period but a minute.
        later(&t, (days + 1) * DAY - MINUTE).await;
        assert_eq!(
            t.public_status().await,
            StatusCode::OK,
            "renewed {unit}: days were lost"
        );
        later(&t, 2 * MINUTE).await;
        assert_eq!(
            t.public_status().await,
            StatusCode::NOT_FOUND,
            "renewed {unit}: days were given"
        );
    }
}
