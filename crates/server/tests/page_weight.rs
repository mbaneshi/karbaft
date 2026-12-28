//! The weight of a rendered page: what is counted, and when a save warns.

use karb_core::storage::{Kind as UploadKind, SITE_SUBJECT, Scope};
use karb_core::{auth::Actor, config::Config, ctx::Ctx, module::Capabilities, site::SiteModule};
use karb_server::app::build_app_with;
use karb_server::page_weight::{
    GLASS, GLASS_SURFACES, Kind, Level, PAGE_BYTES, PAGE_WEIGHT, Part, Stored, Weight, judge,
    warning, weigh, weigh_with_uploads,
};
use karb_server::render::Renderer;

const KIB: u64 = 1024;

fn sized(sizes: &'static [(&str, u64)]) -> impl Fn(&str) -> Option<Stored> {
    |url| {
        sizes
            .iter()
            .find(|(u, _)| *u == url)
            .map(|(u, bytes)| Stored {
                bytes: *bytes,
                text: (*u == "/s.css").then(|| "a{background:url('/bg.webp')}".to_owned()),
            })
    }
}

fn named(w: &Weight) -> Vec<(Kind, &str, u64)> {
    w.parts
        .iter()
        .filter(|p| !p.name.is_empty())
        .map(|p| (p.kind, p.name.as_str(), p.bytes))
        .collect()
}

#[test]
fn counts_what_the_page_names_once_and_what_a_two_pixel_phone_takes() {
    let html = concat!(
        "<link rel=\"preload\" href=\"/f.woff2\" as=\"font\">",
        "<link rel=\"stylesheet\" href=\"/s.css\">",
        "<style>@font-face{src:url(/f.woff2)} @font-face{src:url(/bold.woff2)}</style>",
        "<script>let a = '<img src=/never.png>';</script>",
        "<!-- <img src=\"/never.png\"> -->",
        "<img alt=\"a > b\" src=\"&#x2f;m&#x2f;a\" srcset=\"/m/a?w=320 320w, /m/a?w=640 640w, /m/a?w=1280 1280w\">",
        "<video poster=\"/p.jpg\"><source src=\"/v.mp4\"><source src=\"/v.webm\"></video>",
        "<img src=\"https://elsewhere.example/x.png\"><img src=\"data:image/png;base64,AA\">",
    );
    let w = weigh(
        html,
        sized(&[
            ("/f.woff2", 100),
            ("/bold.woff2", 60),
            ("/s.css", 30),
            ("/bg.webp", 7),
            ("/m/a?w=1280", 50),
            ("/p.jpg", 9),
            ("/v.mp4", 1000),
        ]),
    );
    assert_eq!(
        named(&w),
        [
            (Kind::Font, "/f.woff2", 100),
            (Kind::Css, "/s.css", 30),
            (Kind::Picture, "/bg.webp", 7),
            (Kind::Font, "/bold.woff2", 60),
            (Kind::Picture, "/m/a?w=1280", 50),
            (Kind::Picture, "/p.jpg", 9),
            (Kind::Video, "/v.mp4", 1000),
        ]
    );
    assert_eq!(w.unknown, ["https://elsewhere.example/x.png"]);
    let inline: u64 = w
        .parts
        .iter()
        .filter(|p| p.name.is_empty())
        .map(|p| p.bytes)
        .sum();
    assert_eq!(
        inline,
        html.len() as u64,
        "markup, style and script once each"
    );
}

fn page(parts: &[(Kind, &str, u64)]) -> Weight {
    Weight {
        parts: parts
            .iter()
            .map(|(kind, name, bytes)| Part {
                kind: *kind,
                name: (*name).to_owned(),
                bytes: *bytes,
            })
            .collect(),
        unknown: Vec::new(),
        glass_surfaces: 0,
    }
}

#[test]
fn a_heavy_page_is_warned_and_never_refused() {
    assert!(judge(None, &page(&[(Kind::Picture, "/a", PAGE_BYTES)])).is_empty());
    let heavy = page(&[
        (Kind::Html, "", 100 * KIB),
        (Kind::Picture, "/small", 40 * KIB),
        (Kind::Picture, "/enough", 300 * KIB),
        (Kind::Video, "/big", 700 * KIB),
    ]);
    let found = judge(None, &heavy);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, Level::Warn);
    assert_eq!(found[0].measured, PAGE_WEIGHT);
    assert_eq!(found[0].value as u64, 1140 * KIB);
    assert_eq!(found[0].limit as u64, PAGE_BYTES);
    // 116 KiB over: the smallest thing that alone brings the page under.
    assert_eq!(found[0].at.as_deref(), Some("/enough"));
    // The most that file may weigh for the page to pass.
    assert_eq!(found[0].nearest, Some((184 * KIB).to_string()));
    // Nothing alone is enough: the largest of what the owner chose.
    let huge = page(&[
        (Kind::Css, "/ours", 3000 * KIB),
        (Kind::Picture, "/a", 10 * KIB),
        (Kind::Picture, "/b", 20 * KIB),
    ]);
    let found = judge(None, &huge);
    assert_eq!(found[0].at.as_deref(), Some("/b"));
    assert_eq!(found[0].nearest, None);
}

#[test]
fn only_a_save_that_adds_weight_is_warned() {
    let was = page(&[(Kind::Video, "/v", 2 * PAGE_BYTES)]);
    assert!(judge(Some(&was), &was).is_empty());
    let lighter = page(&[(Kind::Video, "/v", PAGE_BYTES + 1)]);
    assert!(judge(Some(&was), &lighter).is_empty());
    assert_eq!(judge(Some(&lighter), &was).len(), 1);
}

#[test]
fn a_rendered_page_of_the_default_theme_is_weighed_whole_and_is_light() {
    let theme = Renderer::new(None);
    let html = include_str!("fixtures/golden/home.html");
    let w = weigh(html, |url| {
        let (bytes, _) = theme.static_file(url.strip_prefix("/static/")?)?;
        Some(Stored {
            bytes: bytes.len() as u64,
            text: String::from_utf8(bytes).ok(),
        })
    });
    for kind in [Kind::Html, Kind::Css, Kind::Script, Kind::Font] {
        assert!(w.parts.iter().any(|p| p.kind == kind), "{kind:?}");
    }
    assert!(w.unknown.is_empty(), "{:?}", w.unknown);
    println!("default home page: {} bytes", w.total());
    assert!(judge(None, &w).is_empty(), "{}", w.total());
}

#[tokio::test]
async fn an_uploaded_picture_weighs_what_the_media_route_would_send() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule)],
        Capabilities::default(),
    )
    .await
    .unwrap();
    let noise = image::RgbImage::from_fn(1600, 900, |x, y| {
        image::Rgb([(x * 7 + y) as u8, (y * 13) as u8, (x ^ y) as u8])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    noise.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let mut ids = Vec::new();
    for kind in [UploadKind::Media, UploadKind::File] {
        let file = state
            .files
            .storage
            .put_small(
                &ctx,
                SITE_SUBJECT,
                kind,
                "p.png",
                "image/png",
                png.get_ref().clone(),
            )
            .await
            .unwrap();
        ids.push(file.id);
    }
    let size = async |width: u32| -> u64 {
        let n: i64 = sqlx::query_scalar(
            "SELECT size_bytes FROM storage_variant WHERE object_id = ? AND width = ?",
        )
        .bind(&ids[0])
        .bind(width)
        .fetch_one(&state.pool)
        .await
        .unwrap();
        n as u64
    };
    let (media, private) = (&ids[0], &ids[1]);
    for (html, expected) in [
        (
            format!(
                "<img src=\"/media/{media}\" srcset=\"/media/{media}?w=320 320w, /media/{media}?w=640 640w\">"
            ),
            size(640).await,
        ),
        (format!("<img src=\"/media/{media}\">"), size(1280).await),
        (
            format!("<img src=\"/media/{media}?w=100\">"),
            size(320).await,
        ),
    ] {
        let w = weigh_with_uploads(&state.pool, &html, |_| None)
            .await
            .unwrap();
        let pictures: Vec<u64> = w
            .parts
            .iter()
            .filter(|p| p.kind == Kind::Picture)
            .map(|p| p.bytes)
            .collect();
        assert_eq!(pictures, [expected], "{html}");
    }
    // A private file is not the site's to show, so it has no public size.
    // Its owner's preview makes sizes for it too; they are not public.
    state
        .files
        .storage
        .preview_url(private, Scope::All, 320, state.clock.now())
        .await
        .unwrap();
    let html = format!("<img src=\"/media/{private}\">");
    let w = weigh_with_uploads(&state.pool, &html, |_| None)
        .await
        .unwrap();
    assert_eq!(w.unknown, [format!("/media/{private}")]);
}

#[test]
fn many_glass_surfaces_only_warn_and_only_when_added() {
    let glass = |n: u32| Weight {
        glass_surfaces: n,
        ..page(&[])
    };
    let limit = u32::try_from(GLASS_SURFACES).unwrap();
    assert!(judge(None, &glass(limit)).is_empty());
    let found = judge(None, &glass(limit + 1));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].measured, GLASS);
    assert_eq!(found[0].level, Level::Warn);
    assert!(judge(Some(&glass(limit + 1)), &glass(limit + 1)).is_empty());
    assert_eq!(judge(Some(&glass(limit)), &glass(limit + 1)).len(), 1);
    assert_eq!(found[0].nearest, Some(GLASS_SURFACES.to_string()));
    let page = glass(limit + 1);
    assert!(warning(&found[0], &page, "fa").contains("۴ سطح"));
    assert!(warning(&found[0], &page, "en").starts_with("This page has 4 glass"));
    assert!(warning(&found[0], &page, "pt").starts_with("Esta página tem 4"));
}

#[test]
fn the_warning_says_what_is_heavy_how_heavy_and_what_to_change() {
    let one = page(&[(Kind::Picture, "/media/a", PAGE_BYTES + 1)]);
    let text = |w: &Weight, lang: &str| warning(&judge(None, w)[0], w, lang);
    // One byte over reads as over, not as the limit itself.
    assert_eq!(
        text(&one, "en"),
        "This page is heavy: 1025 KB, more than 1024. \
         Make this picture smaller or remove it (picture, 1025 KB: /media/a)."
    );
    let fa = text(&one, "fa");
    assert!(
        fa.contains("۱۰۲۵ کیلوبایت") && fa.contains("این عکس را"),
        "{fa}"
    );
    assert!(text(&one, "pt").contains("esta imagem"));
    let video = page(&[(Kind::Video, "/v", 2 * PAGE_BYTES)]);
    assert!(text(&video, "en").contains("Shorten or remove this video"));
    let spread = page(&[
        (Kind::Picture, "/a", PAGE_BYTES),
        (Kind::Picture, "/b", PAGE_BYTES),
        (Kind::Picture, "/c", PAGE_BYTES),
    ]);
    assert!(text(&spread, "en").ends_with("That alone is not enough."));
    assert!(!text(&one, "en").contains("not enough"));
    // The theme's own font is not the owner's to remove, however large.
    let ours = page(&[
        (Kind::Font, "/static/f.woff2", 2 * PAGE_BYTES),
        (Kind::Picture, "/media/a", 10),
    ]);
    assert!(text(&ours, "en").contains("/media/a"));
}

/// A phone with two device pixels to each asks for more than 640, and takes
/// the next copy the page offers; with none that large, the largest.
#[test]
fn counts_the_copy_a_two_pixel_phone_takes() {
    let taken = |set: &str| {
        let html = format!("<img srcset=\"{set}\">");
        weigh(&html, |_| None).unknown
    };
    assert_eq!(taken("/a 320w, /b 640w, /c 1280w, /d 1920w"), ["/c"]);
    assert_eq!(taken("/a 320w, /b 750w, /c 1280w"), ["/b"]);
    assert_eq!(taken("/a 320w, /b 640w"), ["/b"]);
}
