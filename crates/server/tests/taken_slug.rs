//! A stored page's address is checked by `Page::check`, not by the document
//! check (`karb_tree::page::check_doc`). Every way to store a page must still
//! refuse a taken address with `slug` on `/slug`.

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_server::app::{AppState, build_app};
use karb_server::pack::{self, PackVars};
use karb_site::changeset::Op;
use serde_json::{Value, json};
use tower::ServiceExt;

/// Reserved by the public router.
const TAKEN: &str = "admin";

struct Site {
    app: Router,
    state: AppState,
    owner: Ctx,
    cookie: String,
    _dir: tempfile::TempDir,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    // Made at run time: a password is never written in a test.
    let password = dir.path().display().to_string();
    let user = create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let body = json!({"username": "owner", "password": password});
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    let owner = Ctx::system(Actor {
        sub: user.sub,
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    Site {
        app,
        state,
        owner,
        cookie,
        _dir: dir,
    }
}

fn page(slug: &str) -> Value {
    json!({"slug": slug, "title": "x", "published": true, "doc": {"sections": []}})
}

async fn run(t: &Site, name: &str, input: Value) -> Value {
    let req = Request::post(format!("/v1/commands/{name}"))
        .header(header::COOKIE, &t.cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(input.to_string()))
        .unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

fn answered_slug(out: Value) {
    assert_eq!(out["error_codes"]["/data/slug"], "slug", "{out}");
}

fn refused_on_slug(e: CommandError) {
    match e {
        CommandError::Invalid(fields) => {
            let codes: Vec<_> = fields.codes.iter().collect();
            assert!(
                codes
                    .iter()
                    .any(|(at, code)| at.ends_with("/slug") && code.as_str() == "slug"),
                "{codes:?}"
            );
        }
        CommandError::ChangesetOp { source, .. } => refused_on_slug(*source),
        other => panic!("{other:?}"),
    }
}

async fn slugs(state: &AppState) -> Vec<String> {
    sqlx::query_scalar("SELECT json_extract(data, '$.slug') FROM site_page ORDER BY 1")
        .fetch_all(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_dashboard_create_and_update_refuse_it() {
    let t = site().await;
    answered_slug(run(&t, "page.create", json!({"data": page(TAKEN)})).await);

    let made = run(&t, "page.create", json!({"data": page("one")})).await;
    let moved = json!({"id": made["id"], "version": 1, "data": page(TAKEN)});
    answered_slug(run(&t, "page.update", moved).await);
    assert_eq!(slugs(&t.state).await, ["one"]);
}

/// Restoring a version is an update with that version's data: a version that
/// holds a taken address is refused like any other update.
#[tokio::test]
async fn restoring_a_version_that_holds_a_taken_address_is_refused() {
    let t = site().await;
    let made = run(&t, "page.create", json!({"data": page("one")})).await;
    let next = json!({"id": made["id"], "version": 1, "data": page("two")});
    run(&t, "page.update", next).await;
    let back = json!({"id": made["id"], "version": 2, "data": page(TAKEN)});
    answered_slug(run(&t, "page.update", back).await);
    assert_eq!(slugs(&t.state).await, ["two"]);
}

#[tokio::test]
async fn a_changeset_refuses_it() {
    let t = site().await;
    let (state, owner) = (&t.state, &t.owner);
    let agent = Ctx::system(Actor {
        sub: format!("agent:{}", owner.actor.sub),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    let op = Op {
        command: "page.create".into(),
        input: json!({"data": page(TAKEN)}),
    };
    match state.changesets.propose(&agent, "x", vec![op], None).await {
        Err(e) => refused_on_slug(e),
        Ok(id) => panic!("changeset {id} was proposed with a taken address"),
    }
    assert!(slugs(state).await.is_empty());
}

#[tokio::test]
async fn a_pack_refuses_it() {
    // The whole site is kept: its folder holds the database.
    let t = site().await;
    let state = &t.state;
    let mut p = pack::by_name("professional").unwrap().unwrap();
    p.posts.clear();
    p.plans.clear();
    p.modules = None;
    p.pages = vec![serde_json::from_value(page(TAKEN)).unwrap()];
    let e = pack::apply(state, &p, &PackVars::default(), false)
        .await
        .unwrap_err();
    let e = format!("{e:#}");
    assert!(e.contains("/slug"), "{e}");
    assert!(slugs(state).await.is_empty());
}

/// The steps of a booking stand under `/b/…`, and nothing at `/b`: an owner's
/// page may have that name, as before those steps were a module's.
#[tokio::test]
async fn a_word_that_only_starts_a_step_is_free() {
    let s = site().await;
    let page = json!({"slug": "b", "title": "t", "published": true, "doc": {"sections": []}});
    let made = s
        .state
        .commands
        .run(&s.owner, "page.create", json!({"data": page}));
    made.await.unwrap();
    let res = s
        .app
        .clone()
        .oneshot(Request::get("/b").body(Body::empty()).unwrap());
    assert_eq!(res.await.unwrap().status(), 200);
}
