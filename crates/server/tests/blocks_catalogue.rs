//! Rangnameh R2: the block catalogue renders on the public site. Every
//! block type × every variant renders its fixture; v1 pages render as
//! before; sections take bands; header and footer are configurable slots.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config, site::all_blocks};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (app, cookie, dir)
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, String) {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let req = match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn create_page(app: &Router, cookie: &str, data: Value) -> (StatusCode, String) {
    call(
        app,
        "POST",
        "/v1/entities/page",
        Some(cookie),
        Some(json!({"data": data})),
    )
    .await
}

/// The footer links the privacy notice only once this page is published.
async fn publish_privacy(app: &Router, cookie: &str) {
    let doc = json!({"sections": []});
    let page = json!({"slug": "privacy", "title": "حریم خصوصی", "published": true, "doc": doc});
    let (s, body) = create_page(app, cookie, page).await;
    assert!(s.is_success(), "{body}");
}

async fn set_chrome(app: &Router, cookie: &str, value: Value) -> (StatusCode, String) {
    let (_, got) = call(app, "GET", "/v1/settings/chrome", Some(cookie), None).await;
    let got: Value = serde_json::from_str(&got).unwrap();
    call(
        app,
        "PUT",
        "/v1/settings/chrome",
        Some(cookie),
        Some(json!({"value": value, "version": got["version"]})),
    )
    .await
}

/// One section per block type, one block per variant, with the fixture.
fn catalogue_page() -> Value {
    let sections: Vec<Value> = all_blocks()
        .iter()
        .filter(|b| b.slot == karb_core::site::Slot::Page)
        .map(|b| {
            let blocks: Vec<Value> = b
                .variants
                .iter()
                .map(|v| {
                    json!({"id": format!("{}-{}", b.type_.replace('_', "-"), v.id),
                           "type": b.type_, "variant": v.id, "props": b.fixture()})
                })
                .collect();
            json!({"blocks": blocks})
        })
        .collect();
    json!({"slug": "catalogue", "title": "بلوک‌ها", "published": true, "doc": {"sections": sections}})
}

#[tokio::test]
async fn every_block_and_variant_renders_its_fixture() {
    karb_core::site::node::write_look_in_tests();
    let (app, c, _d) = setup().await;
    let (s, body) = create_page(&app, &c, catalogue_page()).await;
    assert!(s.is_success(), "{s} {body}");
    let (s, html) = call(&app, "GET", "/catalogue", None, None).await;
    assert_eq!(s, StatusCode::OK);
    // A marker from each fixture shows once per variant.
    for (needle, n) in [
        ("کلینیک دندان‌پزشکی نمونه", 3), // hero × 3
        ("هزینهٔ روشن", 3),              // cards × 3
        ("محیطی آرام برای کودکان", 2),  // image_text
        ("اتاق درمان شمارهٔ یک", 2),     // image
        ("فضای کلینیک", 2),             // gallery
        ("از ۳ میلیون تومان", 2),       // services
        ("دکتر سارا نمونه", 4),         // team
        ("برای اولین بار از دندان‌پزشکی نترسیدم.", 2),
        ("آیا بیمه می‌پذیرید؟", 2),           // faq
        ("۹ تا ۱۳ و ۱۶ تا ۲۰", 2),           // hours
        ("مسیریابی روی نقشه", 2),            // contact
        ("پیام در بله", 4),                  // actions × 2 + contact × 2
        ("سفید کردن دندان در دو جلسه", 2),   // before/after
        ("هنوز نوشته‌ای منتشر نشده است.", 2), // posts, none yet
        ("درخواست نوبت", 2),                 // form × 2
    ] {
        assert_eq!(html.matches(needle).count(), n, "{needle}");
    }
    // Variant markup.
    for class in [
        "hero hero-split",
        "hero-plain",
        "prose lead",
        "cards cards-list",
        "split split-end",
        "figure figure-wide",
        "gallery gallery-scroll",
        "price-list",
        "team team-list",
        "quotes-big",
        "faq-open",
        "<details>",
        "hours-compact",
        "contact contact-split",
        "actions actions-inline",
        "ba ba-stacked",
        "lead lead-compact",
        "cards-strip",
    ] {
        assert!(html.contains(class), "{class}");
    }
    // Accessibility guarantees: one h1, every image has alt text, tap-to-call.
    assert_eq!(html.matches("<h1").count(), 3, "one h1 per hero variant");
    // (The site icon beside the name in the header and footer is decorative:
    // its link already reads as the site name.)
    for img in html.split("<img ").skip(1) {
        let tag = &img[..img.find('>').unwrap()];
        if tag.starts_with("class=\"brand-mark\"") {
            continue;
        }
        assert!(!tag.contains("alt=\"\""), "empty alt: {tag}");
        assert!(tag.contains("alt=\""), "no alt: {tag}");
    }
    assert!(html.contains("href=\"tel:02100000000\""));
    // Contact phone numbers are dialable (separators removed).
    assert!(html.contains("href=\"tel:02100000000\""));
    assert!(html.contains("<bdi dir=\"ltr\">021-00000000</bdi>"));
    // No block adds script (the effects budget is for decoration only).
    let main = &html[html.find("<main").unwrap()..html.find("</main>").unwrap()];
    assert!(!main.contains("<script"));
}

#[tokio::test]
async fn a_v1_page_renders_unchanged() {
    let (app, c, _d) = setup().await;
    let page = json!({"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "h", "type": "hero", "props": {"title": "سلام", "cta_label": "بیا", "cta_href": "#c"}}]},
        {"blocks": [{"id": "c", "type": "cards", "props": {"items": [{"title": "یک"}]}}]}
    ]}});
    let (s, _) = create_page(&app, &c, page).await;
    assert!(s.is_success());
    // One published post, so the automatic menu carries its blog link (#188).
    let post = json!({"slug": "p", "title": "نوشته", "body": "متن", "published": true});
    let (s, _) = call(
        &app,
        "POST",
        "/v1/entities/post",
        Some(&c),
        Some(json!({"data": post})),
    )
    .await;
    assert!(s.is_success());
    let (_, html) = call(&app, "GET", "/", None, None).await;
    // (Each block's outer element is an anchor by its id since #188: the
    // hero's `#c` link above now reaches the cards block.)
    assert!(html.contains("<section><div id=\"h\" class=\"block hero\"><h1>سلام</h1>"));
    assert!(html.contains("<section><div id=\"c\" class=\"block\">"));
    assert!(html.contains("<div class=\"cards\"><div class=\"card\"><h3>یک</h3></div></div>"));
    // The menu bar and footer (icon and name link home; the footer repeats the menu).
    let brand = "<a class=\"brand\" href=\"/\">";
    assert!(html.contains(&format!(
        "<nav class=\"site-nav\" aria-label=\"اصلی\"><span class=\"nav-edge\" aria-hidden=\"true\"></span>{brand}"
    )));
    assert!(
        html.contains("<a href=\"/blog\">وبلاگ</a><button type=\"button\" class=\"mode-switch\"")
    );
    assert!(html.contains(&format!("<footer class=\"site-footer\">{brand}")));
    assert!(html.contains(
        "<a href=\"/blog\">وبلاگ</a><a href=\"/admin/\">ورود مدیر</a></nav><p class=\"footer-credit\">"
    ));
    // The stored page keeps its v1 shape (no variant or band written).
    let (_, list) = call(&app, "GET", "/v1/entities/page", Some(&c), None).await;
    assert!(!list.contains("\"variant\""));
    assert!(!list.contains("\"band\""));
}

#[tokio::test]
async fn sections_take_bands_and_spacing() {
    let (app, c, _d) = setup().await;
    let page = json!({"slug": "x", "title": "x", "published": true, "doc": {"sections": [
        {"band": "brand", "spacing": "loose", "blocks": [{"id": "t", "type": "text", "props": {"markdown": "متن"}}]}
    ]}});
    let (s, body) = create_page(&app, &c, page).await;
    assert!(s.is_success(), "{body}");
    let (_, html) = call(&app, "GET", "/x", None, None).await;
    assert!(html.contains("<section class=\"band\" data-band=\"brand\" data-space=\"loose\">"));

    let bad = json!({"slug": "y", "title": "y", "published": true, "doc": {"sections": [
        {"band": "neon", "blocks": []}
    ]}});
    let (s, _) = create_page(&app, &c, bad).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn unknown_variant_and_missing_alt_are_refused() {
    let (app, c, _d) = setup().await;
    let page = json!({"slug": "x", "title": "x", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "h", "type": "hero", "variant": "fancy", "props": {"title": "x"}}]}
    ]}});
    let (s, body) = create_page(&app, &c, page).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("block.variant"), "{body}");

    let page = json!({"slug": "y", "title": "y", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "g", "type": "gallery", "props": {"items": [{"image_src": "/a.png", "image_alt": ""}]}}]}
    ]}});
    let (s, body) = create_page(&app, &c, page).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.contains("/items/0/image_alt"), "{body}");
}

/// The footer always ends with the privacy link, so a menu or an owner's
/// footer link to the same page (the packs ship one) is not drawn again.
#[tokio::test]
async fn the_footer_links_privacy_once() {
    let (app, c, _d) = setup().await;
    publish_privacy(&app, &c).await;
    for variant in ["simple", "columns"] {
        let (s, body) = set_chrome(
            &app,
            &c,
            json!({
                "menu": [{"label": "خدمات", "href": "/services"}, {"label": "حریم خصوصی", "href": "/privacy"}],
                "footer_variant": variant,
                "footer_links": [{"label": "حریم خصوصی", "href": "/privacy"}, {"label": "قوانین", "href": "/terms"}]
            }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{body}");
        let (_, html) = call(&app, "GET", "/", None, None).await;
        let footer = &html[html.find("<footer").unwrap()..];
        assert_eq!(footer.matches("href=\"/privacy\"").count(), 1, "{variant}");
        assert!(footer.contains("<a href=\"/services\">خدمات</a><a href=\"/terms\">قوانین</a><a href=\"/privacy\">حریم خصوصی</a>"), "{variant}: {footer}");
        // The header's menu keeps the owner's own entry.
        let header = &html[..html.find("<footer").unwrap()];
        assert!(
            header.contains("<a href=\"/privacy\">حریم خصوصی</a>"),
            "{variant}"
        );
    }
}

#[tokio::test]
async fn header_and_footer_slots_are_configurable() {
    let (app, c, _d) = setup().await;
    publish_privacy(&app, &c).await;
    let (s, body) = set_chrome(
        &app,
        &c,
        json!({
            "header_variant": "centered",
            "menu": [{"label": "خدمات", "href": "/services"}, {"label": "تماس", "href": "/contact"}],
            "header_cta_label": "نوبت",
            "header_cta_href": "tel:02100000000",
            "footer_variant": "columns",
            "footer_note": "از ۱۳۹۰ در خدمت شما",
            "footer_links": [{"label": "قوانین", "href": "/terms"}, {"label": "تماس", "href": "/contact"}]
        }),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let (_, html) = call(&app, "GET", "/", None, None).await;
    assert!(html.contains("site-nav site-nav-centered"));
    assert!(html.contains("<a href=\"/services\">خدمات</a><a href=\"/contact\">تماس</a>"));
    assert!(
        !html.contains(">وبلاگ</a>"),
        "an explicit menu replaces the automatic one"
    );
    assert!(html.contains("<a class=\"btn\" href=\"tel:02100000000\">نوبت</a>"));
    assert!(html.contains("site-footer site-footer-columns"));
    assert!(html.contains("از ۱۳۹۰ در خدمت شما"));
    // The footer repeats the menu; a footer link the menu has is not doubled.
    let footer = &html[html.find("<footer").unwrap()..];
    assert!(footer.contains("<a href=\"/services\">خدمات</a><a href=\"/contact\">تماس</a><a href=\"/terms\">قوانین</a><a href=\"/privacy\">حریم خصوصی</a>"));
    assert_eq!(footer.matches("/contact").count(), 1);
    // The 404 page wears the same chrome.
    let (s, html) = call(&app, "GET", "/nope", None, None).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert!(html.contains("site-nav-centered"));

    // Half a button, an unsafe link and an unknown variant are refused.
    let (s, _) = set_chrome(&app, &c, json!({"header_cta_label": "x"})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = set_chrome(
        &app,
        &c,
        json!({"menu": [{"label": "x", "href": "javascript:alert(1)"}]}),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = set_chrome(&app, &c, json!({"header_variant": "mega"})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn footer_shows_the_enamad_seal_once_set() {
    let (app, c, _d) = setup().await;
    let seal = "<a referrerpolicy=\"origin\" target=\"_blank\" href=\"https://trustseal.enamad.ir/?id=9182242&amp;Code=AbCdEf0123456789xyz\"><img referrerpolicy=\"origin\" src=\"https://trustseal.enamad.ir/logo.aspx?id=9182242&amp;Code=AbCdEf0123456789xyz\" alt=\"نماد اعتماد الکترونیکی\" style=\"cursor:pointer\" code=\"AbCdEf0123456789xyz\"></a>";
    // Not set: no seal.
    let (_, html) = call(&app, "GET", "/", None, None).await;
    assert!(!html.contains("trustseal.enamad.ir"), "{html}");

    for variant in ["simple", "columns"] {
        let (s, body) = set_chrome(
            &app,
            &c,
            json!({
                "footer_variant": variant,
                "footer_enamad_id": "9182242",
                "footer_enamad_code": "AbCdEf0123456789xyz"
            }),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{body}");
        let (_, html) = call(&app, "GET", "/", None, None).await;
        let footer = &html[html.find("<footer").unwrap()..html.find("</footer>").unwrap()];
        assert!(footer.contains(seal), "{variant}: {footer}");
        assert_eq!(footer.matches("trustseal.enamad.ir/?id=").count(), 1);
    }

    // A bad id, a bad code, or only one of the two is refused.
    for bad in [
        json!({"footer_enamad_id": "91a82242", "footer_enamad_code": "AbCdEf0123456789"}),
        json!({"footer_enamad_id": "1234567890123", "footer_enamad_code": "AbCdEf0123456789"}),
        json!({"footer_enamad_id": "", "footer_enamad_code": "AbCdEf0123456789"}),
        json!({"footer_enamad_id": "9182242", "footer_enamad_code": "short"}),
        json!({"footer_enamad_id": "9182242", "footer_enamad_code": "AbCdEf0123456789\"><x"}),
        json!({"footer_enamad_id": "9182242"}),
        json!({"footer_enamad_code": "AbCdEf0123456789"}),
    ] {
        let (s, body) = set_chrome(&app, &c, bad.clone()).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {body}");
    }
}

#[tokio::test]
async fn footer_shows_the_developer_credit_unless_hidden() {
    let (app, c, _d) = setup().await;
    let credit = "<p class=\"footer-credit\">طراحی و توسعه: <a href=\"https://mbaneshi.ir\" rel=\"noopener\"><bdi dir=\"ltr\">mbaneshi.ir</bdi></a></p></footer>";
    // On by default, in both variants, on every page (404 included).
    let (_, html) = call(&app, "GET", "/", None, None).await;
    assert!(html.contains(credit), "{html}");
    let (_, html) = call(&app, "GET", "/nope", None, None).await;
    assert!(html.contains(credit), "{html}");
    let (s, body) = set_chrome(&app, &c, json!({"footer_variant": "columns"})).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let (_, html) = call(&app, "GET", "/", None, None).await;
    assert!(html.contains(credit), "{html}");
    assert_eq!(html.matches("https://mbaneshi.ir").count(), 1);

    // The owner can hide it.
    for variant in ["simple", "columns"] {
        let (s, body) = set_chrome(
            &app,
            &c,
            json!({"footer_variant": variant, "footer_credit_hidden": true}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{body}");
        let (_, html) = call(&app, "GET", "/", None, None).await;
        assert!(!html.contains("footer-credit\">"), "{variant}: {html}");
        assert!(!html.contains("mbaneshi.ir"), "{variant}: {html}");
    }
    let (s, _) = set_chrome(&app, &c, json!({"footer_credit_hidden": "yes"})).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn posts_block_lists_newest_posts_with_jalali_dates() {
    let (app, c, _d) = setup().await;
    for (slug, at) in [
        ("a", "2026-12-01T08:00:00Z"),
        ("b", "2026-12-08T08:00:00Z"),
        ("c", "2026-11-01T08:00:00Z"),
    ] {
        let (s, _) = call(
            &app,
            "POST",
            "/v1/entities/post",
            Some(&c),
            Some(
                json!({"data": {"slug": slug, "title": format!("نوشته {slug}"), "body": "متن",
                                 "published": true, "published_at": at}}),
            ),
        )
        .await;
        assert!(s.is_success());
    }
    let page = json!({"slug": "news", "title": "خبر", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "p", "type": "posts", "props": {"title": "تازه‌ها", "count": 2}}]}
    ]}});
    let (s, _) = create_page(&app, &c, page).await;
    assert!(s.is_success());
    let (_, html) = call(&app, "GET", "/news", None, None).await;
    let b = html.find("نوشته b").unwrap();
    let a = html.find("نوشته a").unwrap();
    assert!(b < a, "newest first");
    assert!(!html.contains("نوشته c"), "count limits the list");
    assert!(html.contains("<time datetime=\"2026-12-08\">۱۷ آذر ۱۴۰۵</time>"));
}

/// The blog's list and a post, as a visitor gets them. The day stands in a frame of its own: without
/// it a title that ends in a Latin word pulls the day's number in front of that word. The list
/// breaks a long web address, so the page stays as wide as the phone.
#[tokio::test]
async fn the_blog_and_a_post_show_day_summary_and_way_back() {
    let (app, c, _d) = setup().await;
    let post = json!({"data": {"slug": "phone", "title": "ده نکته برای خرید iPhone",
        "body": "<!--excerpt: خلاصهٔ کوتاه -->\nمتن اصلی نوشته",
        "published": true, "published_at": "2026-12-08T08:00:00Z"}});
    let (s, _) = call(&app, "POST", "/v1/entities/post", Some(&c), Some(post)).await;
    assert!(s.is_success());
    let day = "<time datetime=\"2026-12-08\">۱۷ آذر ۱۴۰۵</time>";

    let (_, list) = call(&app, "GET", "/blog", None, None).await;
    assert!(list.contains(&format!("<bdi>{day}</bdi>")), "{list}");
    assert!(list.contains("<p class=\"muted\">خلاصهٔ کوتاه</p>"));
    assert!(list.contains("<ul class=\"post-list prose\">"));
    assert!(list.contains(".prose { overflow-wrap: break-word; }"));

    let (_, post) = call(&app, "GET", "/blog/phone", None, None).await;
    assert!(post.contains(day), "{post}");
    assert!(post.contains("متن اصلی نوشته"));
    let article = &post[post.find("<article").unwrap()..post.find("</article>").unwrap()];
    assert!(!article.contains("excerpt") && !article.contains("خلاصهٔ کوتاه"));
    assert!(
        article.contains("href=\"/blog\""),
        "the way back to the list"
    );
}

/// The strip is a plain list of short points: one item each, no card surface.
#[tokio::test]
async fn cards_strip_is_a_plain_list_of_short_points() {
    let (app, c, _d) = setup().await;
    let page = json!({"slug": "strip", "title": "نوار", "published": true, "doc": {"sections": [{"blocks": [
        {"id": "trust", "type": "cards", "variant": "strip", "props": {"items": [
            {"title": "میزبانی ایرانی"},
            {"title": "پشتیبان روزانه", "body": "هر شب"},
            {"title": "گواهی امن"}
        ]}}
    ]}]}});
    let (s, body) = create_page(&app, &c, page).await;
    assert!(s.is_success(), "{s} {body}");
    let (s, html) = call(&app, "GET", "/strip", None, None).await;
    assert_eq!(s, StatusCode::OK);
    let start = html
        .find("<ul class=\"cards-strip\"")
        .expect("strip rendered");
    let end = html[start..].find("</ul>").unwrap() + start;
    let strip = &html[start..end];
    assert_eq!(strip.matches("<li>").count(), 3, "{strip}");
    for title in ["میزبانی ایرانی", "پشتیبان روزانه", "گواهی امن"]
    {
        assert!(
            strip.contains(&format!("<strong>{title}</strong>")),
            "{title} in {strip}"
        );
    }
    assert!(strip.contains("<span>هر شب</span>"), "{strip}");
    assert!(!strip.contains("class=\"card\""), "{strip}");
}

/// The first list under `key`, wherever the answer holds it.
fn served<'a>(v: &'a Value, key: &str) -> Option<&'a Vec<Value>> {
    match v {
        Value::Object(o) => match o.get(key).and_then(Value::as_array) {
            Some(list) => Some(list),
            None => o.values().find_map(|x| served(x, key)),
        },
        Value::Array(a) => a.iter().find_map(|x| served(x, key)),
        _ => None,
    }
}

/// A page of every block in `defs`: each variant with the type's first
/// example, as the browser tests `looks` and `scales` make it.
fn page_of(defs: &[Value]) -> Value {
    let sections: Vec<Value> = defs
        .iter()
        .map(|d| {
            let t = d["type"].as_str().unwrap();
            let blocks: Vec<Value> = d["variants"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    let id = format!("{}-{}", t.replace('_', "-"), v["id"].as_str().unwrap());
                    json!({"id": id, "type": t, "variant": v["id"], "props": d["fixtures"][0]})
                })
                .collect();
            json!({"blocks": blocks})
        })
        .collect();
    json!({"slug": "offered", "title": "t", "published": true, "doc": {"sections": sections}})
}

/// With the look written, the served block list names the badge too, and a
/// page of every offered block is stored (`only_read.rs` has the same test
/// for the release that only reads it).
#[tokio::test]
async fn every_offered_block_can_be_stored_once_the_look_is_written() {
    karb_core::site::node::write_look_in_tests();
    let (app, c, _d) = setup().await;
    let (s, body) = call(&app, "GET", "/v1/modules", Some(&c), None).await;
    assert_eq!(s, StatusCode::OK);
    let modules: Value = serde_json::from_str(&body).unwrap();
    let defs = served(&modules, "x-blocks").expect("the served block list");
    let types: Vec<&str> = defs.iter().filter_map(|d| d["type"].as_str()).collect();
    assert!(types.contains(&"badge"), "{types:?}");
    let (s, body) = create_page(&app, &c, page_of(defs)).await;
    assert!(s.is_success(), "{s} {body}");
    let kept = served(&modules, "x-blocks-kept").expect("the kept block list");
    assert!(kept.is_empty(), "{kept:?}");
}
