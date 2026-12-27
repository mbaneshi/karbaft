//! Pieces (compositions) through the server (UI primitives stage 5c, #670):
//! the library over HTTP, pieces rendered expanded, repeats over a public
//! source, packs that carry pieces.
#![cfg(all(feature = "leads", feature = "appointments"))]

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

/// Every test boots a site, which loads the process-wide piece library from
/// its own database: the tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A throwaway password made at run time from the process id and the clock.
fn test_password() -> String {
    format!(
        "p{}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    password: String,
    _dir: tempfile::TempDir,
    _one: tokio::sync::MutexGuard<'static, ()>,
}

/// A site with every module, the page builder on.
async fn setup() -> T {
    let one = ONE.lock().await;
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let password = test_password();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    let t = T {
        app,
        state,
        admin,
        password,
        _dir: dir,
        _one: one,
    };
    let layout = json!({"group": "layout", "value": {"enabled": true}, "version": 0});
    t.run("settings.update", layout).await;
    t
}

/// A test piece from the kernel's fixtures, under `type_`.
fn fixture(file: &str, type_: &str) -> Value {
    let path = format!(
        "{}/../core/tests/fixtures/pieces/{file}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["type"] = json!(type_);
    v
}

impl T {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.try_run(command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn try_run(
        &self,
        command: &str,
        input: Value,
    ) -> Result<Value, karb_core::command::CommandError> {
        self.state.commands.run(&self.admin, command, input).await
    }

    async fn page(&self, slug: &str, doc: Value) -> String {
        let page = json!({"slug": slug, "title": "t", "published": true, "doc": doc});
        let out = self.run("page.create", json!({"data": page})).await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn save(&self, piece: Value, base: u32) -> Value {
        self.run(
            "composition.save",
            json!({"piece": piece, "base_version": base}),
        )
        .await
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, String) {
        let mut req = req;
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let body = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    async fn get(&self, uri: &str) -> (StatusCode, String) {
        let req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        self.send(req).await
    }

    async fn html(&self, uri: &str) -> String {
        let (status, body) = self.get(uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
        body
    }

    async fn cookie(&self) -> String {
        let body = json!({"username": "admin", "password": self.password});
        let req = Request::builder()
            .method("POST")
            .uri("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let mut req = req;
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let c = res.headers()[header::SET_COOKIE].to_str().unwrap();
        c.split(';').next().unwrap().to_owned()
    }

    async fn post(&self, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::COOKIE, self.cookie().await)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let (status, body) = self.send(req).await;
        (status, serde_json::from_str(&body).unwrap_or(Value::Null))
    }
}

#[tokio::test]
async fn the_generic_create_is_checked_like_save() {
    let t = setup().await;
    let ty = "lib_generic_cycle";
    let mut p = fixture("price_row", ty);
    p["variants"][0]["body"]["children"][0] =
        json!({"id": "me", "type": ty, "version": 1, "props": {"title": "x"}});
    let (status, body) = t.post("/v1/entities/composition", json!({"data": p})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.to_string().contains("composition.cycle"), "{body}");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM site_composition")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
    // The same piece without the cycle is written, and reaches the registry
    // at the next composition command.
    let good = fixture("price_row", ty);
    let (status, body) = t
        .post("/v1/entities/composition", json!({"data": good}))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

// --- rendering (Task 7) ------------------------------------------------------

fn section(blocks: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": blocks}]})
}

fn image(id: &str) -> Value {
    json!({"id": id, "type": "image",
           "props": {"image_src": "/static/samples/room.svg", "image_alt": "اتاق"}})
}

/// `type_` at version 1 as `pr1`, its media slot holding `i1`.
fn row(ty: &str, props: Value) -> Value {
    json!({"id": "pr1", "type": ty, "version": 1, "props": props,
           "children": [{"id": "pr1-media", "type": "slot", "props": {"name": "media"},
                         "children": [image("i1")]}]})
}

/// The page's `<main>`.
fn main_of(html: &str) -> &str {
    let from = html.find("<main").unwrap_or(0);
    let to = html.find("</main>").unwrap_or(html.len());
    &html[from..to]
}

fn in_order(hay: &str, needles: &[&str]) {
    let mut at = 0;
    for n in needles {
        let k = hay[at..]
            .find(n)
            .unwrap_or_else(|| panic!("{n} not after {at}: {hay}"));
        at += k + n.len();
    }
}

#[tokio::test]
async fn an_instance_renders_its_body_with_its_props() {
    let t = setup().await;
    let ty = "lib_render_row";
    t.save(fixture("price_row", ty), 0).await;
    let props = json!({"title": "قیمت‌ها", "body": "متن کوتاه"});
    t.page("a", section(vec![row(ty, props)])).await;
    let body = t.html("/a").await;
    in_order(
        main_of(&body),
        &[
            r#"id="pr1-box""#,
            r#"id="pr1-title""#,
            "قیمت‌ها",
            r#"id="pr1-body""#,
            "متن کوتاه",
            r#"id="i1""#,
        ],
    );
    assert!(!body.contains("{{"), "{body}");
}

#[tokio::test]
async fn a_missing_version_renders_nothing_or_its_template() {
    let t = setup().await;
    let ty = "lib_missing_row";
    t.save(fixture("price_row", ty), 0).await;
    let text = json!({"id": "t1", "type": "text", "props": {"markdown": "بقیهٔ صفحه"}});
    t.page("a", section(vec![row(ty, json!({"title": "x"})), text]))
        .await;
    sqlx::query("DELETE FROM site_composition")
        .execute(&t.state.pool)
        .await
        .unwrap();
    karb_core::site::library::load(&t.state.pool).await.unwrap();
    let body = t.html("/a").await;
    assert!(!body.contains("pr1"), "{body}");
    assert!(main_of(&body).contains("بقیهٔ صفحه"));
}

async fn post_form(t: &T, uri: &str, fields: &[(&str, &str)]) -> (StatusCode, String) {
    let enc = |s: &str| -> String {
        s.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    };
    let form: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect();
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(form.join("&")))
        .unwrap();
    t.send(req).await
}

#[tokio::test]
async fn a_form_inside_a_piece_posts_and_shows_its_errors() {
    let t = setup().await;
    let ty = "lib_form_box";
    let mut p = fixture("price_row", ty);
    p["slots"] = json!([]);
    p["variants"][0]["body"] = json!({"id": "box", "type": "box", "props": {}, "children": [
        {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 2}},
        {"id": "contact", "type": "form", "props": {"title": "مشاوره", "target": "lead"}}]});
    t.save(p, 0).await;
    let inst = json!({"id": "f1", "type": ty, "version": 1, "props": {"title": "تماس"}});
    t.page("a", section(vec![inst])).await;
    let bad = [
        ("name", "مریم"),
        ("phone", "02112345678"),
        ("message", "سلام"),
    ];
    let (status, body) = post_form(&t, "/f/a/f1-contact", &bad).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    in_order(
        &body,
        &[
            r#"id="f1-box""#,
            r#"action="/f/a/f1-contact""#,
            "شمارهٔ موبایل درست نیست.",
        ],
    );
    let good = [
        ("name", "مریم"),
        ("phone", "۰۹۱۲ ۳۴۵ ۶۷۸۹"),
        ("message", "سلام"),
        ("website", ""),
    ];
    let (status, _) = post_form(&t, "/f/a/f1-contact", &good).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let leads: Vec<String> = sqlx::query_scalar("SELECT data FROM leads_lead")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(leads.len(), 1);
}

async fn posts(t: &T) {
    for (slug, title, at, published) in [
        ("one", "نوشتهٔ یک", "2026-12-01T08:00:00.000Z", true),
        ("two", "نوشتهٔ دو", "2026-12-02T08:00:00.000Z", true),
        ("three", "نوشتهٔ سه", "2026-12-03T08:00:00.000Z", true),
        ("draft", "پیش‌نویس پنهان", "2026-12-04T08:00:00.000Z", false),
    ] {
        let post = json!({"slug": slug, "title": title, "body": "متن", "published": published,
                          "published_at": at});
        t.run("post.create", json!({"data": post})).await;
    }
}

/// A grid over `bind` whose one child is a box with the item's `field` as a
/// heading and a literal text.
fn repeat(bind: Value, field: &str) -> Value {
    json!({"id": "g", "type": "grid", "props": {}, "style": {"columns": {"base": "1", "tablet": "3"}},
           "bind": bind, "children": [{"id": "card", "type": "box", "props": {}, "children": [
               {"id": "name", "type": "heading", "props": {"text": format!("{{{{item.{field}}}}}"), "level": 3}},
               {"id": "price", "type": "text", "props": {"markdown": "۹۹۰٬۰۰۰ تومان"}}]}]})
}

#[tokio::test]
async fn unpublished_records_never_appear_in_a_bound_repeat() {
    let t = setup().await;
    posts(&t).await;
    t.page(
        "a",
        section(vec![repeat(
            json!({"from": "site.posts", "limit": 6}),
            "title",
        )]),
    )
    .await;
    let body = t.html("/a").await;
    let main = main_of(&body);
    in_order(
        main,
        &[
            r#"id="card-1""#,
            "نوشتهٔ سه",
            r#"id="card-2""#,
            "نوشتهٔ دو",
            r#"id="card-3""#,
        ],
    );
    assert!(!main.contains("پیش‌نویس پنهان"), "{main}");
    assert!(!main.contains("card-4") && !main.contains("{{"), "{main}");
}

#[cfg(feature = "shop")]
async fn products(t: &T) {
    let cat = t
        .run(
            "shop_category.create",
            json!({"data": {"name": "گوشی", "slug": "phones", "position": 1,
                "attributes": [], "published": true}}),
        )
        .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for (name, slug, published) in [
        ("گلکسی", "galaxy", true),
        ("آیفون", "iphone", true),
        ("شیائومی", "xiaomi", true),
        ("پنهان", "hidden", false),
    ] {
        let p = json!({"data": {"name": name, "slug": slug, "code": slug.to_uppercase(),
            "category": cat, "price_rial": 1_000_000, "in_stock": true, "photos": [],
            "description": "توضیح", "attributes": [], "published": published}});
        t.run("shop_product.create", p).await;
    }
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn a_grid_bound_to_products_repeats_its_card() {
    let t = setup().await;
    products(&t).await;
    t.page(
        "a",
        section(vec![repeat(
            json!({"from": "shop.products", "limit": 2}),
            "name",
        )]),
    )
    .await;
    let main = t.html("/a").await;
    let main = main_of(&main);
    in_order(
        main,
        &[r#"id="card-1""#, "شیائومی", r#"id="card-2""#, "آیفون"],
    );
    assert!(
        !main.contains("card-3") && !main.contains("پنهان"),
        "{main}"
    );
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn a_source_repeat_shows_only_what_the_source_returns() {
    let t = setup().await;
    products(&t).await;
    let id = t
        .page(
            "a",
            section(vec![repeat(
                json!({"from": "shop.products", "limit": 3}),
                "name",
            )]),
        )
        .await;
    let main = t.html("/a").await;
    for name in ["گلکسی", "آیفون", "شیائومی", "۹۹۰٬۰۰۰ تومان"] {
        assert!(main_of(&main).contains(name), "{name}");
    }
    let stored: String = sqlx::query_scalar("SELECT data FROM site_page WHERE id = ?")
        .bind(&id)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    for name in ["گلکسی", "آیفون", "شیائومی"] {
        assert!(!stored.contains(name), "{stored}");
    }
    let (pid, version): (String, i64) = sqlx::query_as(
        "SELECT id, version FROM shop_shop_product WHERE json_extract(data, '$.slug') = 'galaxy'",
    )
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    let row: String = sqlx::query_scalar("SELECT data FROM shop_shop_product WHERE id = ?")
        .bind(&pid)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let mut data: Value = serde_json::from_str(&row).unwrap();
    data["name"] = json!("گلکسی تازه");
    let input = json!({"id": pid, "version": version, "data": data});
    t.run("shop_product.update", input).await;
    let main = t.html("/a").await;
    assert!(main_of(&main).contains("گلکسی تازه"));
}

#[tokio::test]
async fn instance_props_translate_by_id() {
    let t = setup().await;
    let ty = "lib_tr_row";
    t.save(fixture("price_row", ty), 0).await;
    t.page(
        "home",
        section(vec![row(ty, json!({"title": "قیمت‌ها", "body": "متن"}))]),
    )
    .await;
    let stored: String = sqlx::query_scalar("SELECT data FROM site_page")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let fields =
        karb_core::site::translatable::page_fields(&serde_json::from_str(&stored).unwrap());
    let paths: Vec<&str> = fields.iter().map(|(p, _)| p.as_str()).collect();
    assert!(paths.contains(&"block:pr1/title"), "{paths:?}");
    assert!(!paths.contains(&"block:pr1/body"), "{paths:?}");
    let untranslatable = karb_core::site::translatable::untranslatable_blocks(
        &serde_json::from_str(&stored).unwrap(),
    );
    assert!(
        !untranslatable
            .iter()
            .any(|b| b == "pr1" || b == "pr1-media"),
        "{untranslatable:?}"
    );
    for (group, value) in [
        ("languages", json!({"base": "fa", "enabled": ["en"]})),
        (
            "site",
            json!({"name": "فرزانیکا", "tagline": "", "primary_color": "#16235A", "show_tagline": true}),
        ),
        ("chrome", json!({"menu": [{"label": "خانه", "href": "/"}]})),
    ] {
        t.run(
            "settings.update",
            json!({"group": group, "version": 0, "value": value}),
        )
        .await;
    }
    let page_id: String = sqlx::query_scalar("SELECT id FROM site_page")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    for (target, fields) in [
        (
            ("settings", "site".to_owned()),
            json!({"name": "Farzanica"}),
        ),
        (
            ("settings", "chrome".to_owned()),
            json!({"menu://label": "Home"}),
        ),
        (
            ("page", page_id),
            json!({"title": "Prices page", "block:pr1/title": "Prices", "block:i1/image_alt": "A room"}),
        ),
    ] {
        let input = json!({"target_type": target.0, "target_id": target.1, "lang": "en",
                           "fields": fields, "published": true});
        t.run("translation.set", input).await;
    }
    // The home page, the site name and the menu make a language ready.
    let en = t.html("/en").await;
    in_order(main_of(&en), &[r#"id="pr1-title""#, "Prices<"]);
    assert!(!main_of(&en).contains("قیمت‌ها"), "{en}");
}

#[tokio::test]
async fn compositions_add_no_public_route() {
    let t = setup().await;
    let (unknown, _) = t.get("/nowhere-at-all").await;
    for path in ["/v1/compositions/x", "/v1/compositions/lib_x", "/lib_x"] {
        let (status, _) = t.get(path).await;
        assert!(
            status == unknown
                || status == StatusCode::NOT_FOUND
                || status == StatusCode::UNAUTHORIZED,
            "{path}: {status}"
        );
    }
}

// --- packs (Task 8) ----------------------------------------------------------

use karb_server::pack::{self, Pack, PackVars};

/// The professional pack with `pieces`, the page builder on and one page
/// `p` holding `page_blocks`.
fn pack_with(pieces: Vec<Value>, page_blocks: Vec<Value>) -> Pack {
    let mut v = serde_json::to_value(pack::by_name("professional").unwrap()).unwrap();
    v["id"] = json!("t-pieces");
    v["compositions"] = json!(pieces);
    v["layout"] = json!(true);
    v["pages"] =
        json!([{"slug": "p", "title": "p", "published": true, "doc": section(page_blocks)}]);
    v["posts"] = json!([]);
    serde_json::from_value(v).unwrap()
}

async fn count(t: &T, table: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM {table}");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

/// A site with every module and nothing saved yet.
async fn bare() -> T {
    let t = setup().await;
    sqlx::query("DELETE FROM settings")
        .execute(&t.state.pool)
        .await
        .unwrap();
    t
}

#[tokio::test]
async fn a_pack_with_a_bad_piece_is_refused_before_anything_is_written() {
    let t = bare().await;
    let good = fixture("price_row", "lib_pack_good");
    let mut bad = fixture("price_row", "lib_pack_bad");
    bad["variants"][0]["body"]["children"][0]["type"] = json!("nope");
    let p = pack_with(
        vec![good, bad],
        vec![row("lib_pack_good", json!({"title": "x"}))],
    );
    let e = pack::apply(&t.state, &p, &PackVars::default(), false)
        .await
        .unwrap_err();
    let e = format!("{e:#}");
    assert!(
        e.contains("lib_pack_bad") && e.contains("/variants/0/body/children/0/type"),
        "{e}"
    );
    assert_eq!(count(&t, "site_page").await, 0);
    assert_eq!(count(&t, "site_composition").await, 0);
    assert_eq!(count(&t, "settings").await, 0);
}

#[tokio::test]
async fn a_pack_upgrade_never_moves_a_pin() {
    let t = bare().await;
    let v1 = fixture("price_row", "lib_p");
    let one = pack_with(vec![v1.clone()], vec![row("lib_p", json!({"title": "x"}))]);
    let got = pack::apply(&t.state, &one, &PackVars::default(), false)
        .await
        .unwrap();
    assert!(
        got.iter().any(|c| c.to_string() == "+ piece lib_p@1"),
        "{got:?}"
    );
    let mut v2 = v1.clone();
    v2["version"] = json!(2);
    v2["label"] = json!("ردیف تازه");
    let mut placed = row("lib_p", json!({"title": "x"}));
    placed["version"] = json!(2);
    let two = pack_with(vec![v1, v2], vec![placed]);
    let got = pack::apply(&t.state, &two, &PackVars::default(), false)
        .await
        .unwrap();
    let lines: Vec<String> = got.iter().map(ToString::to_string).collect();
    assert!(lines.contains(&"= piece lib_p@1".into()), "{lines:?}");
    assert!(lines.contains(&"+ piece lib_p@2".into()), "{lines:?}");
    assert!(lines.contains(&"= page p".into()), "{lines:?}");
    assert_eq!(karb_core::site::composition::versions("lib_p"), [1, 2]);
    let mut conn = t.state.pool.acquire().await.unwrap();
    let uses = karb_core::site::library::uses(&mut conn, "lib_p")
        .await
        .unwrap();
    assert_eq!(uses.len(), 1);
    assert_eq!((uses[0].slug.as_str(), uses[0].version), ("p", 1));
}

#[tokio::test]
async fn a_pack_piece_declared_differently_is_refused() {
    let t = bare().await;
    let v1 = fixture("price_row", "lib_q");
    pack::apply(
        &t.state,
        &pack_with(vec![v1.clone()], vec![]),
        &PackVars::default(),
        false,
    )
    .await
    .unwrap();
    let mut other = v1;
    other["label"] = json!("دیگر");
    let e = pack::apply(
        &t.state,
        &pack_with(vec![other], vec![]),
        &PackVars::default(),
        false,
    )
    .await
    .unwrap_err();
    assert!(format!("{e:#}").contains("declared differently"), "{e:#}");
}

// --- adopt (part 5c-2, Task 13) ----------------------------------------------

impl T {
    async fn get_auth(&self, uri: &str) -> (StatusCode, String) {
        let req = Request::builder()
            .uri(uri)
            .header(header::COOKIE, self.cookie().await)
            .body(Body::empty())
            .unwrap();
        self.send(req).await
    }
}

/// `price_row` at version 2: the same props, one more literal text.
fn row_v2(ty: &str) -> Value {
    let mut p = fixture("price_row", ty);
    let children = p["variants"][0]["body"]["children"].as_array_mut().unwrap();
    children.push(json!({"id": "v2", "type": "text", "props": {"markdown": "نسخهٔ دو"}}));
    p
}

/// Three pages pin `ty` v1, a fourth places nothing; v2 is saved.
async fn three_pages(t: &T, ty: &str) -> Vec<String> {
    t.save(fixture("price_row", ty), 0).await;
    let mut ids = vec![];
    for slug in ["a", "b", "c"] {
        let props = json!({"title": format!("صفحهٔ {slug}")});
        ids.push(t.page(slug, section(vec![row(ty, props)])).await);
    }
    let text = json!({"id": "t1", "type": "text", "props": {"markdown": "تنها"}});
    ids.push(t.page("d", section(vec![text])).await);
    t.save(row_v2(ty), 1).await;
    ids
}

async fn bodies(t: &T) -> Vec<String> {
    let mut out = vec![];
    for slug in ["a", "b", "c", "d"] {
        out.push(t.html(&format!("/{slug}")).await);
    }
    out
}

async fn adopt(t: &T, ty: &str, to: u32) -> (StatusCode, Value) {
    t.post(&format!("/v1/compositions/{ty}/adopt"), json!({"to": to}))
        .await
}

#[tokio::test]
async fn a_linked_piece_changes_pages_only_through_adopt() {
    let t = setup().await;
    let ty = "lib_adopt_only";
    three_pages(&t, ty).await;
    let saved = bodies(&t).await;
    assert!(saved.iter().all(|b| !b.contains("نسخهٔ دو")));
    let (status, cs) = adopt(&t, ty, 2).await;
    assert_eq!(status, StatusCode::OK, "{cs}");
    assert_eq!(cs["status"], "proposed");
    assert_eq!(bodies(&t).await, saved, "nothing moves before approval");
    t.run("changeset.approve", json!({"id": cs["id"]})).await;
    let after = bodies(&t).await;
    for b in &after[..3] {
        assert!(main_of(b).contains("نسخهٔ دو"), "{b}");
    }
    assert_eq!(after[3], saved[3], "a page with no use is untouched");
}

#[tokio::test]
async fn adopt_previews_every_affected_page() {
    let t = setup().await;
    let ty = "lib_adopt_preview";
    let ids = three_pages(&t, ty).await;
    let (_, uses) = t.get_auth(&format!("/v1/compositions/{ty}/uses")).await;
    let uses: Value = serde_json::from_str(&uses).unwrap();
    assert_eq!(uses["items"].as_array().unwrap().len(), 3, "{uses}");
    assert_eq!(uses["items"][0]["version"], 1);
    let (_, cs) = adopt(&t, ty, 2).await;
    let changes = cs["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 3, "{cs}");
    for op in cs["ops"].as_array().unwrap() {
        assert_eq!(op["command"], "page.change");
        assert_eq!(
            op["input"]["ops"],
            json!([{"op": "pin", "id": "pr1", "version": 2}])
        );
    }
    let id = cs["id"].as_str().unwrap();
    for page in &ids[..3] {
        let (status, html) = t
            .get_auth(&format!("/v1/changesets/{id}/preview/{page}"))
            .await;
        assert_eq!(status, StatusCode::OK);
        assert!(html.contains("نسخهٔ دو"), "{html}");
        assert!(html.contains("پیش‌نمایش — هنوز منتشر نشده"), "{html}");
    }
    let (status, _) = t
        .get_auth(&format!("/v1/changesets/{id}/preview/{}", ids[3]))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn adopt_can_be_undone_by_pinning_back() {
    let t = setup().await;
    let ty = "lib_adopt_undo";
    three_pages(&t, ty).await;
    let saved = bodies(&t).await;
    let (_, cs) = adopt(&t, ty, 2).await;
    t.run("changeset.approve", json!({"id": cs["id"]})).await;
    let (status, back) = adopt(&t, ty, 1).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert_eq!(back["changes"].as_array().unwrap().len(), 3);
    t.run("changeset.approve", json!({"id": back["id"]})).await;
    assert_eq!(bodies(&t).await, saved);
    // Nothing left to move: 409.
    let (status, body) = adopt(&t, ty, 1).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "composition.none", "{body}");
    // A version that does not exist is refused.
    let (status, _) = adopt(&t, ty, 9).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn declining_adopt_changes_nothing() {
    let t = setup().await;
    let ty = "lib_adopt_decline";
    three_pages(&t, ty).await;
    let saved = bodies(&t).await;
    let pieces = count(&t, "site_composition").await;
    let (_, cs) = adopt(&t, ty, 2).await;
    t.run("changeset.reject", json!({"id": cs["id"]})).await;
    assert_eq!(bodies(&t).await, saved);
    assert_eq!(count(&t, "site_composition").await, pieces);
}

#[tokio::test]
async fn a_detached_use_is_not_moved() {
    let t = setup().await;
    let ty = "lib_adopt_detached";
    let ids = three_pages(&t, ty).await;
    let detach = json!({"page_id": ids[0], "version": 1,
                        "ops": [{"op": "detach", "id": "pr1"}]});
    t.run("page.change", detach).await;
    let (_, uses) = t.get_auth(&format!("/v1/compositions/{ty}/uses")).await;
    let uses: Value = serde_json::from_str(&uses).unwrap();
    let pages: Vec<&str> = uses["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["page_id"].as_str().unwrap())
        .collect();
    assert_eq!(pages.len(), 2, "{uses}");
    assert!(!pages.contains(&ids[0].as_str()), "{uses}");
    let (_, cs) = adopt(&t, ty, 2).await;
    let changed: Vec<&str> = cs["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["page_id"].as_str().unwrap())
        .collect();
    assert!(!changed.contains(&ids[0].as_str()), "{cs}");
    assert_eq!(changed.len(), 2);
}

// --- page templates (part 5c-2, decision P16) --------------------------------

/// A page template as the editor saves it: the page tree of `docToNode`.
fn template(ty: &str, title: &str) -> Value {
    json!({
        "type": ty, "version": 1, "label": "الگو", "hint": "", "description": "",
        "region": "page_template",
        "schema": {"type": "object", "additionalProperties": false, "properties": {}},
        "variants": [{"id": "default", "label": "الگو", "body": {
            "id": "page", "type": "page", "props": {}, "children": [
                {"id": "section-1", "type": "section", "props": {}, "style": {"surface": "muted"},
                 "children": [{"id": "t1", "type": "text", "props": {"markdown": title}}]}
            ]}}],
        "slots": [],
        "fixtures": [{}]
    })
}

#[tokio::test]
async fn a_page_from_a_template_is_a_copy() {
    let t = setup().await;
    let ty = "lib_tpl_copy";
    t.save(template(ty, "متن الگو"), 0).await;
    // The editor's «صفحهٔ تازه از الگو»: the body as a new page's doc (nodeToDoc).
    let doc = json!({"sections": [{"id": "section-1", "band": "muted",
        "blocks": [{"id": "t1", "type": "text", "props": {"markdown": "متن الگو"}}]}]});
    t.page("from-template", doc).await;
    let before = t.html("/from-template").await;
    assert!(main_of(&before).contains("متن الگو"));
    t.save(template(ty, "الگوی تازه"), 1).await;
    assert_eq!(
        t.html("/from-template").await,
        before,
        "a copy never follows"
    );
    // A template is never placed in a section.
    let place = json!({"id": "x1", "type": ty, "version": 1, "props": {}});
    let page =
        json!({"slug": "nope", "title": "t", "published": true, "doc": section(vec![place])});
    assert!(
        t.try_run("page.create", json!({"data": page}))
            .await
            .is_err()
    );
}

/// A piece as the editor's «ذخیره به‌عنوان قطعه» makes it (`widgets/pieces.ts`
/// `toPiece`): the catalogue's own field schemas, bounded as `propSchema` does.
#[tokio::test]
async fn a_piece_saved_from_the_editor_is_accepted() {
    let t = setup().await;
    let field = |ty: &str, key: &str| {
        let def = karb_core::site::blocks::block_def(ty).unwrap();
        let mut s = def.schema["properties"][key].clone();
        if key.ends_with("_src") {
            s["pattern"] = json!("^(/|https://)");
        } else if s["x-widget"] != "markdown" && s.get("enum").is_none() {
            let max = s["maxLength"].as_u64().unwrap_or(2000).min(2000);
            s["maxLength"] = json!(max);
        }
        s
    };
    let ty = "lib_editor_made";
    let piece = json!({
        "type": ty, "version": 1, "label": "کادر من", "hint": "", "description": "",
        "region": "page",
        "schema": {"type": "object", "additionalProperties": false,
            "x-order": ["text", "image_src", "image_alt"],
            "properties": {"text": field("heading", "text"), "image_src": field("image", "image_src"),
                           "image_alt": field("image", "image_alt")}},
        "variants": [{"id": "default", "label": "کادر من", "body":
            {"id": "b1", "type": "box", "props": {}, "children": [
                {"id": "h1", "type": "heading", "props": {"text": "{{props.text}}", "level": 2}},
                {"id": "i1", "type": "image", "props": {"image_src": "{{props.image_src}}",
                                                         "image_alt": "{{props.image_alt}}"}},
                {"id": "x1", "type": "text", "props": {"markdown": "ثابت"}}]}}],
        "slots": [],
        "fixtures": [{"text": "تیتر", "image_src": "/static/samples/room.svg", "image_alt": "اتاق"}]
    });
    t.save(piece, 0).await;
    let place = json!({"id": "pm1", "type": ty, "version": 1,
        "props": {"text": "سلام", "image_src": "/static/samples/room.svg", "image_alt": "اتاق"}});
    t.page("made", section(vec![place])).await;
    in_order(
        main_of(&t.html("/made").await),
        &["سلام", "room.svg", "ثابت"],
    );
}

#[tokio::test]
async fn a_pack_piece_with_a_style_key_this_build_cannot_read_is_refused_by_name() {
    let t = bare().await;
    let mut bad = fixture("price_row", "lib_pack_key");
    bad["variants"][0]["body"]["children"][0]["style"] = json!({"gapp": "m"});
    let p = pack_with(vec![bad], vec![row("lib_pack_key", json!({"title": "x"}))]);
    let e = pack::apply(&t.state, &p, &PackVars::default(), false)
        .await
        .unwrap_err();
    let e = format!("{e:#}");
    assert!(
        e.contains("lib_pack_key")
            && e.contains("/variants/0/body/children/0/style/gapp")
            && e.contains("style.unknown"),
        "{e}"
    );
    assert_eq!(count(&t, "site_composition").await, 0);
}

#[tokio::test]
async fn composition_save_refuses_a_style_key_this_build_cannot_read() {
    let t = setup().await;
    let mut bad = fixture("price_row", "lib_save_key");
    bad["variants"][0]["body"]["children"][0]["style"] = json!({"gap": "m", "gapp": "m"});
    let e = t
        .try_run("composition.save", json!({"piece": bad, "base_version": 0}))
        .await
        .unwrap_err();
    let e = format!("{e:?}");
    assert!(
        e.contains("/data/variants/0/body/children/0/style") && e.contains("invalid"),
        "refused by the schema, at the style: {e}"
    );
    assert_eq!(count(&t, "site_composition").await, 0);
}
