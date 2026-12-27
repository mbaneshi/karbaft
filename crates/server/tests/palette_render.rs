//! Steps on a node (#670 package 1): a size on a text node, the site's
//! palette on a section and a box, on the public page. The first test
//! freezes what bands, headings, paragraphs and buttons render as before
//! any of it existed.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode},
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

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    theme_version: std::sync::atomic::AtomicI64,
    _dir: tempfile::TempDir,
}

async fn setup(doc: Value) -> T {
    setup_in(tempfile::tempdir().unwrap(), doc).await
}

/// `setup` on a data directory that may already hold a site's theme files.
async fn setup_in(dir: tempfile::TempDir, doc: Value) -> T {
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
    let page = json!({"slug": "a", "title": "t", "published": true, "doc": doc});
    state
        .commands
        .run(&admin, "page.create", json!({"data": page}))
        .await
        .unwrap();
    T {
        app,
        state,
        admin,
        theme_version: 0.into(),
        _dir: dir,
    }
}

fn theme(extra: Value) -> Value {
    let mut theme = json!({"preset": "orosi", "primary": "#16235A", "accent": "#C8553D", "type_pair": "vazirmatn",
        "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1});
    for (k, v) in extra.as_object().unwrap() {
        theme[k] = v.clone();
    }
    theme
}

impl T {
    async fn set_theme(&self, extra: Value) {
        let version = self
            .theme_version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let input = json!({"group": "theme", "value": theme(extra), "version": version});
        self.state
            .commands
            .run(&self.admin, "settings.update", input)
            .await
            .unwrap();
    }

    async fn get(&self, uri: &str) -> String {
        let mut req = Request::builder().uri(uri).body(Body::empty()).unwrap();
        req.extensions_mut()
            .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{uri}");
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
    }

    async fn html(&self) -> String {
        self.get("/a").await
    }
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

const BANDS: [&str; 4] = ["light", "muted", "brand", "inverse"];

/// A section on each band holding headings of every level, every paragraph
/// variant and both button kinds, then a box on each surface.
fn base_doc() -> Value {
    let mut sections = vec![];
    for band in BANDS {
        let mut blocks = vec![];
        for level in 1..=4 {
            blocks.push(json!({"id": format!("{band}-h{level}"), "type": "heading",
                "props": {"text": "تیتر", "level": level}}));
        }
        for v in ["default", "muted", "lead", "strong", "price", "marker"] {
            blocks.push(
                json!({"id": format!("{band}-p-{v}"), "type": "paragraph", "variant": v,
                "props": {"text": "نوشته"}}),
            );
        }
        for kind in ["primary", "quiet"] {
            blocks.push(json!({"id": format!("{band}-b-{kind}"), "type": "button",
                "props": {"label": "دکمه", "href": "/", "kind": kind}}));
        }
        sections.push(json!({"band": band, "blocks": blocks}));
    }
    let boxes: Vec<Value> = BANDS
        .iter()
        .map(|s| {
            json!({"id": format!("box-{s}"), "type": "box", "props": {}, "style": {"surface": s},
                "children": [{"id": format!("box-{s}-p"), "type": "paragraph",
                    "props": {"text": "در کادر"}}]})
        })
        .collect();
    sections.push(json!({"blocks": boxes}));
    json!({"sections": sections})
}

#[tokio::test]
async fn bands_headings_and_buttons_render_unchanged() {
    let t = setup(base_doc()).await;
    let mut out = String::new();
    for look in ["classic", "editorial", "neo"] {
        t.set_theme(json!({"look": look})).await;
        out += &format!("== {look} ==\n{}\n", t.html().await);
    }
    golden("steps_base.html", &out);
}

// ---- The site's palette on the page ----

use karb_core::site::Surface;
use karb_core::site::theme::ThemeSettings;
use karb_core::theme::palette;
use karb_core::theme::scale::{Blend, Tone};
use karb_core::theme::{Mode, contrast, css_name};

fn page_style(html: &str) -> &str {
    let open = "<style data-page-style>";
    let start = html.find(open).expect("the page's own style") + open.len();
    &html[start..start + html[start..].find("</style>").unwrap()]
}

fn para(id: &str) -> Value {
    json!({"id": id, "type": "paragraph", "props": {"text": "نوشته"}})
}

/// A section on `band` holding a paragraph and a box on `surface`.
fn stepped(band: &str, surface: &str) -> Value {
    json!({"sections": [
        {"band": band, "blocks": [para("p1"),
            {"id": "bx", "type": "box", "props": {}, "style": {"surface": surface},
                "children": [para("p2")]}]},
        {"band": band, "blocks": [para("p3")]}]})
}

/// The palette this file's sites carry: one own tone and two blends.
fn own_palette() -> Value {
    json!({"palette": {"tones": {"tone-2": "#38C8BE"},
        "blends": {"blend-1": {"from": "tone-2"}, "blend-2": {"from": "tone-4", "to": "tone-5"}}}})
}

fn settings(extra: Value) -> ThemeSettings {
    serde_json::from_value(theme(extra)).unwrap()
}

/// The scheme's token rule, as the page must carry it.
fn token_rule(t: &ThemeSettings, s: Surface) -> String {
    let scheme = palette::scheme(&t.input().unwrap(), s).unwrap().unwrap();
    let mut rule = format!("[data-band='{}']{{", s.name());
    for (k, v) in &scheme.tokens.colors {
        rule += &format!("{}:{v};", css_name(k));
    }
    rule + "}"
}

#[tokio::test]
async fn a_tone_emits_its_scheme_once_and_only_when_used() {
    let t = setup(stepped("tone-3", "tone-3")).await;
    t.set_theme(json!({})).await;
    let html = t.html().await;
    assert!(
        html.contains(r#"<section class="band" data-band="tone-3">"#),
        "{html}"
    );
    assert!(html.contains(r#"data-band="tone-3""#));
    let css = page_style(&html);
    let rule = token_rule(&settings(json!({})), Surface::Tone(Tone::T3));
    assert_eq!(css.matches(rule.as_str()).count(), 1, "{css}");
    assert_eq!(css.matches("[data-band='").count(), 1, "{css}");
    // Twelve tokens, and no step the page does not name.
    assert_eq!(rule.matches("--color-").count(), 12, "{rule}");
    for other in ["tone-1", "tone-2", "tone-4", "blend-1"] {
        assert!(!html.contains(other), "{other}");
    }
    assert!(!css.contains("gradient"), "{css}");
}

#[tokio::test]
async fn a_blend_band_writes_its_two_stops_for_the_box_and_the_band() {
    let t = setup(stepped("blend-1", "blend-2")).await;
    t.set_theme(own_palette()).await;
    let css = page_style(&t.html().await).to_owned();
    let theme = settings(own_palette());
    let input = theme.input().unwrap();
    for (b, name) in [(Blend::B1, "blend-1"), (Blend::B2, "blend-2")] {
        let s = Surface::Blend(b);
        assert_eq!(
            css.matches(token_rule(&theme, s).as_str()).count(),
            1,
            "{css}"
        );
        let (from, to) = palette::scheme(&input, s).unwrap().unwrap().blend.unwrap();
        let ground =
            format!("[data-band='{name}']{{background-image:linear-gradient({from},{to})}}");
        let band = format!(
            "section.band[data-band='{name}']{{border-image:linear-gradient({from},{to}) fill 0 / / 0 100vw}}"
        );
        assert_eq!(css.matches(ground.as_str()).count(), 1, "{css}");
        assert_eq!(css.matches(band.as_str()).count(), 1, "{css}");
    }
    // blend-1 runs from the site's own tone to a shade of it.
    assert!(css.contains("linear-gradient(#38c8be,"), "{css}");
    // The stored palette's own text is nowhere on the page: the derivation
    // wrote every colour.
    assert!(!css.contains("#38C8BE") && !css.contains("tone-2"), "{css}");
}

#[tokio::test]
async fn a_blend_the_site_did_not_set_draws_as_a_plain_section() {
    let t = setup(stepped("blend-3", "blend-3")).await;
    t.set_theme(own_palette()).await;
    let html = t.html().await;
    let css = page_style(&html);
    assert!(!css.contains("[data-band='"), "{css}");
    assert!(!css.contains("gradient"), "{css}");
}

#[tokio::test]
async fn the_sites_own_tone_reaches_the_page() {
    let t = setup(stepped("tone-2", "tone-1")).await;
    t.set_theme(json!({})).await;
    let before = t.html().await;
    t.set_theme(own_palette()).await;
    let after = t.html().await;
    assert_ne!(before, after);
    let css = page_style(&after);
    assert!(css.contains("[data-band='tone-2']{") && css.contains("--color-surface-page:#38c8be;"));
    // tone-1 is still the platform's, the same on both.
    let plain = token_rule(&settings(json!({})), Surface::Tone(Tone::T1));
    assert!(page_style(&before).contains(&plain) && css.contains(&plain));
}

#[tokio::test]
async fn a_ground_reaches_the_root_in_light_mode_only() {
    let t = setup(stepped("light", "muted")).await;
    t.set_theme(json!({})).await;
    let before = t.html().await;
    let ground = json!({"palette": {"ground": "#FFF8ED"}});
    t.set_theme(ground.clone()).await;
    let after = t.html().await;
    let (plain, own) = (settings(json!({})), settings(ground));
    let (d0, d1) = (plain.derive().unwrap(), own.derive().unwrap());
    assert_eq!(
        d1.modes[&Mode::Light].colors["color.surface.page"].to_string(),
        "#fff8ed"
    );
    assert_eq!(d0.modes[&Mode::Dark], d1.modes[&Mode::Dark]);
    assert!(before.contains(&d0.css()) && after.contains(&d1.css()));
    assert!(after.contains("--color-surface-page:#fff8ed"));
    assert!(!before.contains("#fff8ed"));
    // A ground is the theme's, not the page's: the page's own style is the same.
    assert_eq!(page_style(&before), page_style(&after));
    // Outside the paper range the save is refused and the site is unchanged.
    let dark = json!({"group": "theme", "version": 2,
        "value": theme(json!({"palette": {"ground": "#2855A6"}}))});
    let e = t
        .state
        .commands
        .run(&t.admin, "settings.update", dark)
        .await;
    assert!(format!("{:?}", e.unwrap_err()).contains("palette.ground"));
    assert_eq!(t.html().await, after);
}

#[tokio::test]
async fn a_page_without_a_palette_step_renders_todays_bytes() {
    // The frozen page, on a site that carries a full palette but no ground.
    let t = setup(base_doc()).await;
    let mut out = String::new();
    for look in ["classic", "editorial", "neo"] {
        let mut extra = own_palette();
        extra["look"] = json!(look);
        t.set_theme(extra).await;
        out += &format!("== {look} ==\n{}\n", t.html().await);
    }
    golden("steps_base.html", &out);
}

#[test]
fn scheme_css_uses_logical_properties_only() {
    let theme = settings(own_palette());
    let uses = Surface::all().into_iter().collect();
    let css = karb_server::style::schemes_css(&theme, &uses);
    // Six tones and the two blends the site set; no band, no unset blend.
    assert_eq!(css.matches("{--color-").count(), 8, "{css}");
    for absent in ["'light'", "'muted'", "'brand'", "'inverse'", "'blend-3'"] {
        assert!(!css.contains(absent), "{absent}");
    }
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert!(
        !css.contains('<') && !css.contains("url(") && !css.contains("@import"),
        "{css}"
    );
    // The one viewport unit is the band outset `base.html` uses, once per blend.
    assert_eq!(css.matches("vw").count(), 2, "{css}");
    assert_eq!(css.matches("fill 0 / / 0 100vw}").count(), 2, "{css}");
    assert_eq!(
        karb_server::style::schemes_css(&theme, &Default::default()),
        ""
    );
    // One rule per step, outside any colour mode: a scheme is the same in both.
    for mode in ["prefers-color-scheme", "data-color-mode", "@media"] {
        assert!(!css.contains(mode), "{mode} in {css}");
    }
}

#[tokio::test]
async fn two_sites_with_one_page_and_different_palettes_differ_and_pass_contrast() {
    let page = stepped("blend-1", "tone-2");
    let (a, b) = (setup(page.clone()).await, setup(page).await);
    let other = json!({"palette": {"tones": {"tone-2": "#F2B84B"},
        "blends": {"blend-1": {"from": "accent", "to": "tone-2"}}}});
    a.set_theme(own_palette()).await;
    b.set_theme(other.clone()).await;
    let (ha, hb) = (a.html().await, b.html().await);
    assert_ne!(page_style(&ha), page_style(&hb));
    for (extra, html) in [(own_palette(), &ha), (other, &hb)] {
        let t = settings(extra);
        let input = t.input().unwrap();
        for s in [Surface::Blend(Blend::B1), Surface::Tone(Tone::T2)] {
            let scheme = palette::scheme(&input, s).unwrap().unwrap();
            assert!(scheme.checks.iter().all(|c| c.pass()), "{}", s.name());
            let text = scheme.tokens.colors["color.text.default"];
            let page = scheme.tokens.colors["color.surface.page"];
            assert!(contrast(text, page) >= 4.5);
            if let Some((from, to)) = scheme.blend {
                assert!(contrast(text, from) >= 4.5 && contrast(text, to) >= 4.5);
            }
            assert!(page_style(html).contains(&token_rule(&t, s)));
        }
    }
}

#[tokio::test]
async fn a_pinned_site_carries_its_mode_and_draws_no_switch() {
    let t = setup(base_doc()).await;
    t.set_theme(json!({})).await;
    let auto = t.html().await;
    assert!(
        auto.contains("data-mode-switch aria-label"),
        "the switch is drawn"
    );
    assert!(auto.contains("<script data-site-mode>"));
    assert!(
        !auto.contains("data-color-mode=\"light\"") && !auto.contains("data-color-mode=\"dark\"")
    );
    assert!(auto.contains("<meta name=\"color-scheme\" content=\"light dark\">"));
    for mode in ["light", "dark"] {
        t.set_theme(json!({"mode": mode})).await;
        let page = t.html().await;
        let root = page.split("<head>").next().unwrap();
        assert!(
            root.contains(&format!("data-color-mode=\"{mode}\"")),
            "{root}"
        );
        assert!(!page.contains("<script data-site-mode>"), "{mode}");
        // The first frame too: a pinned page asks the browser for its own mode only.
        let meta = format!("<meta name=\"color-scheme\" content=\"{mode}\">");
        assert!(page.contains(&meta), "{mode}");
        assert!(!page.contains("data-mode-switch aria-label"), "{mode}");
        // The rest of the page's own script stays: it marks the current link.
        assert!(page.contains("<script data-site-chrome>"), "{mode}");
    }
    // Back to auto, the page is the one it was.
    t.set_theme(json!({})).await;
    assert_eq!(t.html().await, auto);
}

/// The storefront theme's header slot, to stand as a site's own theme file.
fn storefront_header() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/storefront");
    std::fs::read_to_string(root.join("blocks/header.html")).unwrap()
}

/// The switch is drawn in six places; `a_pinned_site_…` above reaches one.
#[tokio::test]
async fn no_header_draws_the_switch_on_a_pinned_site() {
    let storefront = storefront_header();
    // (the site's own header file, variant, folded menu, what proves this header was drawn)
    let cases: [(Option<&str>, &str, bool, &str); 6] = [
        (None, "bar", false, "nav-cta"),
        (None, "centered", false, "site-nav-centered"),
        (None, "bar", true, "data-fold"),
        (Some(&storefront), "bar", false, "nav-burger"),
        (Some(&storefront), "centered", false, "site-nav-centered"),
        // A header file that cannot render: the page falls back to its own bar.
        (Some("{{ no_such_function() }}"), "bar", false, "site-nav"),
    ];
    for (file, variant, fold, marker) in cases {
        let dir = tempfile::tempdir().unwrap();
        if let Some(text) = file {
            let blocks = dir.path().join("themes/active/blocks");
            std::fs::create_dir_all(&blocks).unwrap();
            std::fs::write(blocks.join("header.html"), text).unwrap();
        }
        let t = setup_in(dir, base_doc()).await;
        let chrome = json!({"header_variant": variant,
            "menu": [{"label": "خدمات", "href": "/a"}],
            "header_cta_label": "نوبت", "header_cta_href": "/a"});
        for (group, value) in [("chrome", chrome), ("phone", json!({"fold_menu": fold}))] {
            let input = json!({"group": group, "value": value, "version": 0});
            t.state
                .commands
                .run(&t.admin, "settings.update", input)
                .await
                .unwrap();
        }
        let case = format!("{variant}, fold {fold}, {marker}");
        t.set_theme(json!({})).await;
        let auto = t.html().await;
        let body = auto.split("<body").nth(1).unwrap();
        assert!(body.contains(marker), "{case}");
        let fallback = file.is_some_and(|f| f.starts_with("{{"));
        assert_eq!(body.contains("نوبت"), !fallback, "{case}");
        assert_eq!(
            body.matches("data-mode-switch aria-label").count(),
            1,
            "{case}"
        );
        for mode in ["light", "dark"] {
            t.set_theme(json!({"mode": mode})).await;
            let page = t.html().await;
            assert!(
                page.split("<body").nth(1).unwrap().contains(marker),
                "{case}"
            );
            assert!(
                !page.contains("data-mode-switch aria-label"),
                "{case}, {mode}"
            );
        }
    }
}
