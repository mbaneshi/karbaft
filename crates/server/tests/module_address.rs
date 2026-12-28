//! A module's own code behind an address ([`Address`]): what the server checks
//! before it runs, and how little of the request it is given.

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::Capabilities,
    config::Config,
    module::Module,
    sdk::{
        Address, AddressRequest, Answer, Autonomy, Command, CommandError, Ctx, Entity,
        ModuleBuilder, PageFuture, Read, Value, json,
    },
    site::SiteModule,
};
use karb_server::app::build_app_with;
use std::cell::Cell;
use tower::ServiceExt;

// Per thread, and a test runs on its own, so the tests cannot count each other.
thread_local! {
    /// The address code ran.
    static RUNS: Cell<usize> = const { Cell::new(0) };
    /// `probe.note`, the module's own command for people, ran.
    static NOTED: Cell<usize> = const { Cell::new(0) };
    /// `other.touch`, another module's visitor command, ran.
    static TOUCHED: Cell<usize> = const { Cell::new(0) };
}

fn count(of: &'static std::thread::LocalKey<Cell<usize>>) -> usize {
    of.with(Cell::get)
}

macro_rules! probe_command {
    ($type:ident, $name:literal, $permission:literal, $visitor:literal, $counter:ident) => {
        struct $type;

        #[async_trait::async_trait]
        impl Command for $type {
            const NAME: &'static str = $name;
            const DESCRIPTION: &'static str = "Counts that it ran.";
            const PERMISSION: &'static str = $permission;
            const AUTONOMY: Autonomy = Autonomy::Never;
            const VISITOR: bool = $visitor;
            type Input = Value;
            type Output = Value;

            async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
                $counter.set($counter.get() + 1);
                Ok(json!({}))
            }
        }
    };
}
probe_command!(Note, "probe.note", "probe:note", false, NOTED);
probe_command!(Touch, "other.touch", "other:touch", true, TOUCHED);

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Link {
    key: String,
    url: String,
}

impl Entity for Link {
    const TYPE: &'static str = "probe_link";
    const LABEL: &'static str = "پیوند";
    const LABEL_PLURAL: &'static str = "پیوندها";
    const TITLE_FIELD: &'static str = "key";
}

fn told(read: &mut Read, asked: AddressRequest) -> PageFuture<'_, Answer> {
    RUNS.set(RUNS.get() + 1);
    Box::pin(async move {
        let answer = match asked.params["what"].as_str() {
            "write" => {
                let tried = sqlx::query("DELETE FROM roles").execute(read.conn()).await;
                Answer::Json(json!({"refused": tried.err().map(|e| e.to_string())}))
            }
            "see" => Answer::See(asked.query["to"].clone()),
            "away" => Answer::Away(asked.query["to"].clone()),
            "file" => Answer::File {
                content_type: "text/plain; charset=utf-8",
                bytes: b"a file".to_vec(),
            },
            "refused" => Answer::Refused {
                data: json!({}),
                errors: [("name".to_owned(), "missing".to_owned())].into(),
            },
            "note" => Answer::Run {
                command: "probe.note",
                input: json!({}),
                then: Box::new(Answer::Json(json!({}))),
            },
            "touch" => Answer::Run {
                command: "other.touch",
                input: json!({}),
                then: Box::new(Answer::Json(json!({}))),
            },
            "run" => Answer::Run {
                command: "modules.set_enabled",
                input: json!({"module": "probe", "enabled": false}),
                then: Box::new(Answer::See("/plans".into())),
            },
            _ => Answer::Json(json!({
                "headers": asked.headers,
                "form": asked.form,
                "note_visit": asked.note_visit,
                "actor": asked.ctx.actor.username,
            })),
        };
        Ok(answer)
    })
}

struct Probe;

impl Module for Probe {
    fn manifest(&self) -> &'static str {
        "id = \"probe\"\nversion = \"0.1.0\"\nlabel = \"probe\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Link>();
        m.command(Note);
        m.templates(&[("probe/x.html", "<p>{{ errors.name }}</p>")]);
        m.public_page(Address::Person {
            path: "/probe/{what}",
            permission: "probe:read",
            form: true,
            headers: &[],
            template: "probe/x.html",
            away: Some(("probe_link", "key", "url")),
            answer: told,
        });
        m.public_page(Address::Visitor {
            path: "/probe/{what}",
            headers: &["if-none-match"],
            template: "probe/x.html",
            away: Some(("probe_link", "key", "url")),
            answer: told,
        });
    }
}

struct Other;

impl Module for Other {
    fn manifest(&self) -> &'static str {
        "id = \"other\"\nversion = \"0.1.0\"\nlabel = \"other\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.command(Touch);
    }
}

struct Site {
    app: Router,
    state: karb_server::app::AppState,
    _dir: tempfile::TempDir,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> =
        vec![Box::new(SiteModule), Box::new(Probe), Box::new(Other)];
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    Site {
        app,
        state,
        _dir: dir,
    }
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

impl Site {
    async fn get(&self, uri: &str) -> (StatusCode, HeaderMap, String) {
        send(&self.app, Request::get(uri).body(Body::empty()).unwrap()).await
    }

    async fn cookie(&self, name: &str, role: &str) -> String {
        let password = format!("{:x}{:x}", rand::random::<u64>(), rand::random::<u64>());
        create_user(&self.state.pool, name, &password, role)
            .await
            .unwrap();
        let body = json!({"username": name, "password": password}).to_string();
        let req = Request::post("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        let (_, headers, _) = send(&self.app, req).await;
        let cookie = headers[header::SET_COOKIE].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }
}

#[tokio::test]
async fn every_check_runs_before_the_modules_code() {
    let s = site().await;

    // A caller without the right never reaches the code.
    let (status, _, _) = s.get("/v1/probe/who").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    sqlx::query("INSERT INTO roles (id, name, perms) VALUES ('r-none', 'none', '[]')")
        .execute(&s.state.pool)
        .await
        .unwrap();
    let viewer = s.cookie("nobody", "none").await;
    let as_ = |uri: &str, cookie: &str| {
        let req = Request::get(uri).header(header::COOKIE, cookie);
        req.body(Body::empty()).unwrap()
    };
    let (status, _, _) = send(&s.app, as_("/v1/probe/who", &viewer)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(count(&RUNS), 0, "the code ran for them");
    let admin = s.cookie("boss", "admin").await;
    let (status, headers, body) = send(&s.app, as_("/v1/probe/who", &admin)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    let told: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(told["actor"], "boss");

    // Only a declared header is handed over; the cookie and the rest are not.
    let req = Request::get("/probe/who")
        .header(header::IF_NONE_MATCH, "\"v1\"")
        .header(header::COOKIE, "karb_session=secret")
        .header("x-undeclared", "1")
        .body(Body::empty())
        .unwrap();
    let (_, _, body) = send(&s.app, req).await;
    let told: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(told["headers"], json!({"if-none-match": "\"v1\""}));
    assert_eq!(told["note_visit"], true);

    // A preview fetcher leaves nothing behind.
    let req = Request::get("/probe/who")
        .header(header::USER_AGENT, "TelegramBot")
        .body(Body::empty())
        .unwrap();
    let (_, _, body) = send(&s.app, req).await;
    assert!(body.contains("\"note_visit\":false"), "{body}");

    // A visitor's address takes no form.
    let req = Request::post("/probe/who").body(Body::empty()).unwrap();
    let (status, _, _) = send(&s.app, req).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    // A person's followed link runs no command.
    let (status, _, _) = send(&s.app, as_("/v1/probe/run", &admin)).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    // A form of this site is read; one from elsewhere is refused before the code.
    let form = |site: &str| {
        Request::post("/v1/probe/who")
            .header(header::COOKIE, &admin)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("sec-fetch-site", site)
            .body(Body::from("a=1"))
            .unwrap()
    };
    let (_, _, body) = send(&s.app, form("same-origin")).await;
    assert!(body.contains("[\"a\",\"1\"]"), "{body}");
    let before = count(&RUNS);
    let (status, _, _) = send(&s.app, form("cross-site")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(count(&RUNS), before);

    // The typed answers, and where they may not send anybody.
    let (status, h, _) = s.get("/probe/see?to=/plans").await;
    assert_eq!(
        (status, &h[header::LOCATION]),
        (StatusCode::SEE_OTHER, &"/plans".parse().unwrap())
    );
    // Away leads where a stored record says; the query only picks the record.
    let kept = json!({"data": {"key": "k1", "url": "https://sample.example/x"}});
    let req = Request::post("/v1/entities/probe_link")
        .header(header::COOKIE, &admin)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(kept.to_string()))
        .unwrap();
    let (status, _, body) = send(&s.app, req).await;
    assert!(status.is_success(), "{body}");
    let (status, h, _) = s.get("/probe/away?to=k1").await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(h[header::LOCATION], "https://sample.example/x");
    // An address taken from the query is only a key that finds nothing.
    for taken in ["away?to=https://else.example", "away?to=javascript:1"] {
        let (status, h, _) = s.get(&format!("/probe/{taken}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{taken}");
        assert!(!h.contains_key(header::LOCATION), "{taken}");
    }
    for bad in [
        "see?to=//else.example",
        "see?to=https://else.example",
        "run",
    ] {
        let (status, h, _) = s.get(&format!("/probe/{bad}")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{bad}");
        assert!(!h.contains_key(header::LOCATION), "{bad}");
    }
    assert!(
        s.state.modules.is_enabled("probe"),
        "another module's command ran"
    );
    let (_, h, body) = s.get("/probe/file").await;
    assert_eq!(
        (h["x-content-type-options"].to_str().unwrap(), body.as_str()),
        ("nosniff", "a file")
    );
    let (status, _, body) = s.get("/probe/refused").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("<p>missing</p>"), "{body}");
}

impl Site {
    async fn get_as(&self, uri: &str, cookie: &str) -> (StatusCode, HeaderMap, String) {
        let req = Request::get(uri).header(header::COOKIE, cookie);
        send(&self.app, req.body(Body::empty()).unwrap()).await
    }

    /// Posts an empty form from the site itself.
    async fn post(&self, uri: &str, cookie: Option<&str>) -> StatusCode {
        let mut req = Request::post(uri)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("sec-fetch-site", "same-origin");
        if let Some(cookie) = cookie {
            req = req.header(header::COOKIE, cookie);
        }
        send(&self.app, req.body(Body::empty()).unwrap()).await.0
    }
}

#[tokio::test]
async fn a_switched_off_module_has_no_address() {
    let s = site().await;
    let admin = s.cookie("boss", "admin").await;
    assert_eq!(s.get("/probe/who").await.0, StatusCode::OK);
    assert_eq!(s.get_as("/v1/probe/who", &admin).await.0, StatusCode::OK);
    let off = json!({"module": "probe", "enabled": false}).to_string();
    let req = Request::post("/v1/commands/modules.set_enabled")
        .header(header::COOKIE, &admin)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(off))
        .unwrap();
    let (status, _, body) = send(&s.app, req).await;
    assert!(status.is_success(), "{body}");
    let ran = count(&RUNS);
    assert_eq!(s.get("/probe/who").await.0, StatusCode::NOT_FOUND);
    let person = s.get_as("/v1/probe/who", &admin).await.0;
    assert_eq!(person, StatusCode::NOT_FOUND);
    assert_eq!(count(&RUNS), ran);
}

#[tokio::test]
async fn a_page_for_signed_in_people_refuses_a_visitor() {
    let s = site().await;
    assert_eq!(s.get("/v1/probe/who").await.0, StatusCode::UNAUTHORIZED);
    let posted = s.post("/v1/probe/who", None).await;
    assert_eq!(posted, StatusCode::UNAUTHORIZED);
    assert_eq!(count(&RUNS), 0, "the code ran for a visitor");
}

#[tokio::test]
async fn following_a_link_never_runs_the_modules_own_command() {
    let s = site().await;
    let admin = s.cookie("boss", "admin").await;
    let followed = s.get_as("/v1/probe/note", &admin).await.0;
    assert_eq!(followed, StatusCode::INTERNAL_SERVER_ERROR);
    let visitor = s.get("/probe/note").await.0;
    assert_eq!(visitor, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(count(&NOTED), 0);
    // The same command does run from a sent form.
    let sent = s.post("/v1/probe/note", Some(&admin)).await;
    assert_eq!(sent, StatusCode::OK);
    assert_eq!(count(&NOTED), 1);
}

#[tokio::test]
async fn a_visitor_cannot_run_another_modules_command() {
    let s = site().await;
    // It is a command a visitor may run, so only whose it is stops it here.
    assert!(s.state.commands.visitor_permission("other.touch").is_some());
    let linked = s.get("/probe/touch").await.0;
    assert_eq!(linked, StatusCode::INTERNAL_SERVER_ERROR);
    let sent = s.post("/probe/touch", None).await;
    assert_eq!(sent, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(count(&TOUCHED), 0);
}

#[tokio::test]
async fn away_goes_to_https_only() {
    let s = site().await;
    let admin = s.cookie("boss", "admin").await;
    for (key, url, want) in [
        ("a", "https://sample.example/x", StatusCode::FOUND),
        (
            "b",
            "http://sample.example/x",
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
        ("c", "//sample.example/x", StatusCode::INTERNAL_SERVER_ERROR),
        ("d", "javascript:1", StatusCode::INTERNAL_SERVER_ERROR),
        ("e", "", StatusCode::INTERNAL_SERVER_ERROR),
    ] {
        let kept = json!({"data": {"key": key, "url": url}});
        let req = Request::post("/v1/entities/probe_link")
            .header(header::COOKIE, &admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(kept.to_string()))
            .unwrap();
        let (status, _, body) = send(&s.app, req).await;
        assert!(status.is_success(), "{body}");
        let (status, h, _) = s.get(&format!("/probe/away?to={key}")).await;
        assert_eq!(status, want, "{url:?}");
        assert_eq!(h.contains_key(header::LOCATION), key == "a", "{url:?}");
    }
}

#[tokio::test]
async fn see_refuses_control_characters() {
    let s = site().await;
    for at in ["/%09/else.example", "/a%0Ab", "/a%0Db", "/a%00b", "/a%7Fb"] {
        let (status, h, _) = s.get(&format!("/probe/see?to={at}")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{at}");
        assert!(!h.contains_key(header::LOCATION), "{at}");
    }
}

#[tokio::test]
async fn the_public_sample_notes_no_visit() {
    let s = site().await;
    let admin = s.cookie("boss", "admin").await;
    let (_, _, body) = s.get("/probe/who").await;
    assert!(body.contains("\"note_visit\":true"), "{body}");
    let (_, _, body) = s.get_as("/v1/settings/public_sample", &admin).await;
    let version = serde_json::from_str::<Value>(&body).unwrap()["version"].clone();
    let on = json!({"value": {"forms_closed": true}, "version": version});
    let req = Request::put("/v1/settings/public_sample")
        .header(header::COOKIE, &admin)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(on.to_string()))
        .unwrap();
    let (status, _, body) = send(&s.app, req).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, _, body) = s.get("/probe/who").await;
    assert!(body.contains("\"note_visit\":false"), "{body}");
}

#[tokio::test]
async fn the_modules_code_can_only_read() {
    let s = site().await;
    let (status, _, body) = s.get("/probe/write").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("readonly database"), "{body}");
}

/// The checks stand in one file, so nothing else may mount an address.
#[test]
fn only_the_addresses_file_mounts_an_address() {
    fn walk(dir: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else if std::fs::read_to_string(&path)
                .unwrap()
                .contains(".addresses()")
            {
                found.push(path.file_name().unwrap().to_string_lossy().into_owned());
            }
        }
    }
    let mut found = Vec::new();
    walk(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    assert_eq!(found, ["addresses.rs"]);
}
