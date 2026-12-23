//! What public pages look like before UI stage 3 (Scale, #670), frozen.
//!
//! Taken on the unchanged code: the every-block page under every look,
//! under every type pair (with the home page), and under every roundness,
//! density and motion. A later change that moves a value into data must
//! leave all three byte for byte the same. Never refresh these files to make
//! a test pass: a diff is a bug in the change. (`UPDATE_GOLDEN=1` wrote them
//! once.)
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config, ctx::Ctx, site::builtin_blocks};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

const LOOKS: [&str; 11] = [
    "classic",
    "soft",
    "minimal",
    "civic",
    "editorial",
    "bento",
    "neo",
    "nature",
    "haft-rang",
    "girih",
    "orosi",
];
const PAIRS: [&str; 6] = [
    "vazirmatn",
    "vazirmatn-display",
    "vazirmatn-system",
    "markazi",
    "estedad",
    "lalezar-vazirmatn",
];

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn golden(file: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(body, want, "{file} changed; this stage must not change it");
}

fn sha256_hex(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A throwaway password made at run time: nothing secret is written in the source.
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

struct Site {
    app: Router,
    state: AppState,
    admin: Ctx,
    _dir: tempfile::TempDir,
}

/// A site with one published page `every-block`, built exactly as
/// `page_snapshots.rs::every_block_layout_renders_unchanged` builds it.
async fn every_block_site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &test_password(), "admin")
            .await
            .unwrap(),
    );
    let bands = [
        None,
        Some("light"),
        Some("muted"),
        Some("brand"),
        Some("inverse"),
    ];
    let spacings = [None, Some("tight"), Some("normal"), Some("loose")];
    let mut sections = vec![];
    // The layout primitives have their own goldens (layout_render.rs, B11).
    // `facts` came after these files were frozen, so it is left out of the page
    // they hash; `page_snapshots.rs` covers it.
    for b in builtin_blocks()
        .into_iter()
        .filter(|b| b.group != "layout" && b.type_ != "facts")
    {
        for v in b.variants {
            let i = sections.len();
            let mut s = json!({"blocks": [{
                "id": format!("{}-{}", b.type_, v.id).replace('_', "-"),
                "type": b.type_,
                "variant": v.id,
                "props": b.fixture(),
            }]});
            if let Some(band) = bands[i % bands.len()] {
                s["band"] = json!(band);
            }
            if let Some(spacing) = spacings[i % spacings.len()] {
                s["spacing"] = json!(spacing);
            }
            sections.push(s);
        }
    }
    let data = json!({"slug": "every-block", "title": "همهٔ بلوک‌ها", "published": true,
                      "doc": {"sections": sections}});
    state
        .commands
        .run(&admin, "page.create", json!({"data": data}))
        .await
        .unwrap();
    Site {
        app,
        state,
        admin,
        _dir: dir,
    }
}

impl Site {
    /// `settings.update` of the theme group: the orosi preset with these
    /// overrides, at the stored row's version.
    async fn set_theme(&self, overrides: Value) {
        let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1});
        for (k, v) in overrides.as_object().unwrap() {
            theme[k] = v.clone();
        }
        let version: i64 =
            sqlx::query_scalar(r#"SELECT version FROM settings WHERE "group" = 'theme'"#)
                .fetch_optional(&self.state.pool)
                .await
                .unwrap()
                .unwrap_or(0);
        self.state
            .commands
            .run(
                &self.admin,
                "settings.update",
                json!({"group": "theme", "value": theme, "version": version}),
            )
            .await
            .unwrap();
    }

    async fn sha(&self, uri: &str) -> String {
        let (status, body) = get(&self.app, uri).await;
        format!("{} {}", status.as_u16(), sha256_hex(&body))
    }
}

#[tokio::test]
async fn every_look_renders_unchanged() {
    let s = every_block_site().await;
    let mut lines = vec![];
    for look in LOOKS {
        s.set_theme(json!({"look": look})).await;
        lines.push(format!("{look} {}", s.sha("/every-block").await));
    }
    golden("looks.txt", &(lines.join("\n") + "\n"));
}

#[tokio::test]
async fn every_type_pair_renders_unchanged() {
    let s = every_block_site().await;
    let mut lines = vec![];
    for pair in PAIRS {
        s.set_theme(json!({"look": "classic", "type_pair": pair}))
            .await;
        for uri in ["/every-block", "/"] {
            lines.push(format!("{pair} {uri} {}", s.sha(uri).await));
        }
    }
    golden("type_pairs.txt", &(lines.join("\n") + "\n"));
}

#[tokio::test]
async fn every_shape_choice_renders_unchanged() {
    let s = every_block_site().await;
    let mut lines = vec![];
    for roundness in ["sharp", "soft", "round"] {
        for density in ["compact", "comfortable"] {
            for motion in ["none", "subtle", "expressive"] {
                s.set_theme(json!({"look": "soft", "roundness": roundness,
                    "density": density, "motion": motion}))
                    .await;
                lines.push(format!(
                    "{roundness} {density} {motion} {}",
                    s.sha("/every-block").await
                ));
            }
        }
    }
    golden("choices.txt", &(lines.join("\n") + "\n"));
}

#[test]
fn the_storefront_injection_marker_is_kept() {
    // themes/storefront/tools/build.py injects its look after this marker.
    let base = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../themes/default/base.html"
    ))
    .unwrap();
    assert_eq!(base.matches("</style>\n{%- if theme.look %}").count(), 1);
}

#[test]
fn no_screen_size_is_written_by_hand() {
    for file in ["base.html", "looks.html"] {
        let path = format!("{}/../../themes/default/{file}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        for (i, _) in text.match_indices("@media") {
            // The query up to its first `)`: a width there must be a template value.
            let query = &text[i..i + text[i..].find(')').unwrap()];
            if query.contains("width") {
                assert!(query.contains("{{ theme.screen."), "{file}: {query}");
            }
        }
    }
}
