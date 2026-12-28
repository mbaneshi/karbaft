//! The weight of a rendered page: what is counted, and when a save warns.

use karb_server::page_weight::{Kind, Level, PAGE_BYTES, Part, Stored, Weight, judge, weigh};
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
fn counts_what_the_page_names_once_and_what_a_phone_takes() {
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
            ("/m/a?w=640", 50),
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
            (Kind::Picture, "/m/a?w=640", 50),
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
    assert_eq!(found[0].found, 1140 * KIB);
    // 116 KiB over: the smallest thing that alone brings the page under.
    assert_eq!(found[0].nearest.as_ref().unwrap().name, "/enough");
    // Nothing alone is enough: the largest of what the owner chose.
    let huge = page(&[
        (Kind::Css, "/ours", 3000 * KIB),
        (Kind::Picture, "/a", 10 * KIB),
        (Kind::Picture, "/b", 20 * KIB),
    ]);
    assert_eq!(judge(None, &huge)[0].nearest.as_ref().unwrap().name, "/b");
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
