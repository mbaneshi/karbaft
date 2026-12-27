//! Scale opened (UI primitives stage 3b, #670): a site's own faces and step
//! values, and style that names steps, on the public page.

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
    password: String,
    theme_version: std::sync::atomic::AtomicI64,
    _dir: tempfile::TempDir,
}

async fn setup(doc: Value) -> T {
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
        password,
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

// ---- Task 8: the site's own faces ----

#[tokio::test]
async fn a_face_choice_loads_only_its_faces() {
    let t = setup(json!({"sections": []})).await;
    t.set_theme(json!({"heading_face": "lalezar", "body_face": "estedad"}))
        .await;
    let html = t.html().await;
    for want in [
        r#"<link rel="preload" href="/static/lalezar.woff2""#,
        r#"<link rel="preload" href="/static/estedad.woff2""#,
        r#"font-family: "Vazirmatn";"#,
        r#"font-family: "Lalezar";"#,
        r#"font-family: "Estedad";"#,
        "--font-heading:'Lalezar'",
    ] {
        assert!(html.contains(want), "{want}");
    }
    assert!(!html.contains("preload\" href=\"/static/vazirmatn.woff2"));
    assert!(!html.contains("Markazi"));
}

// ---- Task 10: the style a page uses is drawn, and only that ----

fn text(id: &str) -> Value {
    json!({"id": id, "type": "text", "props": {"markdown": "متن"}})
}

/// Two sections of two text blocks each; `style` is merged into each section
/// (`None` leaves a section as it is).
fn doc(first: Value, second: Value, block_style: Option<Value>) -> Value {
    let mut a = json!({"blocks": [text("b1"), text("b2")]});
    let mut b = json!({"blocks": [text("b3"), text("b4")]});
    for (s, extra) in [(&mut a, first), (&mut b, second)] {
        for (k, v) in extra.as_object().unwrap() {
            s[k] = v.clone();
        }
    }
    if let Some(style) = block_style {
        a["blocks"][0]["style"] = style;
    }
    json!({"sections": [a, b]})
}

fn page_style(html: &str) -> Option<&str> {
    let start = html.find("<style data-page-style>")? + "<style data-page-style>".len();
    Some(&html[start..start + html[start..].find("</style>")?])
}

#[tokio::test]
async fn a_page_without_style_has_no_style_rule() {
    let t = setup(doc(json!({}), json!({"band": "light"}), None)).await;
    let html = t.html().await;
    assert!(!html.contains("data-gap"), "a section without style");
    assert!(page_style(&html).is_none());
    // The number of <style> elements this page had under 3a's code.
    assert_eq!(html.matches("<style").count(), 2);
}

#[tokio::test]
async fn a_section_gap_uses_the_sites_space_step() {
    let t = setup(doc(json!({"gap": "m"}), json!({}), None)).await;
    let html = t.html().await;
    assert!(html.contains(r#"<section data-gap="m">"#), "{html}");
    assert_eq!(
        page_style(&html),
        Some(r#"section[data-gap="m"]>.block{margin-block-end:1rem}"#)
    );
    // Steps stay in order (l is 1.25rem), so m grows to 1.125rem here.
    t.set_theme(json!({"scales": {"space": {"m": 1.125}}}))
        .await;
    let html = t.html().await;
    assert_eq!(
        page_style(&html),
        Some(r#"section[data-gap="m"]>.block{margin-block-end:1.125rem}"#)
    );
}

#[tokio::test]
async fn hiding_follows_the_sites_screens() {
    let t = setup(doc(
        json!({}),
        json!({"hide_from": "desktop", "width": "narrow"}),
        Some(json!({"hide_below": "tablet", "space_after": "l"})),
    ))
    .await;
    let html = t.html().await;
    assert!(html.contains(r#"<section data-width="narrow" data-hide-from="desktop">"#));
    let css = page_style(&html).unwrap();
    for want in [
        r#"@media not all and (min-width:40rem){section>.block[id="b1"]{display:none}}"#,
        r#"section>.block[id="b1"]{margin-block-end:1.25rem}"#,
        r#"@media (min-width:48rem){section[data-hide-from="desktop"]{display:none}}"#,
        r#"section[data-width="narrow"]{max-inline-size:40rem;margin-inline:auto}"#,
    ] {
        assert!(css.contains(want), "{want} in {css}");
    }
    t.set_theme(json!({"scales": {"screen": {"tablet": 42}}}))
        .await;
    let html = t.html().await;
    assert!(page_style(&html).unwrap().contains(
        r#"@media not all and (min-width:42rem){section>.block[id="b1"]{display:none}}"#
    ));
}

#[tokio::test]
async fn only_the_steps_a_page_uses_are_emitted() {
    let t = setup(doc(json!({"gap": "m"}), json!({"gap": "m"}), None)).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    assert_eq!(css.matches("data-gap").count(), 1, "{css}");
    assert!(!css.contains(r#"data-gap="l""#));
    assert_eq!(html.matches(r#"<section data-gap="m">"#).count(), 2);
}

#[test]
fn node_css_uses_logical_properties_only() {
    use karb_core::site::theme::ThemeSettings;
    use karb_server::style::{StyleUse, node_css};
    let scales = ThemeSettings::default().scales();
    let mut uses = vec![];
    for step in karb_core::theme::scale::SPACE_STEPS {
        uses.push(StyleUse::Section { key: "gap", step });
        uses.push(StyleUse::Block {
            id: "b1",
            key: "space_after",
            step,
        });
    }
    for step in ["narrow", "full"] {
        uses.push(StyleUse::Section { key: "width", step });
    }
    for step in ["small", "tablet", "desktop"] {
        for key in ["hide_below", "hide_from"] {
            uses.push(StyleUse::Section { key, step });
            uses.push(StyleUse::Block {
                id: "b1",
                key,
                step,
            });
        }
    }
    let css = node_css(&scales, &uses);
    assert!(!css.is_empty());
    // Physical sides and sizes ("desktop" is a screen's name, not `top`).
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert!(!css.contains('<'), "{css}");
    // The full width (gap G1) is in, and reads no viewport unit: a visible
    // scrollbar cannot make the page scroll sideways.
    assert!(css.contains(r#"main>section[data-width="full"]"#), "{css}");
    assert!(!css.contains("vw"), "{css}");
    assert_eq!(node_css(&scales, &[]), "");
    // Motion (stage 6a): every step on a top-level and a nested block.
    let mut uses = vec![];
    for (key, steps) in [
        ("enter", &["fade", "rise", "zoom"][..]),
        ("hover", &["lift", "glow"][..]),
        ("scroll", &["drift"][..]),
    ] {
        for &step in steps {
            uses.push(StyleUse::Block {
                id: "b1",
                key,
                step,
            });
            uses.push(StyleUse::Nested {
                id: "n1",
                key,
                step,
            });
        }
    }
    let css = node_css(&scales, &uses);
    assert!(
        css.contains("karb-enter-zoom")
            && css.contains(":hover")
            && css.contains("karb-scroll-drift"),
        "{css}"
    );
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert!(!css.contains('<'), "{css}");
    // A connector's rail, both ways at every screen.
    let mut uses = vec![];
    for screen in ["", "tablet", "desktop"] {
        for across in [false, true] {
            uses.push(StyleUse::Rail { screen, across });
        }
    }
    uses.extend([false, true].map(|open| StyleUse::DrawnRail { open }));
    let css = node_css(&scales, &uses);
    assert!(css.contains("border-inline-start"), "{css}");
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
}

// ---- UI primitives stage 6a: motion steps ----

const KEYFRAME_RISE: &str =
    "@keyframes karb-enter-rise{from{opacity:0;translate:0 calc(4 * var(--motion-distance))}}";

fn entrance(sel: &str, name: &str) -> String {
    format!(
        "@media (prefers-reduced-motion:no-preference){{@supports (animation-timeline:view()){{{sel}{{animation:{name} linear both;animation-timeline:view();animation-range:entry 0% entry 100%}}}}}}"
    )
}

fn lift(sel: &str) -> String {
    format!(
        "@media (hover:hover) and (prefers-reduced-motion:no-preference){{{sel}{{transition:transform var(--motion-fast) ease-out}}{sel}:hover{{transform:translateY(calc(-1 * var(--motion-distance)))}}}}"
    )
}

fn glow(sel: &str) -> String {
    format!("@media (hover:hover){{{sel}:hover{{box-shadow:0 0 0 2px var(--color-accent-edge)}}}}")
}

/// `doc` with b1 {enter: rise, hover: lift, space_after: l} and b3 {enter: rise}.
fn moving_doc(motion: bool) -> Value {
    let mut d = doc(
        json!({"gap": "m"}),
        json!({}),
        Some(json!({"space_after": "l"})),
    );
    if motion {
        d["sections"][0]["blocks"][0]["style"] =
            json!({"space_after": "l", "enter": "rise", "hover": "lift"});
        d["sections"][1]["blocks"][0]["style"] = json!({"enter": "rise"});
    }
    d
}

#[tokio::test]
async fn a_motion_step_emits_its_rules_once() {
    let plain = setup(moving_doc(false)).await;
    let plain = plain.html().await;
    let plain = page_style(&plain).unwrap().to_owned();
    let t = setup(moving_doc(true)).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    let b1 = r#"section>.block[id="b1"]"#;
    let b3 = r#"section>.block[id="b3"]"#;
    let tail = format!(
        "{KEYFRAME_RISE}{}{}{}",
        entrance(b1, "karb-enter-rise"),
        entrance(b3, "karb-enter-rise"),
        lift(b1)
    );
    assert_eq!(css, format!("{plain}{tail}"), "{css}");
    assert_eq!(css.matches("@keyframes karb-enter-rise{").count(), 1);
    assert!(!css.contains("karb-enter-fade"));
    assert!(!css.contains(&lift(b3)));
}

#[tokio::test]
async fn motion_rules_select_the_block_at_any_depth() {
    let mut inner = text("n1");
    inner["style"] = json!({"enter": "fade", "hover": "glow"});
    let stack = json!({"id": "s1", "type": "stack", "props": {}, "children": [inner]});
    let t = setup(json!({"sections": [{"blocks": [stack]}]})).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    let sel = r#".l>.block[id="n1"]"#;
    for want in [
        "@keyframes karb-enter-fade{from{opacity:0}}".to_owned(),
        entrance(sel, "karb-enter-fade"),
        glow(sel),
    ] {
        assert!(css.contains(&want), "{want} in {css}");
    }
    assert!(html.contains(r#"id="n1""#), "{html}");
}

#[tokio::test]
async fn a_site_without_motion_emits_no_motion_rules() {
    let t = setup(moving_doc(true)).await;
    let plain = setup(moving_doc(false)).await;
    let plain = page_style(&plain.html().await).unwrap().to_owned();
    t.set_theme(json!({"motion": "none"})).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    for bad in ["karb-enter", ":hover", "transition", "@supports"] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert_eq!(css, plain);
    t.set_theme(json!({"motion": "subtle", "scales": {"motion": {"base": 0, "fast": 0}}}))
        .await;
    let html = t.html().await;
    assert!(html.contains("--motion-base:0ms"), "the own value applies");
    assert_eq!(page_style(&html).unwrap(), plain);
    t.set_theme(json!({"motion": "subtle"})).await;
    assert!(
        page_style(&t.html().await)
            .unwrap()
            .contains("karb-enter-rise")
    );
}

#[tokio::test]
async fn an_entrance_hides_nothing_outside_its_supports_block() {
    let mut d = moving_doc(true);
    d["sections"][1]["blocks"][1]["style"] = json!({"enter": "zoom", "hover": "glow"});
    d["sections"][0]["blocks"][1]["style"] = json!({"enter": "fade"});
    let t = setup(d).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    // Walk the at-rule nesting: what encloses each opacity and each name use.
    let mut stack: Vec<String> = vec![];
    let mut head = String::new();
    let (mut opacities, mut names) = (0, 0);
    for c in css.chars() {
        match c {
            '{' => stack.push(std::mem::take(&mut head)),
            '}' => {
                let body = std::mem::take(&mut head);
                let at = stack.join(" / ");
                if body.contains("opacity:0") {
                    opacities += 1;
                    assert!(at.starts_with("@keyframes karb-enter-"), "{at} {{{body}}}");
                }
                if body.contains("karb-enter-") {
                    names += 1;
                    assert!(
                        at.starts_with(
                            "@media (prefers-reduced-motion:no-preference) / @supports (animation-timeline:view())"
                        ),
                        "{at} {{{body}}}"
                    );
                }
                stack.pop();
            }
            c => head.push(c),
        }
    }
    assert_eq!(opacities, 3, "{css}");
    assert_eq!(names, 4, "{css}");
}

// ---- UI primitives, gap G1: a full-width section ----

/// The rules a page gets, once, when a section is `width: full`: the measure
/// moves from `main` to its sections, a full section has none, and what is
/// in it keeps the page's gutter, as margin, or as padding for a box.
fn full_width(page: &str, narrow: &str) -> String {
    [
        format!(
            "main{{max-inline-size:none;padding-inline:0;--page-gutter:max(var(--space-inset-card),calc((100% - {page})/2 + var(--space-inset-card)))}}"
        ),
        "main>section{margin-inline:var(--page-gutter)}".to_owned(),
        format!(
            r#"main>section[data-width="narrow"]{{margin-inline:max(var(--page-gutter),calc((100% - {narrow})/2))}}"#
        ),
        r#"main>section[data-width="full"]{margin-inline:0}"#.to_owned(),
        r#"main>section[data-width="full"]>*{margin-inline:var(--page-gutter)}"#.to_owned(),
        r#"main>section[data-width="full"]>.l-box{margin-inline:0;padding-inline:var(--page-gutter)}"#
            .to_owned(),
    ]
    .concat()
}

const UNDER_HEADER: &str = "main{padding-block-start:0}";
const JOINS_NEXT: &str = "main>section:nth-of-type(1){margin-block-end:0}";
/// A page that ends on a painted band runs into the footer.
const INTO_FOOTER: &str = "main{padding-block-end:0}";
const SECOND_ENDS: &str = "main>section:nth-of-type(2){margin-block-end:0}";
const GAP_M: &str = r#"section[data-gap="m"]>.block{margin-block-end:1rem}"#;
const NARROW: &str = r#"section[data-width="narrow"]{max-inline-size:40rem;margin-inline:auto}"#;

#[tokio::test]
async fn a_full_width_section_emits_its_rules_once() {
    let boxed = json!({"id": "hero-box", "type": "box", "props": {"backdrop": "/static/samples/room.svg"},
        "style": {"surface": "inverse", "scrim": "strong", "pad": "l"}, "children": [text("n1")]});
    let mut d = doc(
        json!({"gap": "m", "width": "full"}),
        json!({"width": "full"}),
        None,
    );
    d["sections"][0]["blocks"][0] = boxed;
    let t = setup(d).await;
    let html = t.html().await;
    assert!(
        html.contains(
            r#"<section data-gap="m" data-width="full"><div id="hero-box" class="block l l-box""#
        ),
        "{html}"
    );
    assert_eq!(html.matches(r#" data-width="full">"#).count(), 2);
    let css = page_style(&html).unwrap();
    let rules = full_width("56rem", "40rem");
    assert!(css.starts_with(&format!("{rules}{GAP_M}")), "{css}");
    assert_eq!(css.matches("--page-gutter:").count(), 1, "{css}");
    assert_eq!(css.matches(r#"[data-width="full"]>.l-box"#).count(), 1);
    // The box keeps its own rules; the last full rule outranks its inline pad.
    assert!(
        css.contains(r#".l-box[data-pad="l"]{padding-block:1.25rem;padding-inline:1.25rem}"#),
        "{css}"
    );
    // A narrow section on the same page keeps today's rule beside the new one.
    let t = setup(doc(
        json!({"width": "full"}),
        json!({"width": "narrow"}),
        None,
    ))
    .await;
    let html = t.html().await;
    assert_eq!(page_style(&html).unwrap(), format!("{rules}{NARROW}"));
}

#[tokio::test]
async fn a_page_without_full_width_emits_nothing_new() {
    // Today's steps give today's bytes.
    let t = setup(doc(json!({"gap": "m"}), json!({"width": "narrow"}), None)).await;
    let html = t.html().await;
    assert_eq!(page_style(&html).unwrap(), format!("{GAP_M}{NARROW}"));
    for new in ["main", "--page-gutter", "full"] {
        assert!(!page_style(&html).unwrap().contains(new), "{new}");
    }
    // The step adds its attribute and its rules to a page, nothing else.
    let plain = setup(doc(json!({}), json!({}), None)).await;
    let plain = plain.html().await;
    assert!(page_style(&plain).is_none());
    let full = setup(doc(json!({"width": "full"}), json!({}), None)).await;
    let full = full.html().await;
    let style = format!(
        "\n<style data-page-style>{}</style>",
        full_width("56rem", "40rem")
    );
    assert_eq!(full.matches(&style).count(), 1, "{full}");
    assert_eq!(
        full.replace(&style, "")
            .replace(r#"<section data-width="full">"#, "<section>"),
        plain
    );
}

#[tokio::test]
async fn full_width_follows_the_sites_own_widths() {
    let t = setup(doc(json!({"width": "full"}), json!({}), None)).await;
    t.set_theme(json!({"scales": {"width": {"narrow": 30, "page": 70}}}))
        .await;
    let html = t.html().await;
    assert_eq!(page_style(&html).unwrap(), full_width("70rem", "30rem"));
    // The frame's own measure moved with it, so both follow one value.
    assert!(html.contains("max-width: 70rem"), "{html}");
}

/// What a binary without the step does with a stored page that holds it.
/// The step "wider" stands in for `full` on an older binary: the public
/// page shows the section on the page's measure with everything else it
/// had, and an edit of that page is refused until the step is cleared
/// (`karb pages unfull`, run before going back).
#[tokio::test]
async fn a_width_step_this_binary_does_not_know_shows_on_the_measure_and_refuses_edits() {
    let t = setup(doc(
        json!({"band": "muted", "gap": "m", "width": "narrow"}),
        json!({}),
        None,
    ))
    .await;
    let wider = "UPDATE site_page SET data = json_set(data, '$.doc.sections[0].width', 'wider')";
    let done = sqlx::query(wider).execute(&t.state.pool).await.unwrap();
    assert_eq!(done.rows_affected(), 1);
    let html = t.html().await;
    assert!(
        html.contains(r#"<section class="band" data-band="muted" data-gap="m">"#),
        "{html}"
    );
    assert!(!html.contains("data-width"), "{html}");
    assert_eq!(page_style(&html), Some(&*format!("{GAP_M}{UNDER_HEADER}")));
    let (id, version): (String, i64) = sqlx::query_as("SELECT id, version FROM site_page")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let ops = json!([{"op": "style", "id": "b1", "style": {"space_after": "l"}}]);
    let input = json!({"page_id": id, "version": version, "ops": ops});
    let refused = t.state.commands.run(&t.admin, "page.change", input).await;
    let e = format!("{:?}", refused.unwrap_err());
    assert!(
        e.contains("stored page corrupt") && e.contains("wider"),
        "{e}"
    );
}

#[test]
fn a_width_step_no_rule_knows_writes_nothing() {
    use karb_core::site::theme::ThemeSettings;
    use karb_server::style::{StyleUse, node_css};
    let scales = ThemeSettings::default().scales();
    let wider = StyleUse::Section {
        key: "width",
        step: "wider",
    };
    assert_eq!(node_css(&scales, &[wider]), "");
}

#[test]
fn every_block_template_has_its_id_and_the_block_class() {
    let path = format!(
        "{}/tests/fixtures/golden/every_block.html",
        env!("CARGO_MANIFEST_DIR")
    );
    let html = std::fs::read_to_string(path).unwrap();
    karb_modules::install_catalogue();
    let catalogue = karb_core::site::blocks::builtin_blocks();
    let mut seen = 0;
    for def in catalogue
        .iter()
        .filter(|b| b.slot == karb_core::site::blocks::Slot::Page)
    {
        for v in def.variants.iter() {
            let id = format!("{}-{}", def.type_, v.id);
            let Some(at) = html.find(&format!(r#"id="{id}""#)) else {
                continue;
            };
            let tag_start = html[..at].rfind('<').unwrap();
            let tag = &html[tag_start..at + html[at..].find('>').unwrap()];
            assert!(
                tag.contains(r#"class="block"#) || tag.contains(r#"class="block "#),
                "{id}: {tag}"
            );
            seen += 1;
        }
    }
    assert!(seen > 20, "{seen} block variants found");
}

#[tokio::test]
async fn two_sites_with_different_scales_render_differently_and_pass_contrast() {
    let page = doc(
        json!({"gap": "m"}),
        json!({"gap": "m"}),
        Some(json!({"space_after": "l"})),
    );
    let a = setup(page.clone()).await;
    let b = setup(page).await;
    a.set_theme(json!({})).await;
    // Larger steps stay in order above m and l, within their ranges.
    let own = json!({"scales": {"space": {"m": 2, "l": 2.25, "xl": 2.5, "2xl": 2.75, "3xl": 5}, "radius": {"card": 1.5},
        "screen": {"tablet": 36}, "type": {"display": 4.5}}});
    b.set_theme(own.clone()).await;
    let (ha, hb) = (a.html().await, b.html().await);
    assert_ne!(ha, hb);
    assert!(hb.contains("margin-block-end:2rem") && hb.contains("margin-block-end:2.25rem"));
    assert!(hb.contains("--radius-card:1.5rem") && hb.contains("4.5rem"));
    for t in [theme(json!({})), theme(own.clone())] {
        let t: karb_core::site::theme::ThemeSettings = serde_json::from_value(t).unwrap();
        assert!(t.derive().unwrap().all_pass());
    }
    let cookie = b.login().await;
    let mut req = Request::post("/v1/theme/derive")
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .header(axum::http::header::COOKIE, cookie)
        .body(Body::from(theme(own).to_string()))
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo("127.0.0.1:1".parse::<SocketAddr>().unwrap()));
    let res = b.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["verdict"]["pass"], true);
}

impl T {
    async fn login(&self) -> String {
        let body = json!({"username": "admin", "password": self.password}).to_string();
        let req = Request::post("/v1/auth/login")
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::NO_CONTENT);
        let c = res.headers()[axum::http::header::SET_COOKIE]
            .to_str()
            .unwrap();
        c.split(';').next().unwrap().to_owned()
    }
}

// ---- Steps on a node (#670 package 1): a text node's size ----

fn sized(id: &str, type_: &str, size: Option<&str>) -> Value {
    let props = match type_ {
        "button" => json!({"label": "دکمه", "href": "/"}),
        _ => json!({"text": "نوشته"}),
    };
    let mut b = json!({"id": id, "type": type_, "props": props});
    if let Some(size) = size {
        b["style"] = json!({"size": size});
    }
    b
}

#[tokio::test]
async fn a_size_step_emits_one_rule_for_its_block() {
    let doc = json!({"sections": [{"blocks": [
        sized("h", "heading", Some("lg")),
        sized("p", "paragraph", Some("sm")),
        sized("b", "button", Some("xl")),
        {"id": "bx", "type": "box", "props": {}, "children": [sized("n", "heading", Some("md"))]}]}]});
    let t = setup(doc).await;
    t.set_theme(json!({})).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    for (id, step) in [("h", "lg"), ("p", "sm"), ("b", "xl"), ("n", "md")] {
        let rule = format!("{{font-size:var(--font-size-{step});overflow-wrap:anywhere}}");
        let at = css.find(&format!("[id=\"{id}\"]{rule}"));
        assert!(at.is_some(), "{id}: {css}");
        assert_eq!(
            css.matches(&format!("[id=\"{id}\"]")).count(),
            1,
            "{id}: {css}"
        );
    }
    assert_eq!(css.matches("font-size:").count(), 4, "{css}");
}

#[tokio::test]
async fn a_fluid_size_follows_the_sites_own_value() {
    let doc = json!({"sections": [{"blocks": [
        sized("h", "heading", Some("2xl")),
        sized("d", "heading", Some("display"))]}]});
    let t = setup(doc).await;
    t.set_theme(json!({})).await;
    let css = page_style(&t.html().await).unwrap().to_owned();
    assert!(
        css.contains("{font-size:clamp(1.5rem, 4vw, 2.5rem);overflow-wrap:anywhere}"),
        "{css}"
    );
    let plain = karb_core::site::theme::ThemeSettings::default()
        .scales()
        .type_
        .steps;
    assert!(
        css.contains(&format!("{{font-size:{};", plain.display.as_str())),
        "{css}"
    );
    t.set_theme(json!({"scales": {"type": {"2xl": 3.5, "display": 4.5}}}))
        .await;
    let css = page_style(&t.html().await).unwrap().to_owned();
    assert!(
        css.contains("{font-size:clamp(1.5rem, 4vw, 3.5rem);"),
        "{css}"
    );
    assert!(css.contains("4.5rem);overflow-wrap:anywhere}"), "{css}");
}

#[tokio::test]
async fn a_page_without_size_emits_nothing_new() {
    let plain = json!({"sections": [{"blocks": [
        sized("h", "heading", None), sized("p", "paragraph", None), sized("b", "button", None)]}]});
    let t = setup(plain).await;
    t.set_theme(json!({})).await;
    let html = t.html().await;
    assert!(!html.contains("overflow-wrap:anywhere}"), "{html}");
    assert!(!html.contains("2xl"), "{html}");
    let css = page_style(&html).unwrap_or("");
    assert!(
        !css.contains("font-size:") && !css.contains("[id="),
        "{css}"
    );
}

#[test]
fn size_css_uses_logical_properties_only() {
    let scales = karb_core::site::theme::ThemeSettings::default().scales();
    let steps = ["sm", "md", "lg", "xl", "2xl", "display"];
    let mut uses = vec![];
    for step in steps {
        uses.push(karb_server::style::StyleUse::Block {
            id: "b1",
            key: "size",
            step,
        });
        uses.push(karb_server::style::StyleUse::Nested {
            id: "n1",
            key: "size",
            step,
        });
    }
    let css = karb_server::style::node_css(&scales, &uses);
    assert_eq!(css.matches("font-size:").count(), 12, "{css}");
    for bad in [
        "left", "right", "-top", "top:", "bottom", "margin:", "{width:", ";width:", "height",
    ] {
        assert!(!css.contains(bad), "{bad} in {css}");
    }
    assert!(!css.contains('<'), "{css}");
    // A viewport unit only inside a font size's clamp: the two fluid steps,
    // on a top-level and a nested block.
    assert_eq!(css.matches("vw").count(), 4, "{css}");
    assert_eq!(css.matches("{font-size:clamp(").count(), 4, "{css}");
    // A step no rule knows writes nothing.
    let unknown = [karb_server::style::StyleUse::Block {
        id: "b1",
        key: "size",
        step: "9xl",
    }];
    assert_eq!(karb_server::style::node_css(&scales, &unknown), "");
}

// ---- Steps on a node: the style reader ----

/// A box with a pad, holding a heading with a size and a space after.
fn mixed() -> Value {
    json!({"sections": [{"band": "muted", "gap": "m", "blocks": [
        {"id": "bx", "type": "box", "props": {}, "style": {"pad": "xl", "surface": "tone-2"},
            "children": [{"id": "h", "type": "heading", "props": {"text": "تیتر"},
                "style": {"size": "lg", "space_after": "l"}}]}]}]})
}

async fn rewrite(t: &T, path: &str, value: &str) {
    let done = sqlx::query("UPDATE site_page SET data = json_set(data, ?, ?)")
        .bind(format!("$.doc.{path}"))
        .bind(value)
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 1);
}

#[tokio::test]
async fn a_stored_style_with_one_unread_key_keeps_the_rest_on_the_public_page() {
    let t = setup(mixed()).await;
    t.set_theme(json!({})).await;
    let before = t.html().await;
    // A key a later version wrote, beside keys this version reads.
    rewrite(&t, "sections[0].blocks[0].style.glow", "soft").await;
    assert_eq!(t.html().await, before, "the unknown key alone is dropped");
    rewrite(&t, "sections[0].blocks[0].children[0].style.size", "9xl").await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    assert!(!css.contains("font-size:"), "{css}");
    // The heading keeps its space after; the box keeps its pad and its tone.
    assert!(css.contains("margin-block-end:"), "{css}");
    assert!(
        html.contains(r#"data-pad="xl""#) && html.contains(r#"data-band="tone-2""#),
        "{html}"
    );
}

#[tokio::test]
async fn a_step_this_binary_does_not_know_keeps_the_rest_and_refuses_no_public_page() {
    // A later binary's steps, as an older one meets them.
    let t = setup(mixed()).await;
    t.set_theme(json!({})).await;
    rewrite(&t, "sections[0].band", "tone-9").await;
    rewrite(&t, "sections[0].blocks[0].style.surface", "blend-7").await;
    rewrite(&t, "sections[0].blocks[0].children[0].style.size", "3xl").await;
    let html = t.html().await;
    // The section is plain and keeps its gap; the box keeps its pad.
    assert!(html.contains(r#"<section data-gap="m">"#), "{html}");
    assert!(html.contains(r#"data-pad="xl""#), "{html}");
    for gone in ["tone-9", "blend-7", "3xl", "data-band=\""] {
        assert!(!html.contains(gone), "{gone}");
    }
    let css = page_style(&html).unwrap();
    assert!(
        css.contains("margin-block-end:") && !css.contains("font-size:"),
        "{css}"
    );
}

#[tokio::test]
async fn no_write_path_stores_a_style_this_binary_cannot_read() {
    let t = setup(mixed()).await;
    let (id, version): (String, i64) = sqlx::query_as("SELECT id, version FROM site_page")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let stored = || async {
        let (data, v): (String, i64) = sqlx::query_as("SELECT data, version FROM site_page")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        (data, v)
    };
    let before = stored().await;
    let bad_styles = [
        json!({"glow": "soft"}),
        json!({"size": "9xl"}),
        json!({"size": "2rem"}),
        json!({"space_after": "l", "tint": "#ff0000"}),
        // A style that is no set of keys at all.
        json!("big"),
    ];
    let heading = |style: &Value| json!({"id": "n1", "type": "heading", "props": {"text": "نو"}, "style": style});
    for (i, bad) in bad_styles.iter().enumerate() {
        // The generic save: the page schema allows no key it does not list.
        let mut doc = mixed();
        doc["sections"][0]["blocks"][0]["children"][0]["style"] = bad.clone();
        let page = json!({"slug": "a", "title": "t", "published": true, "doc": doc});
        let save = json!({"id": id, "version": version, "data": page});
        let ops = [
            json!([{"op": "style", "id": "h", "style": bad}]),
            json!([{"op": "add", "parent": "bx", "node": heading(bad)}]),
            json!([{"op": "add", "parent": "section-1", "node": heading(bad)}]),
        ];
        let mut runs = vec![("page.update", save)];
        for o in ops {
            runs.push((
                "page.change",
                json!({"page_id": id, "version": version, "ops": o}),
            ));
        }
        for (n, (command, input)) in runs.into_iter().enumerate() {
            let out = t.state.commands.run(&t.admin, command, input).await;
            assert!(out.is_err(), "style {i}, write {n} ({command}) stored it");
        }
        assert_eq!(stored().await, before, "style {i}");
    }
    // A wrap never carries a style of its own making into the page.
    let wrap = json!([{"op": "wrap", "ids": ["bx"], "node": {"id": "w1", "type": "box", "props": {}, "style": {"glow": "soft"}}}]);
    let input = json!({"page_id": id, "version": version, "ops": wrap});
    assert!(
        t.state
            .commands
            .run(&t.admin, "page.change", input)
            .await
            .is_err()
    );
    assert_eq!(stored().await, before);
    // The older alias refuses it with the code `page.change` gives: only a
    // read of a stored page is lenient, never a write.
    let codes = [
        "style.unknown",
        "style.value",
        "style.value",
        "style.unknown",
        "style.value",
    ];
    for (i, bad) in bad_styles.iter().enumerate() {
        let input = json!({"page_id": id, "version": version, "block": heading(bad)});
        let e = t
            .state
            .commands
            .run(&t.admin, "page.add_block", input)
            .await;
        let e = format!("{:?}", e.unwrap_err());
        assert!(
            e.contains("/block/style") && e.contains(codes[i]),
            "style {i}: {e}"
        );
        assert_eq!(stored().await, before, "style {i}");
    }
    // A style that reads is added as written.
    let good = heading(&json!({"size": "lg", "space_after": "l"}));
    let input = json!({"page_id": id, "version": version, "block": good});
    t.state
        .commands
        .run(&t.admin, "page.add_block", input)
        .await
        .unwrap();
    let doc: Value = serde_json::from_str(&stored().await.0).unwrap();
    let added = &doc["doc"]["sections"][1]["blocks"][0];
    assert_eq!(added["style"], json!({"space_after": "l", "size": "lg"}));
}

// ---- UI primitives, motion 5-1: a sequence ----

/// A section whose stack `s1` sequences three texts that rise.
fn sequence_section(id: &str, sequence: Option<&str>) -> Value {
    let children: Vec<Value> = (1..=3)
        .map(|n| {
            let mut t = text(&format!("{id}-{n}"));
            t["style"] = json!({"enter": "rise"});
            t
        })
        .collect();
    let mut stack = json!({"id": id, "type": "stack", "props": {}, "children": children});
    if let Some(step) = sequence {
        stack["style"] = json!({"sequence": step});
    }
    json!({"blocks": [stack]})
}

#[tokio::test]
async fn the_first_section_opens_on_the_clock_and_the_rest_by_scrolling() {
    let t = setup(json!({"sections": [
        sequence_section("s1", Some("calm")),
        sequence_section("s2", Some("quick")),
    ]}))
    .await;
    let html = t.html().await;
    assert!(html.contains(r#"data-sequence-open="calm""#), "{html}");
    assert!(html.contains(r#"data-sequence="quick""#), "{html}");
    assert_eq!(html.matches(r#" data-sequence-open=""#).count(), 1);
    let css = page_style(&html).unwrap();
    let open = r#".l[data-sequence-open="calm"]>.block"#;
    for want in [
        // On the clock in every browser: the name is declared outside `@supports`.
        r#"@media (prefers-reduced-motion:no-preference){.l[data-sequence-open]>.block[id="s1-2"]{animation:karb-enter-rise var(--motion-base) ease-out both;animation-timeline:auto}}"#
            .to_owned(),
        format!("{open}:nth-child(2){{animation-delay:var(--motion-base)}}"),
        format!("{open}:nth-child(n+5){{animation-delay:calc(4 * var(--motion-base))}}"),
        r#".l[data-sequence="quick"]>.block:nth-child(3){animation-range-start:entry 30%}"#
            .to_owned(),
        r#".l[data-sequence="quick"]>.block:nth-child(n+5){animation-range-start:entry 60%}"#
            .to_owned(),
    ] {
        assert!(css.contains(&want), "{want} in {css}");
    }
    // The end of a scrolled entrance never moves, and the sequence rules
    // come after the entrances they change.
    assert!(!css.contains("animation-range-end"));
    assert!(css.find(".l[data-sequence").unwrap() > css.find("animation:karb-enter-rise").unwrap());
}

#[tokio::test]
async fn a_sequence_without_motion_writes_no_rule_and_a_page_without_one_is_unchanged() {
    let with = setup(json!({"sections": [sequence_section("s1", Some("calm"))]})).await;
    let without = setup(json!({"sections": [sequence_section("s1", None)]})).await;
    let without_html = without.html().await;
    assert!(!without_html.contains("data-sequence"), "{without_html}");
    with.set_theme(json!({"motion": "none"})).await;
    without.set_theme(json!({"motion": "none"})).await;
    assert_eq!(
        page_style(&with.html().await),
        page_style(&without.html().await)
    );
}

/// The whole opening of a page's first section, in milliseconds: the last
/// block's wait (the largest multiple of a motion duration in the rules of
/// `step`) plus one entrance, at the site's `fast` and `base`.
fn opening_ms(css: &str, step: &str, fast: u32, base: u32) -> u32 {
    let at = format!(r#".l[data-sequence-open="{step}"]>.block"#);
    let fifth = format!("{at}:nth-child(n+5){{animation-delay:calc(");
    let rule = &css[css.find(&fifth).expect("the fifth wait") + fifth.len()..];
    let (waits, rest) = rule.split_once(" * var(--motion-").unwrap();
    let wait = if rest.starts_with("fast") { fast } else { base };
    waits.parse::<u32>().unwrap() * wait + base
}

#[tokio::test]
async fn the_whole_opening_stays_within_three_seconds_at_any_speed_a_site_may_set() {
    let d = karb_core::theme::scale::data();
    let motion = d.ranges.iter().find(|f| f.id == "motion").expect("motion");
    let ms = |id: &str, top: bool| {
        let step = motion.steps.iter().find(|s| s.id == id).expect(id);
        (if top { step.max } else { step.min }) as u32
    };
    let t = setup(json!({"sections": [sequence_section("s1", Some("quick"))]})).await;
    let calm = setup(json!({"sections": [sequence_section("s1", Some("calm"))]})).await;
    for top in [false, true] {
        let (fast, base) = (ms("fast", top), ms("base", top));
        for (site, step) in [(&t, "quick"), (&calm, "calm")] {
            site.set_theme(json!({"scales": {"motion": {"fast": fast, "base": base}}}))
                .await;
            let html = site.html().await;
            // A base of zero is a site without motion: nothing opens.
            if base == 0 {
                assert!(!page_style(&html).unwrap_or("").contains("animation"));
                continue;
            }
            assert!(html.contains(&format!("--motion-base:{base}ms")), "{step}");
            let whole = opening_ms(page_style(&html).unwrap(), step, fast, base);
            assert!(whole <= 3000, "{step} at {fast}/{base}: {whole} ms");
        }
    }
}

// ---- UI primitives: a connector ----

/// A section holding one container of `kind` with `style` and three texts.
fn joined(id: &str, kind: &str, style: Value) -> Value {
    let children: Vec<Value> = (1..=3).map(|n| text(&format!("{id}-{n}"))).collect();
    json!({"blocks": [{"id": id, "type": kind, "props": {}, "style": style, "children": children}]})
}

#[tokio::test]
async fn a_connector_runs_down_or_across_with_the_blocks() {
    let t = setup(json!({"sections": [
        joined("g1", "grid", json!({"columns": {"base": "1", "tablet": "3"}, "connector": "line"})),
        joined("s1", "stack", json!({"direction": "row", "connector": "dashed"})),
    ]}))
    .await;
    let html = t.html().await;
    for want in [
        r#"data-connector="line" data-rail="down" data-rail-tablet="across""#,
        r#"data-connector="dashed" data-rail="across""#,
    ] {
        assert!(html.contains(want), "{want} in {html}");
    }
    let css = page_style(&html).unwrap();
    for want in [
        r#".l[data-rail="down"]{border-block-start:0;padding-block-start:0;border-inline-start:2px var(--connector) var(--color-border-strong);padding-inline-start:var(--space-gap-stack)}"#,
        r#".l[data-rail="across"]{border-inline-start:0;padding-inline-start:0;border-block-start:2px var(--connector) var(--color-border-strong);padding-block-start:var(--space-gap-stack)}"#,
        r#".l[data-rail-tablet="across"]{"#,
        r#".l[data-connector="dashed"]{--connector:dashed}"#,
    ] {
        assert!(css.contains(want), "{want} in {css}");
    }
    for side in ["left", "right", "border-top", "border-bottom"] {
        assert!(!css.contains(side), "{side} in {css}");
    }
}

#[tokio::test]
async fn a_page_without_a_connector_gets_no_rail() {
    let t = setup(json!({"sections": [joined("g1", "grid", json!({"columns": "3"}))]})).await;
    let html = t.html().await;
    assert!(
        !html.contains("data-connector") && !html.contains("data-rail"),
        "{html}"
    );
}

#[tokio::test]
async fn a_connector_value_outside_the_two_words_is_refused_on_create() {
    let t = setup(json!({"sections": []})).await;
    for style in [
        json!({"connector": "dotted"}),
        json!({"connector": "2px solid red"}),
    ] {
        let doc = json!({"sections": [joined("s1", "stack", style.clone())]});
        let page = json!({"slug": "b", "title": "t", "published": true, "doc": doc});
        let made = t
            .state
            .commands
            .run(&t.admin, "page.create", json!({"data": page}))
            .await;
        assert!(made.is_err(), "{style}");
    }
}

#[tokio::test]
async fn a_line_with_a_sequence_is_drawn_and_nothing_else_is() {
    let line = json!({"connector": "line", "sequence": "calm"});
    let dashed = json!({"connector": "dashed", "sequence": "calm"});
    let still = json!({"connector": "line"});
    for (style, drawn) in [(line.clone(), true), (dashed, false), (still, false)] {
        let t = setup(json!({"sections": [
            joined("s1", "stack", style.clone()),
            joined("s2", "stack", style.clone()),
        ]}))
        .await;
        let html = t.html().await;
        let css = page_style(&html).unwrap();
        assert_eq!(css.contains("karb-rail-down"), drawn, "{style} {css}");
        if drawn {
            // The first section's on the clock, outside `@supports`; the
            // next by scrolling, inside it. Both for screens with motion only.
            let gate = "@media screen and (prefers-reduced-motion:no-preference){";
            assert!(
                css.contains(&format!(
                    "{gate}.l[data-connector=\"line\"][data-sequence-open]"
                )),
                "{css}"
            );
            assert!(css.contains(&format!("{gate}@supports (animation-timeline:view()){{.l[data-connector=\"line\"][data-sequence]")), "{css}");
            t.set_theme(json!({"motion": "none"})).await;
            let html = t.html().await;
            let css = page_style(&html).unwrap();
            assert!(
                !css.contains("karb-rail") && !css.contains("transparent"),
                "{css}"
            );
            assert!(css.contains(".l[data-rail=\"down\"]{"), "{css}");
        }
    }
}

/// The page's own style for two sections with these settings.
async fn joins(first: Value, second: Value) -> Option<String> {
    let t = setup(doc(first, second, None)).await;
    page_style(&t.html().await).map(str::to_owned)
}

#[tokio::test]
async fn neighbouring_sections_of_one_band_touch() {
    let css = joins(json!({"band": "brand"}), json!({"band": "brand"})).await;
    assert_eq!(
        css,
        Some(format!(
            "{UNDER_HEADER}{INTO_FOOTER}{JOINS_NEXT}{SECOND_ENDS}"
        ))
    );
}

#[tokio::test]
async fn bands_of_two_colours_touch_and_a_light_band_keeps_its_room() {
    let css = joins(json!({"band": "brand"}), json!({"band": "muted"})).await;
    assert_eq!(
        css,
        Some(format!(
            "{UNDER_HEADER}{INTO_FOOTER}{JOINS_NEXT}{SECOND_ENDS}"
        ))
    );
    // `light` is the page's own colour: nothing to close before or after it.
    let css = joins(json!({"band": "brand"}), json!({"band": "light"})).await;
    assert_eq!(css.as_deref(), Some(UNDER_HEADER));
    let css = joins(json!({"band": "light"}), json!({"band": "light"})).await;
    assert_eq!(css, None);
}

#[tokio::test]
async fn bands_join_only_on_the_screens_that_show_both() {
    // A light section ends the page, so only the two bands can join.
    let mut page = doc(
        json!({"band": "brand"}),
        json!({"band": "brand", "hide_below": "tablet"}),
        None,
    );
    page["sections"]
        .as_array_mut()
        .unwrap()
        .push(json!({"band": "light", "blocks": [text("b5")]}));
    let t = setup(page).await;
    let css = page_style(&t.html().await).map(str::to_owned).unwrap();
    let want = format!("{UNDER_HEADER}@media (min-width:40rem){{{JOINS_NEXT}}}");
    assert!(css.contains(&want), "{css}");
    assert!(!css.contains(INTO_FOOTER), "{css}");
}

#[tokio::test]
async fn the_page_opens_with_the_first_section_a_screen_shows() {
    let css = joins(
        json!({"band": "brand", "hide_below": "tablet"}),
        json!({"band": "light"}),
    )
    .await
    .unwrap();
    let want = format!("@media (min-width:40rem){{{UNDER_HEADER}}}");
    assert!(css.ends_with(&want), "{css}");
}

#[tokio::test]
async fn scroll_drift_is_written_only_where_a_block_asks_for_it() {
    // Still wherever it cannot move: inside the reduced-motion and the support gates, both.
    let mut d = moving_doc(false);
    d["sections"][1]["blocks"][0]["style"] = json!({"scroll": "drift"});
    let plain = setup(moving_doc(false)).await.html().await;
    let plain = page_style(&plain).unwrap().to_owned();
    let t = setup(d).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap();
    let b3 = r#"section>.block[id="b3"]"#;
    let drift = format!(
        "@keyframes karb-scroll-drift{{from{{translate:0 max(calc(-4 * var(--motion-distance)),calc(-1 * var(--space-gap-section)))}}to{{translate:0 min(calc(4 * var(--motion-distance)),var(--space-gap-section))}}}}@media (prefers-reduced-motion:no-preference){{@supports (animation-timeline:view()){{{b3}{{animation:karb-scroll-drift linear both;animation-timeline:view();animation-range:cover 0% cover 100%}}}}}}"
    );
    assert_eq!(css, format!("{plain}{drift}"), "{css}");
    assert!(!plain.contains("karb-scroll-drift"));
    // Slower than the page, in words: the page carries a block upwards, so at the start of
    // its crossing the block stands ABOVE its place (a negative translate) and at the end
    // BELOW it (a positive one); the other way round it would run faster than the page.
    let (from, to) = css.split_once("to{translate:0 ").unwrap();
    assert!(from.ends_with("from{translate:0 max(calc(-4 * var(--motion-distance)),calc(-1 * var(--space-gap-section)))}"), "{css}");
    assert!(
        to.starts_with("min(calc(4 * var(--motion-distance)),var(--space-gap-section))}"),
        "{css}"
    );
    // And never further than the gap under a block (seen in a browser: at the largest distance a
    // site may set, a block reached 3 to 7 px into the next one where the gap is small).
    assert!(css.contains("var(--space-gap-section)"));
}

/// A held scene: one box with two entering blocks, in a section that holds it.
fn held_doc(hold: Option<&str>) -> Value {
    let mut scene = json!({"id": "scene", "type": "box", "props": {}, "children": [
        {"id": "h1", "type": "heading", "props": {"text": "تیتر", "level": 2}, "style": {"enter": "fade"}},
        {"id": "p1", "type": "text", "props": {"markdown": "متن"}, "style": {"enter": "rise"}}]});
    scene["style"] = json!({});
    let mut section = json!({"blocks": [scene]});
    if let Some(h) = hold {
        section["hold"] = json!(h);
    }
    json!({"sections": [section, {"blocks": [text("after")]}]})
}

#[tokio::test]
async fn a_held_scene_is_written_once_and_each_entering_block_plays_its_share() {
    let plain = setup(held_doc(None)).await;
    let plain_html = plain.html().await;
    assert!(!plain_html.contains("data-hold") && !plain_html.contains("karb-hold"));
    let t = setup(held_doc(Some("short"))).await;
    let html = t.html().await;
    assert!(html.contains(r#"<section data-hold="short">"#), "{html}");
    let css = page_style(&html).unwrap();
    // Only where its motion plays: motion wanted, scroll timelines supported, a screen at least
    // the tablet screen wide and as tall.
    assert!(
        css.contains("@media (prefers-reduced-motion:no-preference) and (min-width:")
            && css.contains(") and (min-height:")
            && css.contains("{@supports (animation-timeline:view()){section[data-hold]{view-timeline:--karb-hold block;display:flex;flex-direction:column}"),
        "{css}"
    );
    for want in [
        "section[data-hold]{view-timeline:--karb-hold block;display:flex;flex-direction:column}",
        r#"section[data-hold="short"]{min-block-size:200svh}"#,
        // Stuck by its bottom edge, at the end of its section, a screen high under the header:
        // a scene that fits is held, a taller one scrolls on until its bottom meets the screen's.
        "section[data-hold]>.block{position:sticky;inset-block-end:0;margin-block-start:auto;min-block-size:calc(100svh - var(--stay-offset,0px))}",
        // The first entering block plays as the scene arrives, so a tall scene's top is never
        // gone before it is finished; the rest share the held stretch.
        r#"section[data-hold] .block[id="h1"]{animation-timeline:--karb-hold;animation-range:entry 50% entry 100%}"#,
        r#"section[data-hold] .block[id="p1"]{animation-timeline:--karb-hold;animation-range:contain 0% contain 100%}"#,
        // Keyboard focus (not a mouse press, not a text field) lets the scene go and ends the entrances.
        "section[data-hold]:has(:focus-visible:not(input,textarea,select)){min-block-size:0}",
        "section[data-hold]:has(:focus-visible:not(input,textarea,select))>.block{position:static}",
        "section[data-hold]:has(:focus-visible) .block{animation:none}",
    ] {
        assert!(css.contains(want), "{want} in {css}");
    }
    // Only the step the page uses, once.
    assert!(!css.contains("300svh"));
    assert_eq!(css.matches("view-timeline:--karb-hold").count(), 1);
}

#[tokio::test]
async fn a_held_scene_on_a_site_without_motion_is_an_ordinary_section() {
    let t = setup(held_doc(Some("long"))).await;
    t.set_theme(json!({"motion": "none"})).await;
    let html = t.html().await;
    let css = page_style(&html).unwrap_or("");
    assert!(
        !css.contains("karb-hold") && !css.contains("sticky"),
        "{css}"
    );
}
