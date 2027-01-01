//! The footer's link to a visitor's account: there where visitor sign-in is
//! switched on and an SMS provider is set to carry the code, between the
//! privacy notice and the admin sign-in link, in the site's language. Where
//! sign-in is off, or no provider is set, the footer is as if there were no
//! such link. A set provider does not prove that it delivers.

use async_trait::async_trait;
use axum::{Router, body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    capability::{Capabilities, CapabilityError, SmsProvider},
    config::{Config, EndUsersConfig},
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::{path::Path, sync::Arc};
use tower::ServiceExt;

const LINK: &str = "<a href=\"/u/account\">";

/// A configured provider. Drawing a page sends nothing.
struct Sms;

#[async_trait]
impl SmsProvider for Sms {
    fn id(&self) -> &'static str {
        "test"
    }
    async fn send(&self, _to: &str, _text: &str) -> Result<String, CapabilityError> {
        panic!("drawing a page sends nothing")
    }
}

async fn site_with(on: bool, provider: bool, dir: &Path) -> (Router, AppState) {
    let config = Config {
        end_users: on.then(EndUsersConfig::default),
        ..Config::minimal(dir)
    };
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let mut caps = Capabilities::default();
    if provider {
        caps = caps.with_sms(Arc::new(Sms));
    }
    build_app_with(config, modules, caps).await.unwrap()
}

/// Sign-in `on` or off, with a provider set.
async fn site(on: bool, dir: &Path) -> (Router, AppState) {
    site_with(on, true, dir).await
}

async fn set(state: &AppState, group: &str, value: Value) {
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let version = 0;
    state
        .commands
        .run(
            &owner,
            "settings.update",
            json!({"group": group, "version": version, "value": value}),
        )
        .await
        .unwrap_or_else(|e| panic!("{group}: {e:?}"));
}

/// The footer names the privacy notice only once its page is published.
async fn publish_privacy(state: &AppState) {
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let data = json!({"slug": "privacy", "title": "حریم خصوصی", "published": true,
                      "doc": {"sections": []}});
    state
        .commands
        .run(&owner, "page.create", json!({"data": data}))
        .await
        .unwrap_or_else(|e| panic!("privacy: {e:?}"));
}

async fn get(app: &Router, uri: &str) -> String {
    let request = Request::get(uri).body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(body.to_vec()).unwrap()
}

/// The page from its footer's opening tag.
fn footer(html: &str) -> &str {
    &html[html.rfind("<footer").expect("a footer")..]
}

/// The footer holds privacy, then the visitor link with `words`, then the
/// admin sign-in link.
fn assert_between(html: &str, words: &str) {
    let f = footer(html);
    let at = |needle: &str| {
        f.find(needle)
            .unwrap_or_else(|| panic!("no {needle} in {f}"))
    };
    let privacy = at("<a href=\"/privacy\">");
    let member = at(&format!("{LINK}{words}</a>"));
    let admin = at("<a href=\"/admin/\">");
    assert!(privacy < member && member < admin, "{f}");
}

#[tokio::test]
async fn a_site_with_visitor_sign_in_links_to_the_account_in_both_footers() {
    for variant in ["simple", "columns"] {
        let dir = tempfile::tempdir().unwrap();
        let (app, state) = site(true, dir.path()).await;
        set(&state, "chrome", json!({"footer_variant": variant})).await;
        publish_privacy(&state).await;
        assert_between(&get(&app, "/").await, "ورود کاربران");
        // The same link on a page that is not found: it uses the same footer.
        assert_between(&get(&app, "/no-such-page").await, "ورود کاربران");
    }
}

#[tokio::test]
async fn the_link_follows_the_sites_language() {
    for (lang, words) in [("en", "Sign in"), ("ar", "دخول المستخدمين")] {
        let dir = tempfile::tempdir().unwrap();
        let (app, state) = site(true, dir.path()).await;
        set(&state, "languages", json!({"base": lang, "enabled": []})).await;
        publish_privacy(&state).await;
        assert_between(&get(&app, "/").await, words);
    }
}

#[tokio::test]
async fn a_site_without_visitor_sign_in_shows_no_link() {
    for variant in ["simple", "columns"] {
        let dir = tempfile::tempdir().unwrap();
        let (app, state) = site(false, dir.path()).await;
        set(&state, "chrome", json!({"footer_variant": variant})).await;
        let html = get(&app, "/").await;
        assert!(!html.contains("/u/account"), "{variant}");
        assert!(footer(&html).contains("<a href=\"/admin/\">"));
    }
}

#[tokio::test]
async fn a_storefront_site_shows_the_link_only_where_sign_in_is_on() {
    for on in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        install_storefront(dir.path());
        let (app, _state) = site(on, dir.path()).await;
        let html = get(&app, "/").await;
        assert!(
            footer(&html).contains("tf-foot-bar"),
            "the storefront footer"
        );
        assert_eq!(footer(&html).contains(LINK), on, "on: {on}");
    }
}

/// Sign-in switched on with no provider draws the same footer, byte for
/// byte, as sign-in switched off: in the default theme and in the storefront.
#[tokio::test]
async fn without_a_provider_the_footer_is_as_if_sign_in_were_off() {
    for storefront in [false, true] {
        let mut footers = Vec::new();
        for on in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            if storefront {
                install_storefront(dir.path());
            }
            let (app, _state) = site_with(on, false, dir.path()).await;
            let html = get(&app, "/").await;
            assert!(!html.contains("/u/account"), "on: {on}");
            footers.push(footer(&html).to_owned());
        }
        assert!(footers[0] == footers[1], "storefront: {storefront}");
    }
}

/// The storefront theme package as a site's `themes/active`, put together
/// the way its `tools/build.py` does with no site overlay.
fn install_storefront(data_dir: &std::path::Path) {
    use std::path::{Path, PathBuf};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let (package, active) = (root.join("storefront"), data_dir.join("themes/active"));
    let strip = |text: &str| {
        // The stub's leading `{#- … -#}` comment is not part of the data.
        match (text.find("{#-"), text.find("-#}")) {
            (Some(a), Some(b)) if a < b => format!("{}{}", &text[..a], &text[b + 3..]),
            _ => text.to_owned(),
        }
        .trim()
        .to_owned()
    };
    let data = strip(&std::fs::read_to_string(package.join("site/data.html")).unwrap());
    let mut stack: Vec<PathBuf> = vec![package.clone()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(&package).unwrap().to_path_buf();
            let top = rel.components().next().unwrap().as_os_str().to_owned();
            if ["tools", "css", "site", "README.md"]
                .iter()
                .any(|s| top == *s)
            {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let to = active.join(&rel);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            match std::fs::read_to_string(&path) {
                Ok(text) if rel.extension().is_some_and(|e| e == "html") => {
                    std::fs::write(&to, text.replace("{#@site-data#}", &data)).unwrap();
                }
                _ => {
                    std::fs::copy(&path, &to).unwrap();
                }
            }
        }
    }
    let css = std::fs::read_to_string(package.join("css/look.css")).unwrap();
    let base = std::fs::read_to_string(root.join("default/base.html")).unwrap();
    let marker = "</style>\n{%- if theme.look %}";
    assert_eq!(base.matches(marker).count(), 1);
    let with = format!("</style>\n<style>{css}\n</style>\n{{%- if theme.look %}}");
    std::fs::write(active.join("base.html"), base.replace(marker, &with)).unwrap();
}
