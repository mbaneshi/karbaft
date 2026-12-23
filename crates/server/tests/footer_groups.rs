//! The `footer` settings group: the grouped footer (spec
//! 2026-12-23-ui-shape-footer-and-menu-groups).
//! `web/dashboard/e2e-site/footer-groups.spec.ts` proves the layout.

use axum::{Router, body::Body, http::Request};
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
use minijinja::context;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

struct Site {
    app: Router,
    state: AppState,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

/// A password made at run time: nothing secret is written in the source.
fn password() -> String {
    format!("p{}-long-enough", std::process::id())
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let owner = Ctx::system(
        create_user(&state.pool, "admin", &password(), "admin")
            .await
            .unwrap(),
    );
    Site {
        app,
        state,
        owner,
        _dir: dir,
    }
}

async fn run(s: &Site, command: &str, input: Value) -> Value {
    s.state
        .commands
        .run(&s.owner, command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn try_save(s: &Site, group: &str, value: Value) -> Result<(), String> {
    let version = s.state.settings.get(group).await.unwrap().1;
    let input = json!({"group": group, "value": value, "version": version});
    s.state
        .commands
        .run(&s.owner, "settings.update", input)
        .await
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

async fn save(s: &Site, group: &str, value: Value) {
    try_save(s, group, value)
        .await
        .unwrap_or_else(|e| panic!("{group}: {e}"));
}

async fn get(s: &Site, uri: &str) -> String {
    let res = s
        .app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), 200, "{uri}");
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn footer_of(page: &str) -> &str {
    let at = page.find("<footer").expect("a footer");
    &page[at..at + page[at..].find("</footer>").unwrap()]
}

fn full() -> Value {
    json!({
        "groups": true,
        "address": "شیراز، خیابان نمونه",
        "phone": "071 3200-0000",
        "hours": [{"days": "شنبه تا چهارشنبه", "hours": "۹ تا ۱۳"}],
        "link_groups": [{"title": "بیماران", "links": [{"label": "نوبت‌دهی", "href": "/nobat"}]}],
        "social": [{"network": "instagram", "href": "https://instagram.com/sample"}]
    })
}

#[tokio::test]
async fn off_or_empty_the_page_is_byte_for_byte_todays() {
    let s = site().await;
    for variant in ["simple", "columns"] {
        save(
            &s,
            "chrome",
            json!({"footer_variant": variant, "footer_note": "یادداشت"}),
        )
        .await;
        save(&s, "footer", json!({})).await;
        let today = get(&s, "/").await;
        assert!(!today.contains("site-footer-groups"));
        let mut off = full();
        off["groups"] = json!(false);
        for value in [
            off,
            json!({"groups": true}),
            json!({"groups": true, "link_groups": [{"title": "خالی"}]}),
        ] {
            save(&s, "footer", value.clone()).await;
            assert_eq!(get(&s, "/").await, today, "{variant} {value}");
        }
    }
}

#[tokio::test]
async fn the_grouped_footer_keeps_the_note_the_links_the_seal_and_the_privacy_link() {
    let s = site().await;
    run(
        &s,
        "page.create",
        json!({"data": {"slug": "privacy", "title": "حریم خصوصی", "published": true,
                                          "doc": {"sections": []}}}),
    )
    .await;
    save(
        &s,
        "chrome",
        json!({
            "footer_note": "یادداشت پانویس",
            "footer_links": [{"label": "قوانین", "href": "/rules"}],
            "footer_enamad_id": "12345", "footer_enamad_code": "AbCdEf1234567890"
        }),
    )
    .await;
    save(&s, "footer", full()).await;
    let page = get(&s, "/").await;
    let footer = footer_of(&page);
    for part in [
        "site-footer-groups",
        "یادداشت پانویس",
        "href=\"/rules\"",
        "href=\"/privacy\"",
        "trustseal.enamad.ir/?id=12345",
        "mbaneshi.ir",
        "href=\"/admin/\"",
        "<address>شیراز، خیابان نمونه</address>",
        "href=\"tel:07132000000\"",
        "<dt>شنبه تا چهارشنبه</dt><dd>۹ تا ۱۳</dd>",
        ">بیماران</h2>",
        "href=\"/nobat\"",
        "rel=\"noopener\">اینستاگرام</a>",
    ] {
        assert!(footer.contains(part), "{part} missing: {footer}");
    }
    // Only links: nothing is loaded from a social network.
    assert!(!footer.contains("src=\"https://instagram") && !footer.contains("<iframe"));
}

#[tokio::test]
async fn only_a_phone_number_draws_one_short_group() {
    let s = site().await;
    save(
        &s,
        "footer",
        json!({"groups": true, "phone": "071 3200 0000"}),
    )
    .await;
    let page = get(&s, "/").await;
    let footer = footer_of(&page);
    assert!(
        footer.contains("<h2>تماس</h2><p><a href=\"tel:07132000000\">"),
        "{footer}"
    );
    assert!(!footer.contains("<address>") && !footer.contains("fg-social"));
}

/// An older program has no `footer` group: it reads the same chrome row and
/// ignores the other one, so its pages are the pages without it.
#[tokio::test]
async fn an_older_program_sees_the_site_as_it_was() {
    let s = site().await;
    save(
        &s,
        "chrome",
        json!({"footer_variant": "columns", "footer_enamad_id": "1", "footer_enamad_code": "AbCdEf1234567890"}),
    )
    .await;
    let today = get(&s, "/").await;
    let chrome = || async {
        sqlx::query_scalar::<_, String>(r#"SELECT value FROM settings WHERE "group" = 'chrome'"#)
            .fetch_one(&s.state.pool)
            .await
            .unwrap()
    };
    let row = chrome().await;
    save(&s, "footer", full()).await;
    assert_eq!(chrome().await, row);
    assert_ne!(get(&s, "/").await, today);
    sqlx::query(
        r#"UPDATE settings SET "group" = 'unknown_to_this_program' WHERE "group" = 'footer'"#,
    )
    .execute(&s.state.pool)
    .await
    .unwrap();
    assert_eq!(get(&s, "/").await, today);
}

#[tokio::test]
async fn persian_arabic_and_english() {
    let s = site().await;
    let home = run(&s, "page.create", json!({"data": {"slug": "home", "title": "خانه", "published": true,
                   "doc": {"sections": [{"blocks": [{"id": "h1", "type": "text", "props": {"markdown": "سلام"}}]}]}}}))
        .await["id"].as_str().unwrap().to_owned();
    save(
        &s,
        "languages",
        json!({"base": "fa", "enabled": ["ar", "en"]}),
    )
    .await;
    save(
        &s,
        "site",
        json!({"name": "نمونه", "tagline": "", "primary_color": "#16235A", "show_tagline": true}),
    )
    .await;
    save(&s, "chrome", json!({})).await;
    save(&s, "footer", full()).await;
    let hours = footer_of(&get(&s, "/").await).to_owned();
    for part in [
        ">نشانی</h2>",
        ">ساعت کاری</h2>",
        ">صفحه‌ها</h2>",
        ">شبکه‌های اجتماعی</h2>",
    ] {
        assert!(hours.contains(part), "{part}: {hours}");
    }
    for (lang, address, group, link, days, title) in [
        (
            "en",
            "Sample Street",
            "Patients",
            "Booking",
            "Sat to Wed",
            ">Address</h2>",
        ),
        (
            "ar",
            "شارع العينة",
            "المرضى",
            "حجز",
            "السبت إلى الأربعاء",
            ">العنوان</h2>",
        ),
    ] {
        let fields = run_fields(&s, lang).await;
        let mut text = serde_json::Map::new();
        for (path, base) in fields {
            let to = match base.as_str() {
                "شیراز، خیابان نمونه" => address,
                "بیماران" => group,
                "نوبت‌دهی" => link,
                "شنبه تا چهارشنبه" => days,
                other => other,
            };
            text.insert(path, to.into());
        }
        for (target, fields) in [
            (("settings", "site"), json!({"name": "Sample"})),
            (("settings", "chrome"), json!({})),
            (("settings", "footer"), Value::Object(text)),
            (
                ("page", home.as_str()),
                json!({"title": "Home", "block:h1/markdown": "Hello"}),
            ),
        ] {
            run(
                &s,
                "translation.set",
                json!({"target_type": target.0, "target_id": target.1,
                "lang": lang, "fields": fields, "published": true}),
            )
            .await;
        }
        let page = get(&s, &format!("/{lang}")).await;
        let footer = footer_of(&page);
        for part in [
            address,
            group,
            link,
            days,
            title,
            &format!("href=\"/{lang}/nobat\""),
        ] {
            assert!(footer.contains(part), "{lang} {part}: {footer}");
        }
    }
}

/// The footer's translatable fields, as `(path, base text)`.
async fn run_fields(s: &Site, _lang: &str) -> Vec<(String, String)> {
    let mut conn = s.state.pool.acquire().await.unwrap();
    karb_core::translation::base_fields(&mut conn, "settings", "footer")
        .await
        .unwrap()
}

#[tokio::test]
async fn the_limits_are_refused_with_their_field() {
    let s = site().await;
    let link = json!({"label": "پیوند", "href": "/x"});
    let group = json!({"title": "دسته", "links": [link]});
    for (value, field) in [
        (
            json!({"link_groups": vec![group.clone(); 4]}),
            "/link_groups",
        ),
        (
            json!({"link_groups": [{"title": "دسته", "links": vec![link.clone(); 7]}]}),
            "/link_groups/0/links",
        ),
        (
            json!({"link_groups": [{"title": "https://a.example", "links": []}]}),
            "/link_groups/0/title",
        ),
        (
            json!({"hours": vec![json!({"days": "د", "hours": "س"}); 8]}),
            "/hours",
        ),
        (
            json!({"social": [{"network": "instagram", "href": "https://example.com/a"}]}),
            "/social/0/href",
        ),
        (
            json!({"social": [{"network": "telegram", "href": "https://t.me/"}]}),
            "/social/0/href",
        ),
        (
            json!({"social": [{"network": "telegram", "href": "https://t.me.example.com/a"}]}),
            "/social/0/href",
        ),
        (
            json!({"social": [{"network": "telegram", "href": "https://t.me/a"}, {"network": "telegram", "href": "https://t.me/b"}]}),
            "/social/1/network",
        ),
        (json!({"phone": "call us"}), "/phone"),
        (json!({"seal": "x"}), "seal"),
    ] {
        let error = try_save(&s, "footer", value.clone())
            .await
            .expect_err(&value.to_string());
        assert!(error.contains(field), "{value}: {error}");
    }
}

#[tokio::test]
async fn a_persian_or_arabic_phone_number_is_shown_as_typed_and_dialled_in_latin_digits() {
    let s = site().await;
    for (typed, dialled) in [
        ("۰۷۱۳۲۲۲۲۲۲۲", "tel:07132222222"),
        ("٠٧١-٣٢٢٢ ٢٢٢٢", "tel:07132222222"),
    ] {
        save(&s, "footer", json!({"groups": true, "phone": typed})).await;
        let page = get(&s, "/").await;
        let footer = footer_of(&page);
        assert!(footer.contains(&format!("href=\"{dialled}\"")), "{footer}");
        assert!(footer.contains(typed), "{footer}");
    }
}

/// The mark is a template global of a sample site (`sample_site`); a value of
/// the same name in the context reads the same way in the template.
#[tokio::test]
async fn a_sample_site_shows_the_number_and_dials_nothing() {
    let s = site().await;
    let footer = |sample: bool| {
        let ctx = context! {
            sample_site => sample,
            site => context! { name => "نمونه" },
            block => context! { variant => "simple", props => context! {} },
            menu => Vec::<String>::new(),
            links => Vec::<String>::new(),
            fg => context! { phone => "071 3200 0000", tel => "tel:07132000000" },
        };
        s.state.renderer.render("blocks/footer.html", ctx).unwrap()
    };
    let real = footer(false);
    assert!(real.contains("href=\"tel:07132000000\""), "{real}");
    let sample = footer(true);
    assert!(sample.contains("071 3200 0000"), "{sample}");
    assert!(
        !sample.contains("tel:") && !sample.contains("sms:"),
        "{sample}"
    );
}
