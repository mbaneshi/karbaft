//! Rendering a carousel page: one function draws a page, and the preview
//! and the export both go through it.
#![cfg(feature = "takumi")]

use karb_module_studio::{
    Canvas, Composition, Content, Item, Kind, Op, PageRenderer, Placement, RenderError,
    TakumiRenderer, TrackKind, render_all,
};
use serde_json::{Value, json};

const W: u32 = 540;
const H: u32 = 675;

fn text(id: &str, page: u32, s: &str, props: Value) -> Item {
    Item {
        id: id.into(),
        at: Placement::Page { page },
        content: Content::Text { text: s.into() },
        props: serde_json::from_value(props).unwrap(),
    }
}

fn add(track: &str, item: Item) -> Op {
    Op::AddItem {
        track: track.into(),
        item,
    }
}

/// Three Persian pages: a title and a body each, a background per page.
fn carousel() -> Composition {
    let track = |id: &str| Op::AddTrack {
        id: id.into(),
        kind: TrackKind::Visual,
        index: None,
    };
    let mut ops = vec![
        Op::SetCanvas {
            canvas: Some(Canvas {
                width: W,
                height: H,
            }),
        },
        track("title"),
        track("body"),
    ];
    let pages = [
        ("کلینیک تابان", "نوبت‌دهی آنلاین، ۲۴ ساعته", "#0f766e"),
        ("سه گام ساده", "نام، موبایل و ساعت دلخواه", "#1d4ed8"),
        ("همین امروز", "از نشانی سایت نوبت بگیرید", "#7c2d12"),
    ];
    for (n, (title, body, bg)) in pages.iter().enumerate() {
        let n = n as u32;
        ops.push(add(
            "title",
            text(
                &format!("t{n}"),
                n,
                title,
                json!({"role": "title", "background": bg, "color": "#ffffff"}),
            ),
        ));
        ops.push(add(
            "body",
            text(
                &format!("b{n}"),
                n,
                body,
                json!({"role": "body", "color": "#ffffff"}),
            ),
        ));
    }
    Composition::new(Kind::Paged).apply(&ops).unwrap()
}

fn pixels(png: &[u8]) -> image::RgbaImage {
    image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .unwrap()
        .to_rgba8()
}

#[test]
fn a_page_is_a_png_of_the_canvas_size_with_its_background() {
    let png = TakumiRenderer::new().render_page(&carousel(), 0).unwrap();
    let img = pixels(&png);
    assert_eq!((img.width(), img.height()), (W, H));
    assert_eq!(img.get_pixel(2, 2).0, [0x0f, 0x76, 0x6e, 0xff]);
    assert_eq!(img.get_pixel(W - 3, H - 3).0, [0x0f, 0x76, 0x6e, 0xff]);
}

#[test]
fn the_same_page_renders_to_the_same_bytes() {
    let r = TakumiRenderer::new();
    let c = carousel();
    assert_eq!(r.render_page(&c, 1).unwrap(), r.render_page(&c, 1).unwrap());
}

/// Export is every page through the one render function: each exported
/// image is byte for byte the preview of that page.
#[test]
fn export_and_preview_are_the_same_images() {
    let r = TakumiRenderer::new();
    let c = carousel();
    let all = render_all(&r, &c).unwrap();
    assert_eq!(all.len(), 3);
    for (n, png) in all.iter().enumerate() {
        assert_eq!(png, &r.render_page(&c, n as u32).unwrap(), "page {n}");
    }
    assert_ne!(all[0], all[1]);
}

/// Ink (pixels that are not the background) left and right of the middle.
fn ink(img: &image::RgbaImage, bg: [u8; 4]) -> (usize, usize) {
    let mut sides = (0, 0);
    for (x, _, p) in img.enumerate_pixels() {
        if p.0 != bg {
            if x < img.width() / 2 {
                sides.0 += 1;
            } else {
                sides.1 += 1;
            }
        }
    }
    sides
}

#[test]
fn persian_text_starts_at_the_right() {
    let r = TakumiRenderer::new();
    let one = |props: Value| {
        let mut p = json!({"role": "title", "background": "#ffffff", "color": "#000000"});
        p.as_object_mut()
            .unwrap()
            .extend(props.as_object().unwrap().clone());
        let c = carousel()
            .apply(&[
                Op::RemoveItem { id: "b0".into() },
                Op::RemoveItem { id: "t0".into() },
                add("title", text("x", 0, "سلام", p)),
            ])
            .unwrap();
        ink(
            &pixels(&r.render_page(&c, 0).unwrap()),
            [255, 255, 255, 255],
        )
    };
    let (left, right) = one(json!({}));
    assert!(
        left == 0 && right > 0,
        "default: {left} left, {right} right"
    );
    let (left, right) = one(json!({"align": "end"}));
    assert!(right == 0 && left > 0, "end: {left} left, {right} right");
    let (left, right) = one(json!({"align": "center"}));
    assert!(left > 0 && right > 0, "center: {left} left, {right} right");
}

#[test]
fn text_size_changes_the_picture() {
    let r = TakumiRenderer::new();
    let c = carousel();
    let bigger = c
        .apply(&[Op::SetProps {
            id: "t0".into(),
            set: serde_json::from_value(json!({"size": 120})).unwrap(),
            remove: vec![],
        }])
        .unwrap();
    assert_ne!(
        r.render_page(&c, 0).unwrap(),
        r.render_page(&bigger, 0).unwrap()
    );
}

/// The vendored font has no arrow. It would be drawn as nothing, so the
/// render is refused, and the error names a count, never the text.
#[test]
fn a_character_the_font_lacks_refuses_the_render() {
    let c = carousel()
        .apply(&[Op::SetContent {
            id: "b1".into(),
            content: Content::Text {
                text: "ورق بزنید ← و ←".into(),
            },
        }])
        .unwrap();
    let err = TakumiRenderer::new().render_page(&c, 1).unwrap_err();
    assert_eq!(err, RenderError::Uncovered { count: 1 });
    assert_eq!(err.code(), "studio.render.uncovered");
    let words = err.to_string();
    assert!(!words.contains('←') && !words.contains("ورق"), "{words}");
    // The other pages still render.
    TakumiRenderer::new().render_page(&c, 0).unwrap();
}

#[test]
fn half_space_digits_latin_and_line_breaks_are_covered() {
    let c = carousel()
        .apply(&[Op::SetContent {
            id: "b2".into(),
            content: Content::Text {
                text: "کسب‌وکار ۱۴۰۵\nخط دوم with Latin 123".into(),
            },
        }])
        .unwrap();
    TakumiRenderer::new().render_page(&c, 2).unwrap();
}

#[test]
fn what_cannot_be_drawn_is_refused_with_a_code() {
    let r = TakumiRenderer::new();
    let c = carousel();
    assert_eq!(
        r.render_page(&c, 3).unwrap_err(),
        RenderError::NoSuchPage { page: 3, pages: 3 }
    );
    let timed = Composition::new(Kind::Timed);
    assert_eq!(r.render_page(&timed, 0).unwrap_err(), RenderError::NotPaged);

    let bad = c
        .apply(&[Op::SetProps {
            id: "t0".into(),
            set: serde_json::from_value(json!({"background": "red", "size": 4000})).unwrap(),
            remove: vec![],
        }])
        .unwrap();
    let RenderError::Presentation(issues) = r.render_page(&bad, 0).unwrap_err() else {
        panic!("expected presentation issues");
    };
    let codes: Vec<_> = issues.iter().map(|i| i.code).collect();
    assert_eq!(codes, ["studio.props.color", "studio.props.size"]);
    assert_eq!(issues[0].at, "tracks[0].items[0].props.background");

    let media = c
        .apply(&[Op::SetContent {
            id: "b0".into(),
            content: Content::Media {
                asset: "file-1".into(),
                trim_start: None,
            },
        }])
        .unwrap();
    assert_eq!(
        r.render_page(&media, 0).unwrap_err(),
        RenderError::Unsupported { what: "media" }
    );
    // A media item on another page does not stop this one.
    r.render_page(&media, 1).unwrap();
}

/// The largest picture is a phone story: a post, a portrait and a story are
/// drawn, and a canvas with more pixels is refused whatever its shape.
#[test]
fn a_canvas_is_bounded_by_its_pixels() {
    let r = TakumiRenderer::new();
    let sized = |width: u32, height: u32| {
        carousel()
            .apply(&[Op::SetCanvas {
                canvas: Some(Canvas { width, height }),
            }])
            .unwrap()
    };
    for (w, h) in [(1080, 1920), (1920, 1080)] {
        let img = pixels(&r.render_page(&sized(w, h), 0).unwrap());
        assert_eq!((img.width(), img.height()), (w, h));
    }
    for (w, h) in [(1080, 1921), (2048, 2048), (4096, 4096)] {
        let refused = r.render_page(&sized(w, h), 0).unwrap_err();
        assert_eq!(
            refused.code(),
            "studio.render.canvas_too_large",
            "{w}x{h}: {refused}"
        );
    }
}

#[test]
fn a_page_with_no_text_is_its_background() {
    let c = carousel()
        .apply(&[
            Op::SetContent {
                id: "b0".into(),
                content: Content::Text { text: "  ".into() },
            },
            Op::SetContent {
                id: "t0".into(),
                content: Content::Text {
                    text: String::new(),
                },
            },
        ])
        .unwrap();
    let img = pixels(&TakumiRenderer::new().render_page(&c, 0).unwrap());
    assert_eq!(ink(&img, [0x0f, 0x76, 0x6e, 0xff]), (0, 0));
}

/// A page draws a bounded amount: a few texts, a bounded number of
/// characters. More is refused before anything is laid out.
#[test]
fn a_page_has_a_budget() {
    use karb_module_studio::present::{MAX_CHARS_PER_PAGE, MAX_TEXTS_PER_PAGE};
    let r = TakumiRenderer::new();
    let mut ops = Vec::new();
    for n in 0..MAX_TEXTS_PER_PAGE - 1 {
        ops.push(Op::AddTrack {
            id: format!("extra{n}"),
            kind: TrackKind::Visual,
            index: None,
        });
        ops.push(add(
            &format!("extra{n}"),
            text(&format!("x{n}"), 0, "متن", json!({"size": 16})),
        ));
    }
    let crowded = carousel().apply(&ops).unwrap();
    assert_eq!(
        r.render_page(&crowded, 0).unwrap_err(),
        RenderError::Budget {
            what: "texts",
            max: MAX_TEXTS_PER_PAGE
        }
    );
    assert_eq!(crowded.presentation_issues()[0].code, "studio.page.budget");
    assert_eq!(crowded.presentation_issues()[0].at, "pages[0]");
    // The other pages are within it.
    r.render_page(&crowded, 1).unwrap();

    let long = carousel()
        .apply(&[Op::SetContent {
            id: "b1".into(),
            content: Content::Text {
                text: "ب".repeat(MAX_CHARS_PER_PAGE),
            },
        }])
        .unwrap();
    let err = r.render_page(&long, 1).unwrap_err();
    assert_eq!(
        err,
        RenderError::Budget {
            what: "characters",
            max: MAX_CHARS_PER_PAGE
        }
    );
    assert_eq!(err.code(), "studio.render.page_budget");
}

/// Text that does not fit the page is never cut off without a word: the
/// page is refused, and the error names the page and nothing of the text.
#[test]
fn text_that_does_not_fit_refuses_the_page() {
    let r = TakumiRenderer::new();
    let set = |text: &str, size: u32| {
        carousel()
            .apply(&[
                Op::SetContent {
                    id: "b1".into(),
                    content: Content::Text { text: text.into() },
                },
                Op::SetProps {
                    id: "b1".into(),
                    set: serde_json::from_value(json!({"size": size})).unwrap(),
                    remove: vec![],
                },
            ])
            .unwrap()
    };
    // Too many lines for the height.
    let tall = set(&"نوبت‌دهی آنلاین برای همه ".repeat(40), 40);
    let err = r.render_page(&tall, 1).unwrap_err();
    assert_eq!(err, RenderError::Overflow { page: 1 });
    assert_eq!(err.code(), "studio.render.overflow");
    assert!(!err.to_string().contains("نوبت"), "{err}");
    // One word wider than the page.
    let wide = set(&"م".repeat(60), 60);
    assert_eq!(
        r.render_page(&wide, 1).unwrap_err(),
        RenderError::Overflow { page: 1 }
    );
    // The same words at a size that fits are drawn.
    r.render_page(&set("نوبت‌دهی آنلاین برای همه", 40), 1)
        .unwrap();
    // A page full to the edge but inside it is drawn.
    r.render_page(&set(&"نوبت‌دهی آنلاین برای همه ".repeat(6), 24), 1)
        .unwrap();
}

/// Printed with `--nocapture`: how long a three-page carousel takes at the
/// Instagram portrait size.
#[test]
fn three_pages_render_time() {
    let r = TakumiRenderer::new();
    let c = carousel()
        .apply(&[Op::SetCanvas {
            canvas: Some(Canvas {
                width: 1080,
                height: 1350,
            }),
        }])
        .unwrap();
    let _ = render_all(&r, &c).unwrap();
    let t = std::time::Instant::now();
    let all = render_all(&r, &c).unwrap();
    println!(
        "render: 3 pages at 1080x1350 in {:?} ({} bytes)",
        t.elapsed(),
        all.iter().map(Vec::len).sum::<usize>()
    );
}
