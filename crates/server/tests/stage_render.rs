//! The `stage` block (#670): several device frames stood on one stage as a
//! fan, the middle one in front; one picture to a screen reader; no script.

#![allow(dead_code)] // the scaffold is shared with the theme tests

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
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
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

/// The page's own style: what `node_css` wrote.
fn page_style(html: &str) -> String {
    let from = html.find("data-page-style").expect("a page style");
    let to = html[from..].find("</style>").expect("its end") + from;
    html[from..to].to_owned()
}

fn frame(id: &str, label: &str) -> Value {
    json!({"id": id, "type": "frame", "variant": "phone", "props": {"label": label},
        "children": [{"id": format!("{id}-img"), "type": "image",
            "props": {"image_src": "/static/samples/room.svg", "image_alt": label}}]})
}

fn stage(children: Vec<Value>) -> Value {
    json!({"id": "scene", "type": "stage", "props": {"label": "پنج سایت نمونه"}, "children": children})
}

fn page(children: Vec<Value>) -> Value {
    json!({"sections": [{"blocks": [stage(children)]}]})
}

fn five() -> Vec<Value> {
    (1..=5)
        .map(|i| frame(&format!("f{i}"), &format!("نمونهٔ {i}")))
        .collect()
}

fn ds(html: &str) -> Vec<i32> {
    // Only the markup of the page: the rules also name `data-d`.
    let body = html.split("<body").nth(1).unwrap_or(html);
    body.split("data-d=\"")
        .skip(1)
        .filter_map(|r| r.split('"').next()?.parse().ok())
        .collect()
}

#[tokio::test]
async fn five_frames_stand_as_one_labelled_group_each_frame_keeping_its_own_label() {
    let t = setup(page(five())).await;
    let html = t.html().await;
    assert!(
        html.contains(r#"class="block l l-stage" data-count="5""#),
        "{html}"
    );
    // The described `arrange` reaches the page; a page that leaves it out stands as a fan.
    assert!(
        html.contains(r#"data-mid="2" data-arrange="fan""#),
        "{html}"
    );
    assert_eq!(ds(&html), vec![-2, -1, 0, 1, 2], "the middle one is d 0");
    // The frames are inside the hidden floor, in reading order.
    let at = html
        .find(r#"<div class="stage-floor" role="group" aria-label="پنج سایت نمونه">"#)
        .expect("the hidden floor");
    assert!(html[at..].contains("stage-item"), "{html}");
    let stage_html = &html[html.find("l-stage").unwrap()..html.rfind("</main>").unwrap()];
    assert!(!stage_html.contains("<script"), "no script of its own");
}

#[tokio::test]
async fn two_and_four_frames_still_stand_and_only_frames_up_to_five_are_drawn() {
    let two = setup(page(five().into_iter().take(2).collect()))
        .await
        .html()
        .await;
    assert_eq!(
        ds(&two),
        vec![-1, 0],
        "the later of the two central ones is in front"
    );
    let four = setup(page(five().into_iter().take(4).collect()))
        .await
        .html()
        .await;
    assert_eq!(ds(&four), vec![-2, -1, 0, 1]);
    // Not a frame: left out. More than five: the first five.
    let mut many = five();
    many.push(frame("f6", "ششم"));
    many.insert(
        1,
        json!({"id": "intruder", "type": "heading", "props": {"text": "نباید بیاید", "level": 2}}),
    );
    let html = setup(page(many)).await.html().await;
    assert_eq!(ds(&html), vec![-2, -1, 0, 1, 2]);
    assert!(
        !html.contains("نباید بیاید"),
        "a heading is not drawn on a stage"
    );
    assert!(!html.contains("ششم"), "a sixth frame is not drawn");
}

#[tokio::test]
async fn the_rules_are_logical_below_the_tablet_screen_one_frame_and_the_entrance_is_gated() {
    let t = setup(page(five())).await;
    let css = page_style(&t.html().await);
    assert!(
        css.contains("inset-inline-start:calc(39.5% + var(--d) * 17.5%)"),
        "{css}"
    );
    assert!(css.contains(".stage-floor:dir(rtl){--s:-1}"), "{css}");
    for physical in [
        "left:",
        "right:",
        "margin-left",
        "margin-right",
        "padding-left",
        "padding-right",
    ] {
        let stage_rules: String = css
            .split('}')
            .filter(|r| r.contains("stage"))
            .collect::<Vec<_>>()
            .join("}");
        assert!(
            !stage_rules.contains(physical),
            "{physical} in {stage_rules}"
        );
    }
    // In a full-width section it is as wide as the screen allows, up to 72rem.
    assert!(
        css.contains(
            r#"main>section[data-width="full"]>.block.l-stage{inline-size:min(100cqi - 2 * var(--space-inset-card),72rem)"#
        ),
        "{css}"
    );
    // Below the tablet screen the stage is a snapping row, upright, the middle frame first.
    assert!(css.contains("scroll-snap-type:inline mandatory"), "{css}");
    assert!(
        css.contains(".l-stage .stage-item[data-d=\"0\"]{order:-1}"),
        "{css}"
    );
    assert!(
        !css.split('}')
            .any(|r| r.contains(".stage-item") && r.contains("display:none")),
        "no frame is hidden any more: {css}"
    );
    // The one entrance, only where movement is allowed.
    assert!(css.contains("@keyframes karb-stage-fan"), "{css}");
    assert!(
        css.contains("@media (prefers-reduced-motion:no-preference){.l-stage .stage-item:not([data-d=\"0\"]){animation:karb-stage-fan 700ms ease-out .35s backwards}"),
        "{css}"
    );
}

#[tokio::test]
async fn a_page_without_a_stage_carries_nothing_of_it() {
    let doc = json!({"sections": [{"blocks": [{"id": "h", "type": "heading", "props": {"text": "x", "level": 2}}]}]});
    let t = setup(doc).await;
    let html = t.html().await;
    assert!(!html.contains("l-stage") && !html.contains("karb-stage-fan"));
}

#[tokio::test]
async fn a_lone_frame_keeps_its_picture_s_own_shape() {
    let doc = json!({"sections": [{"blocks": [frame("solo", "نمونه")]}]});
    let t = setup(doc).await;
    let css = page_style(&t.html().await);
    assert!(
        css.contains(".frame-screen .media{display:block;inline-size:100%;block-size:auto;aspect-ratio:auto;border-radius:0}"),
        "{css}"
    );
}

#[tokio::test]
async fn a_frame_on_a_stage_holds_nothing_one_can_tab_to() {
    let mut frames = five();
    frames[0] = json!({"id": "f1", "type": "frame", "variant": "phone", "props": {"label": "نمونه"},
        "children": [{"id": "f1-b", "type": "button", "props": {"label": "دیدن", "href": "/work"}}]});
    let html = setup(page(frames)).await.html().await;
    // The frame's screen is inert: a link inside is neither focusable nor clickable,
    // so drawing the middle frame first never changes the order of Tab.
    assert!(html.contains(r#"class="frame-screen" inert>"#), "{html}");
}

fn choosing(choose: bool) -> Value {
    let tones = ["tone-1", "tone-2", "tone-3", "tone-4", "tone-5"];
    let frames: Vec<Value> = (0..5)
        .map(|i| {
            json!({"id": format!("f{i}"), "type": "frame", "variant": "phone",
                "props": {"label": format!("نمونهٔ {i}"), "chip": format!("چیپ {i}"),
                    "note": format!("جملهٔ {i}"), "tone": tones[i]},
                "children": [{"id": format!("f{i}-img"), "type": "image",
                    "props": {"image_src": "/static/samples/room.svg", "image_alt": "x"}}]})
        })
        .collect();
    let mut props = json!({"label": "پنج سایت"});
    if choose {
        props["choose"] = json!(true);
    }
    json!({"sections": [{"width": "full", "blocks": [
        {"id": "scene", "type": "stage", "props": props, "children": frames}]}]})
}

#[tokio::test]
async fn a_stage_without_the_option_is_the_stage_it_was() {
    let t = setup(choosing(false)).await;
    let html = t.html().await;
    for gone in [
        "stage-chips",
        "stage-ground",
        "stage-notes",
        "data-choose",
        "type=\"radio\"",
    ] {
        let body = html.split("<body").nth(1).unwrap();
        assert!(!body.contains(gone), "{gone} in the page body");
    }
}

#[tokio::test]
async fn the_chips_are_a_native_radio_group_the_middle_one_checked_and_the_tone_and_sentence_follow()
 {
    let t = setup(choosing(true)).await;
    let html = t.html().await;
    let body = html.split("<body").nth(1).unwrap();
    assert!(
        body.contains(
            r#"<fieldset class="stage-chips"><legend class="stage-sr">پنج سایت</legend>"#
        ),
        "{body}"
    );
    // Five radios, one name, the middle one checked, each chip painted in its frame's tone.
    assert_eq!(body.matches(r#"type="radio" name="scene-pick""#).count(), 5);
    assert!(
        body.contains(
            r#"<input type="radio" name="scene-pick" value="2" autocomplete="off" checked>"#
        ),
        "{body}"
    );
    assert!(
        body.contains(r#"<label class="stage-chip" data-band="tone-3">"#),
        "{body}"
    );
    // Each frame's sentence and ground wait in the page; the CSS shows the chosen one.
    assert_eq!(body.matches(r#"class="stage-note""#).count(), 5);
    assert_eq!(body.matches(r#"class="stage-ground""#).count(), 5);
    let css = page_style(&html);
    assert!(
        css.contains(r#".l-stage[data-choose]:has(input[value="3"]:checked){--k:3}"#),
        "{css}"
    );
    assert!(
        css.contains(
            r#".l-stage:has(input[value="1"]:checked) .stage-note[data-i="1"]{display:block}"#
        ),
        "{css}"
    );
    // The schemes of the tones the frames name are written, once each.
    assert!(
        css.contains("[data-band='tone-1']") && css.contains("[data-band='tone-5']"),
        "{css}"
    );
    // No script, and the chip's colour is a scheme, not a raw value.
    assert!(!body[..body.find("</main>").unwrap()].contains("<script"));
    // On a phone the chosen frame stands alone.
    assert!(css.contains(r#".l-stage[data-choose]:has(input[value="4"]:checked) .stage-item[data-i="4"]{display:block}"#), "{css}");
    // The others stand around the chosen one in a cycle (mod), so the fan stays whole.
    assert!(
        css.contains(
            "--d:calc(mod(var(--i) - var(--k) + var(--m) + var(--n), var(--n)) - var(--m))"
        ),
        "{css}"
    );
}

#[tokio::test]
async fn the_stripes_are_one_band_for_each_frame_in_its_tone_and_the_choice_makes_one_strong() {
    let mut doc = choosing(true);
    doc["sections"][0]["blocks"][0]["props"]["ground"] = json!("stripes");
    let html = setup(doc).await.html().await;
    let body = html.split("<body").nth(1).unwrap();
    assert!(
        body.contains(r#"<div class="stage-stripes" aria-hidden="true"><i data-band="tone-1"></i><i data-band="tone-2"></i><i data-band="tone-3"></i><i data-band="tone-4"></i><i data-band="tone-5"></i></div>"#),
        "{body}"
    );
    // The tone panels are replaced by the stripes.
    assert!(!body.contains(r#"class="stage-ground""#));
    let css = page_style(&html);
    assert!(
        css.contains(
            ".stage-stripes{position:absolute;inset:8% 0 6%;display:flex;transform:skewX(-10deg)"
        ),
        "{css}"
    );
    assert!(
        css.contains(
            r#".l-stage:has(input[value="2"]:checked) .stage-stripes i:nth-child(3){opacity:1}"#
        ),
        "{css}"
    );
    assert!(css.contains("@keyframes karb-stage-grow"), "{css}");
    // Frames that name no tone take the site's tones in order.
    let mut plain = page(five());
    plain["sections"][0]["blocks"][0]["props"]["ground"] = json!("stripes");
    let html = setup(plain).await.html().await;
    let body = html.split("<body").nth(1).unwrap();
    assert!(
        body.contains(r#"<i data-band="tone-1"></i><i data-band="tone-2"></i>"#),
        "{body}"
    );
    // Without the option: none of it.
    let none = setup(page(five())).await.html().await;
    assert!(!none.contains("stage-stripes"));
}

#[tokio::test]
async fn the_chips_swipe_on_a_phone_the_sentence_clears_the_phones_and_the_opening_has_an_order() {
    let html = setup(choosing(true)).await.html().await;
    let css = page_style(&html);
    // On a phone the chips are one row that swipes, to the screen's edges, the cut one the sign.
    assert!(css.contains(".l-stage[data-choose] .stage-chips{flex-wrap:nowrap;justify-content:flex-start;overflow-x:auto;"), "{css}");
    assert!(
        css.contains(".l-stage[data-choose] .stage-chip{flex:none}"),
        "{css}"
    );
    // The input covers its chip, so the browser scrolls the whole chip into view on focus.
    assert!(
        css.contains(".stage-chip input{position:absolute;inset:0;"),
        "{css}"
    );
    // On a wide screen the sentence starts below the outer phones.
    assert!(css.contains(".l-stage[data-choose] .stage-notes{margin-block-start:calc(var(--space-gap-stack) * 4.5)}"), "{css}");
    // The opening: the front frame lands, then the fan (delayed), then the sentence (more delayed);
    // all of it time-based, never the scroll, and only where motion is allowed.
    assert!(css.contains("@keyframes karb-stage-land"), "{css}");
    assert!(
        css.contains("animation:karb-stage-fan 700ms ease-out .35s backwards"),
        "{css}"
    );
    assert!(
        css.contains(
            ".l-stage .stage-notes{animation:karb-stage-sentence .4s ease-out .9s backwards}"
        ),
        "{css}"
    );
    let at = css.find("@keyframes karb-stage-land").unwrap();
    assert!(css[at..].contains("@media (prefers-reduced-motion:no-preference){.l-stage .stage-item[data-d=\"0\"]{animation:karb-stage-land"), "{css}");
    assert!(
        !css[at..at + 400].contains("animation-timeline"),
        "no scroll timeline in the opening"
    );
}
