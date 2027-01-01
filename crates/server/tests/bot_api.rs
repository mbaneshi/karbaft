//! The chat link over HTTP: link codes, redeem, the bearer-token chat turn,
//! link management and the invocation listing. All against `FakeAi`.

mod bot_common;

use axum::http::StatusCode;
use bot_common::*;
use karb_core::auth::create_user;
use serde_json::{Value, json};

#[tokio::test]
async fn bot_flow_link_chat_and_review() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let code = issue(&t, &t.admin).await;
    // `<prefix>-<6 digits>`; the prefix comes from base_url (127.0.0.1).
    let (prefix, digits) = code.split_once('-').unwrap();
    assert_eq!(prefix, "127");
    assert!(digits.len() == 6 && digits.chars().all(|c| c.is_ascii_digit()));

    let (status, body) = redeem(&t, &code, "ext:42").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_owned();
    let link_id = body["link_id"].as_str().unwrap().to_owned();
    assert!(body["expires_at"].is_string());
    // Single use.
    let (status, body) = redeem(&t, &code, "ext:42").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "bot.invalid_code");

    script_set_block(&t);
    let (status, body) = chat(
        &t,
        &token,
        json!({"text": "تیتر را عوض کن", "turn_ref": "ext:1001"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reply"], "تیتر را عوض کردم.");
    let changeset_id = body["changeset_id"].as_str().unwrap().to_owned();
    let conversation_id = body["conversation_id"].as_str().unwrap().to_owned();
    assert_eq!(body["review_url"], "http://127.0.0.1/admin/agent");

    let view = t
        .state
        .changesets
        .get(&changeset_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(view.status, "proposed");
    assert!(view.proposed_by.starts_with("agent:"));
    // The bot token cannot approve its own proposal.
    let (status, _) = send(
        &t.app,
        "POST",
        &format!("/v1/changesets/{changeset_id}/approve"),
        Call {
            bearer: Some(&token),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        t.state
            .changesets
            .get(&changeset_id)
            .await
            .unwrap()
            .unwrap()
            .status,
        "proposed"
    );

    // Replay of the same turn_ref: the stored outcome, no model call.
    let calls = model_calls(&t);
    let (status, again) = chat(
        &t,
        &token,
        json!({"text": "تیتر را عوض کن", "turn_ref": "ext:1001"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["reply"], "تیتر را عوض کردم.");
    assert_eq!(again["changeset_id"], changeset_id.as_str());
    assert_eq!(model_calls(&t), calls);

    // A follow-up in the same conversation without a changeset.
    let (status, body) = chat(
        &t,
        &token,
        json!({"conversation_id": conversation_id, "text": "ممنون", "turn_ref": "ext:1002"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["conversation_id"], conversation_id.as_str());
    assert_eq!(body["changeset_id"], Value::Null);
    assert_eq!(body["review_url"], Value::Null);

    // Input validation, same as /agent/chat, plus turn_ref.
    for (input, pointer) in [
        (json!({"text": "", "turn_ref": "a"}), "/text"),
        (json!({"text": "ب".repeat(2001), "turn_ref": "a"}), "/text"),
        (json!({"text": "سلام", "turn_ref": ""}), "/turn_ref"),
        (json!({"text": "سلام", "turn_ref": "a b"}), "/turn_ref"),
        (json!({"text": "سلام", "turn_ref": "a/b"}), "/turn_ref"),
        (
            json!({"text": "سلام", "turn_ref": "a".repeat(65)}),
            "/turn_ref",
        ),
    ] {
        let (status, body) = chat(&t, &token, input).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert!(body["errors"].get(pointer).is_some(), "{body}");
    }
    let (status, _) = chat(&t, &token, json!({"text": "سلام"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = chat(
        &t,
        &token,
        json!({"text": "سلام", "turn_ref": "A-z_0:9".to_owned() + &"x".repeat(57)}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // The owner sees the link; the event log has the link id only.
    let (status, body) = send(
        &t.app,
        "GET",
        "/v1/bot/links",
        Call {
            cookie: Some(&t.admin),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["links"][0]["id"], link_id.as_str());
    assert_eq!(body["links"][0]["external_ref"], "ext:42");
    assert!(body["links"][0]["last_used_at"].is_string());
    assert!(!body.to_string().contains(&token));
    let events: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT event, after FROM event_log WHERE event = 'user.chat_linked'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(
        events,
        vec![(
            "user.chat_linked".to_owned(),
            Some(json!({"link_id": link_id}).to_string())
        )]
    );
}

#[tokio::test]
async fn link_codes_need_agent_chat_and_links_are_per_user() {
    let t = setup().await;
    let (status, _) = send(&t.app, "POST", "/v1/bot/link-codes", Call::default()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-reader', 'reader', '[\"page:read\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    create_user(&t.state.pool, "reader", "pw-123456", "reader")
        .await
        .unwrap();
    let reader = login(&t.app, "reader").await;
    let (status, body) = send(
        &t.app,
        "POST",
        "/v1/bot/link-codes",
        Call {
            cookie: Some(&reader),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (_, link_id) = link(&t, "ext:1").await;
    // Another user neither sees nor revokes it.
    let (status, body) = send(
        &t.app,
        "GET",
        "/v1/bot/links",
        Call {
            cookie: Some(&reader),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["links"], json!([]));
    let (status, body) = send(
        &t.app,
        "DELETE",
        &format!("/v1/bot/links/{link_id}"),
        Call {
            cookie: Some(&reader),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "bot.link_not_found");
    let (status, _) = send(&t.app, "GET", "/v1/bot/links", Call::default()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn chat_needs_agent_chat_on_the_linked_user() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let (token, _) = link(&t, "ext:1").await;
    // Permissions are read on every call: take agent:chat away.
    sqlx::query("UPDATE roles SET perms = '[\"page:read\"]' WHERE name = 'admin'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let (status, body) = chat(&t, &token, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(model_calls(&t), 0);
}

/// Every `/v1` route and method, read from the route-group registry
/// (`api/mod.rs` `GROUPS`) and each group's `routes()` source, so a new
/// route is swept without editing this test. Path parameters become `x`.
fn v1_routes() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let registry = std::fs::read_to_string(root.join("api/mod.rs")).unwrap();
    let groups = registry
        .split("const GROUPS")
        .nth(1)
        .unwrap()
        .split("];")
        .next()
        .unwrap();
    let mut out = Vec::new();
    let mut group_count = 0;
    for entry in groups.split(',').map(str::trim) {
        let Some(path) = entry
            .strip_suffix("routes")
            .map(|p| p.trim_end_matches(':'))
        else {
            continue;
        };
        // `auth::routes` → api/auth.rs, `crate::pay::api_routes` → pay.rs.
        let (file, func) = match path.strip_prefix("crate::") {
            Some(rest) => {
                let (module, prefix) = rest.split_once("::").unwrap();
                (root.join(format!("{module}.rs")), format!("{prefix}routes"))
            }
            None => {
                let module = path.split("::").next().unwrap();
                let module = module.rsplit(char::is_whitespace).next().unwrap();
                (root.join(format!("api/{module}.rs")), "routes".to_owned())
            }
        };
        // The MCP door and the keyed API (#459) are routed only in a build
        // with their feature.
        if (file.ends_with("api/mcp.rs") || file.ends_with("api/keyed.rs"))
            && !cfg!(feature = "mcp")
        {
            continue;
        }
        group_count += 1;
        let src = std::fs::read_to_string(&file).unwrap();
        let body = src
            .split(&format!("fn {func}() -> Router<AppState> {{"))
            .nth(1)
            .unwrap_or_else(|| panic!("{func} in {}", file.display()))
            .split("\n}\n")
            .next()
            .unwrap();
        // Only plain `.route(..)` calls are parsed: anything that adds
        // routes another way would escape the sweep.
        for hidden in [
            ".merge(",
            ".nest(",
            "route_service",
            "nest_service",
            "fallback",
        ] {
            assert!(!body.contains(hidden), "{hidden} in {}", file.display());
        }
        let before = out.len();
        for call in body.split(".route(").skip(1) {
            let methods_before = out.len();
            let path = call.split('"').nth(1).unwrap();
            let rest = &call[call.find(path).unwrap() + path.len()..];
            // The method router runs to the `.route(` split or the body end.
            let path: String = path
                .split('/')
                .map(|seg| if seg.starts_with('{') { "x" } else { seg })
                .collect::<Vec<_>>()
                .join("/");
            for m in ["get", "post", "put", "delete", "patch"] {
                let mut from = 0;
                while let Some(i) = rest[from..].find(&format!("{m}(")) {
                    let at = from + i;
                    let prev = rest[..at].chars().last().unwrap_or(' ');
                    if !(prev.is_alphanumeric() || prev == '_') {
                        out.push((m.to_uppercase(), format!("/v1{path}")));
                    }
                    from = at + m.len();
                }
            }
            assert!(
                out.len() > methods_before,
                "no method parsed for {path} in {}",
                file.display()
            );
        }
        assert!(out.len() > before, "no routes parsed in {}", file.display());
    }
    assert!(group_count >= 19, "{group_count} groups");
    out.sort();
    out.dedup();
    out
}

/// Only two files read the `Authorization` header anywhere in the server:
/// `api/bot.rs` for the chat link token, and `api/mcp.rs` for the access
/// keys of the MCP door (#459). Each looks its token up in its own table,
/// so neither accepts the other's (`bot_token_works_only_on_chat` here,
/// `a_key_opens_the_door_and_nothing_else` in `mcp_door.rs`).
#[test]
fn only_the_bot_routes_read_authorization() {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    walk(&root, &mut files);
    assert!(files.len() > 20);
    let mut readers: Vec<String> = files
        .iter()
        .filter(|f| {
            let src = std::fs::read_to_string(f).unwrap().to_ascii_lowercase();
            src.contains("header::authorization") || src.contains("\"authorization\"")
        })
        .map(|f| f.strip_prefix(&root).unwrap().display().to_string())
        .collect();
    readers.sort();
    assert_eq!(readers, ["addresses.rs", "api/bot.rs"]);
    // A module's address may read a header: which of the modules read this one.
    let modules = root.join("../../modules");
    let mut files = Vec::new();
    walk(&modules, &mut files);
    let mut readers: Vec<String> = files
        .iter()
        .filter(|f| {
            let src = std::fs::read_to_string(f).unwrap().to_ascii_lowercase();
            src.contains("header::authorization") || src.contains("\"authorization\"")
        })
        .map(|f| f.strip_prefix(&modules).unwrap().display().to_string())
        .collect();
    readers.sort();
    assert_eq!(readers, ["mcp/src/door.rs", "mcp/src/http.rs"]);
}

/// Routes that answer the same with or without a session. A bot token must
/// make no difference on them either.
const PUBLIC: &[(&str, &str)] = &[
    // What the sign-in screen may offer, asked before sign-in: whether the
    // site can send a code. Nothing about any account.
    ("GET", "/v1/auth/methods"),
    // Phone-code sign-in (#192): the code is the credential, like a password.
    ("POST", "/v1/auth/code"),
    ("POST", "/v1/auth/code/verify"),
    ("POST", "/v1/auth/login"),
    ("POST", "/v1/auth/logout"),
    // The one-time owner setup link (#201): the token in the body is the
    // credential, like a password on login.
    ("POST", "/v1/auth/setup"),
    ("POST", "/v1/bot/links/redeem"),
    // The check-in of a host agent is not here: it is the fleet module's
    // address, only on a control room, for a machine that signs its body
    // (`fleet_checkin` asks it without a signature).
];

#[tokio::test]
async fn bot_token_works_only_on_chat() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let (token, _) = link(&t, "ext:1").await;
    let mut routes = v1_routes();
    // A module's addresses under `/v1/` are routes of the API too.
    // A customer's side of the files is none: the host leads a customer there,
    // and nobody reaches it from outside.
    let mut inner = Vec::new();
    for (_, at) in t.state.modules.addresses() {
        if let Some(rest) = at.path.strip_prefix("/v1/") {
            let method = format!("{:?}", at.method).to_ascii_uppercase();
            let routes = match at.path.starts_with(karb_files::OWN) {
                true => &mut inner,
                false => &mut routes,
            };
            let parts = rest.split('/').map(|p| match p.starts_with('{') {
                true => "x",
                false => p,
            });
            let uri = format!("/v1/{}", parts.collect::<Vec<_>>().join("/"));
            routes.push((method, uri));
        }
    }
    assert!(routes.len() > 60, "{routes:?}");
    assert_eq!(inner.len(), 5, "{inner:?}");
    for (method, uri) in &inner {
        for bearer in [None, Some(token.as_str())] {
            let call = Call {
                bearer,
                ..Call::default()
            };
            let (status, body) = send_raw(&t.app, method, uri, call).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}");
            assert!(body.is_empty(), "{method} {uri}: {body:?}");
        }
    }
    assert!(routes.contains(&("POST".into(), "/v1/bot/chat".into())));
    assert!(routes.contains(&("GET".into(), "/v1/ai/invocations".into())));
    let mut public = Vec::new();
    for (method, uri) in &routes {
        if method == "POST" && uri == "/v1/bot/chat" {
            continue;
        }
        let body = (method != "GET" && method != "DELETE").then(|| json!({}));
        let (anon, anon_body) = send_raw(
            &t.app,
            method,
            uri,
            Call {
                body: body.clone(),
                ..Call::default()
            },
        )
        .await;
        // The parse found a real route: the router knows it.
        assert_ne!(anon, StatusCode::METHOD_NOT_ALLOWED, "{method} {uri}");
        assert!(
            !(anon == StatusCode::NOT_FOUND && anon_body.is_empty()),
            "{method} {uri} is not routed"
        );
        let (with_token, token_body) = send_raw(
            &t.app,
            method,
            uri,
            Call {
                bearer: Some(&token),
                body,
                ..Call::default()
            },
        )
        .await;
        assert_eq!(with_token, anon, "{method} {uri}: {token_body}");
        if anon != StatusCode::UNAUTHORIZED {
            public.push((method.as_str(), uri.as_str()));
        }
    }
    assert_eq!(public, PUBLIC, "routes that do not require a session");
    #[cfg(feature = "mcp")]
    a_bot_token_is_no_key(&token).await;

    // The chat route takes the bearer token only, never a session cookie.
    let (status, _) = send(
        &t.app,
        "POST",
        "/v1/bot/chat",
        Call {
            cookie: Some(&t.admin),
            body: Some(json!({"text": "سلام", "turn_ref": "r1"})),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    for bad in ["Bearer", "Bearer ", "Basic abc", token.as_str()] {
        let (status, body) = send_raw(
            &t.app,
            "POST",
            "/v1/bot/chat",
            Call {
                headers: vec![("authorization", bad)],
                body: Some(json!({"text": "سلام", "turn_ref": "r1"})),
                ..Call::default()
            },
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{bad}");
        assert!(!body.contains(&token));
    }
    assert_eq!(model_calls(&t), 0);
    let (status, _) = chat(&t, &token, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn no_origin_header_passes_same_origin_guard() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let code = issue(&t, &t.admin).await;
    // Server to server: neither Origin nor Sec-Fetch-Site.
    let (status, body) = redeem(&t, &code, "ext:1").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_owned();
    let (status, body) = chat(&t, &token, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The guard itself is unchanged: a cross-site browser request is refused.
    let (status, body) = send(
        &t.app,
        "POST",
        "/v1/bot/chat",
        Call {
            bearer: Some(&token),
            headers: vec![("sec-fetch-site", "cross-site")],
            body: Some(json!({"text": "سلام", "turn_ref": "r2"})),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["code"], "request.cross_origin");
    let (status, _) = send(
        &t.app,
        "POST",
        "/v1/bot/links/redeem",
        Call {
            headers: vec![("origin", "https://evil.example")],
            body: Some(json!({"code": "x", "external_ref": "y"})),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn wallet_required_when_no_wallet_row() {
    let t = setup().await;
    let (token, _) = link(&t, "ext:1").await;
    let (status, body) = chat(&t, &token, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "wallet_required");
    assert_eq!(model_calls(&t), 0);
}

#[tokio::test]
async fn chat_allowed_when_require_wallet_false() {
    let t = setup_with(|c| c.bot.require_wallet = false).await;
    let (token, _) = link(&t, "ext:1").await;
    let (status, body) = chat(&t, &token, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reply"], "باشه.");
    assert_eq!(model_calls(&t), 1);
}

#[tokio::test]
async fn configured_site_prefix_is_used() {
    let t = setup_with(|c| c.bot.site_prefix = Some("Shop7".into())).await;
    let code = issue(&t, &t.admin).await;
    assert!(code.starts_with("Shop7-"), "{code}");
}

#[tokio::test]
async fn two_sites_isolation() {
    let a = setup().await;
    let b = setup().await;
    fund(&a.state, 10_000_000).await;
    fund(&b.state, 10_000_000).await;
    let (token_a, _) = link(&a, "ext:1").await;
    let (token_b, _) = link(&b, "ext:1").await;
    let (status, body) = chat(&a, &token_a, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let conversation_a = body["conversation_id"].as_str().unwrap().to_owned();

    // A's token on B.
    let (status, _) = chat(&b, &token_a, json!({"text": "سلام", "turn_ref": "r2"})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // A's conversation on B, with B's own token.
    let (status, body) = chat(
        &b,
        &token_b,
        json!({"conversation_id": conversation_a, "text": "ادامه", "turn_ref": "r3"}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["code"], "agent.conversation_not_found");
    assert_eq!(model_calls(&b), 0);
    // A's code on B.
    let code_a = issue(&a, &a.admin).await;
    let (status, _) = redeem(&b, &code_a, "ext:9").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn redeem_misses_are_rate_limited() {
    let t = setup().await;
    let code = issue(&t, &t.admin).await;
    for _ in 0..5 {
        let (status, body) = redeem(&t, "127-000000", "ext:a").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_eq!(body["code"], "bot.invalid_code");
    }
    // The sixth try for this ref is refused before the code is looked at:
    // even the right code is not burned.
    let (status, body) = redeem(&t, &code, "ext:a").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["code"], "rate_limited");
    let (status, body) = redeem(&t, &code, "ext:b").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Successes are not counted; 15 more misses reach the site's 20.
    for i in 0..15 {
        let (status, _) = redeem(&t, "127-000000", &format!("ext:c{}", i % 4)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "miss {i}");
    }
    let code = issue(&t, &t.admin).await;
    let (status, _) = redeem(&t, &code, "ext:fresh").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);

    // A malformed external_ref is a validation error, not a miss.
    let t = setup().await;
    for bad in ["", "   ", &"r".repeat(129)] {
        let (status, body) = redeem(&t, "127-000000", bad).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert!(body["errors"].get("/external_ref").is_some(), "{body}");
    }
}

#[tokio::test]
async fn revoked_link_gets_401_and_no_model_call() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let (token, link_id) = link(&t, "ext:1").await;
    let (status, _) = send(
        &t.app,
        "DELETE",
        &format!("/v1/bot/links/{link_id}"),
        Call {
            cookie: Some(&t.admin),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = chat(&t, &token, json!({"text": "سلام", "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "auth.unauthenticated");
    assert_eq!(model_calls(&t), 0);
    let held: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM wallet_hold")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(held, 0);
    let events: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT event, after FROM event_log WHERE event = 'user.chat_unlinked'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(
        events,
        vec![(
            "user.chat_unlinked".to_owned(),
            Some(json!({"link_id": link_id}).to_string())
        )]
    );
    let (status, _) = send(
        &t.app,
        "DELETE",
        &format!("/v1/bot/links/{link_id}"),
        Call {
            cookie: Some(&t.admin),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn invocations_endpoint_requires_wallet_read_and_returns_no_content() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let (token, _) = link(&t, "ext:1").await;
    let prompt = "SECRETWORD 09121234567";
    let (status, body) = chat(&t, &token, json!({"text": prompt, "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let conversation = body["conversation_id"].as_str().unwrap().to_owned();

    let (status, _) = send(&t.app, "GET", "/v1/ai/invocations", Call::default()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES ('r-editor', 'editor', '[\"page:*\"]')",
    )
    .execute(&t.state.pool)
    .await
    .unwrap();
    create_user(&t.state.pool, "editor", "pw-123456", "editor")
        .await
        .unwrap();
    let editor = login(&t.app, "editor").await;
    let (status, _) = send(
        &t.app,
        "GET",
        "/v1/ai/invocations",
        Call {
            cookie: Some(&editor),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let get = |uri: String| {
        let app = t.app.clone();
        let admin = t.admin.clone();
        async move {
            send_raw(
                &app,
                "GET",
                &uri,
                Call {
                    cookie: Some(&admin),
                    ..Call::default()
                },
            )
            .await
        }
    };
    let (status, text) = get("/v1/ai/invocations".into()).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(!text.contains("SECRETWORD") && !text.contains("09121234567"));
    assert!(!text.contains("باشه"));
    let body: Value = serde_json::from_str(&text).unwrap();
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{body}");
    assert_eq!(items[0]["status"], "ok");
    assert_eq!(items[0]["conversation_id"], conversation.as_str());
    assert!(items[0]["id"].is_i64() && items[0]["at"].is_string());

    let (_, text) = get("/v1/ai/invocations?status=error".into()).await;
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap()["items"],
        json!([])
    );
    let (_, text) = get(format!(
        "/v1/ai/invocations?conversation_id={conversation}&limit=5"
    ))
    .await;
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap()["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let (_, text) = get("/v1/ai/invocations?since=2999-01-01T00:00:00Z".into()).await;
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap()["items"],
        json!([])
    );
    let (_, text) = get("/v1/ai/invocations?since=2000-01-01".into()).await;
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap()["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    for bad in ["status=maybe", "since=yesterday", "limit=x"] {
        let (status, text) = get(format!("/v1/ai/invocations?{bad}")).await;
        assert!(status.is_client_error(), "{bad}: {status} {text}");
    }
}

/// The external client's shapes: an `external_ref` like `x:12345`, and a
/// conversation id that does not exist (or is another user's) is the
/// distinct 404 `agent.conversation_not_found`.
#[tokio::test]
async fn client_ref_shape_and_unknown_conversation() {
    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let code = issue(&t, &t.admin).await;
    let (status, body) = redeem(&t, &code, "x:12345").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_owned();
    let (status, body) = chat(
        &t,
        &token,
        json!({"conversation_id": "no-such-conversation", "text": "سلام", "turn_ref": "x:1"}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["code"], "agent.conversation_not_found");
    assert_eq!(model_calls(&t), 0);

    // Another user's conversation on the same site.
    create_user(&t.state.pool, "other", "pw-123456", "admin")
        .await
        .unwrap();
    let other = login(&t.app, "other").await;
    let code = issue(&t, &other).await;
    let (_, body) = redeem(&t, &code, "x:777").await;
    let other_token = body["token"].as_str().unwrap().to_owned();
    let (status, body) = chat(&t, &other_token, json!({"text": "سلام", "turn_ref": "x:2"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let theirs = body["conversation_id"].as_str().unwrap().to_owned();
    let (status, body) = chat(
        &t,
        &token,
        json!({"conversation_id": theirs, "text": "سلام", "turn_ref": "x:3"}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["code"], "agent.conversation_not_found");
}

/// Misses are counted before the next check: a parallel burst of wrong
/// codes gets at most the site's 20 answers, the rest 429.
#[tokio::test]
async fn concurrent_misses_cannot_pass_the_limit() {
    let t = setup().await;
    let calls = (0..30).map(|i| {
        let t = &t;
        async move { redeem(t, "127-000000", &format!("x:{}", i % 30)).await.0 }
    });
    let statuses = futures_util::future::join_all(calls).await;
    let answered = statuses
        .iter()
        .filter(|s| **s != StatusCode::TOO_MANY_REQUESTS)
        .count();
    assert!(answered <= 20, "{statuses:?}");
    assert!(
        statuses
            .iter()
            .all(|s| *s == StatusCode::NOT_FOUND || *s == StatusCode::TOO_MANY_REQUESTS)
    );
    assert_eq!(answered, 20, "{statuses:?}");
}

/// The doors for keys are module `mcp`'s own addresses, which the site above
/// does not build. An access key in the `Authorization` header is their
/// credential: a bot token is none, and is answered like no header at all, one
/// bare 401.
#[cfg(feature = "mcp")]
async fn a_bot_token_is_no_key(token: &str) {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = karb_server::app::build_app_with(
        karb_core::config::Config::minimal(dir.path()),
        karb_modules::all(),
        Default::default(),
    )
    .await
    .unwrap();
    for (method, uri) in [
        ("POST", "/v1/mcp"),
        ("GET", "/v1/api/openapi.json"),
        ("POST", "/v1/api/commands/x"),
        ("GET", "/v1/api/proposals/x"),
    ] {
        let ask = async |bearer| {
            let call = Call {
                bearer,
                body: (method == "POST").then(|| json!({})),
                ..Call::default()
            };
            send_raw(&app, method, uri, call).await
        };
        let anon = ask(None).await;
        assert_eq!(anon.0, StatusCode::UNAUTHORIZED, "{uri}: {}", anon.1);
        assert_eq!(ask(Some(token)).await, anon, "{uri}");
    }
}
