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
    sdk::{Address, AddressRequest, Answer, Entity, ModuleBuilder, PageFuture, Read, Value, json},
    site::SiteModule,
};
use karb_server::app::build_app_with;
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

static RUNS: AtomicUsize = AtomicUsize::new(0);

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

fn told(_: &mut Read, asked: AddressRequest) -> PageFuture<'_, Answer> {
    RUNS.fetch_add(1, Ordering::SeqCst);
    Box::pin(async move {
        let answer = match asked.params["what"].as_str() {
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

struct Site {
    app: Router,
    state: karb_server::app::AppState,
    _dir: tempfile::TempDir,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Probe)];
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

/// One test: the count of runs is shared by the process.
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
    assert_eq!(RUNS.load(Ordering::SeqCst), 0, "the code ran for them");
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
    let before = RUNS.load(Ordering::SeqCst);
    let (status, _, _) = send(&s.app, form("cross-site")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(RUNS.load(Ordering::SeqCst), before);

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
