//! The composition document: what is accepted, what is refused, and that it
//! survives a round trip through JSON.

use karb_module_studio::{
    Canvas, Composition, Content, FORMAT, FrameRate, Item, Kind, Placement, Time, Track, TrackKind,
    limits,
};
use serde_json::json;

fn item(id: &str, at: Placement, content: Content) -> Item {
    Item {
        id: id.into(),
        at,
        content,
        props: Default::default(),
    }
}

fn text(s: &str) -> Content {
    Content::Text { text: s.into() }
}

fn media(asset: &str) -> Content {
    Content::Media {
        asset: asset.into(),
        trim_start: None,
    }
}

fn span(rate: FrameRate, from: i64, frames: i64) -> Placement {
    Placement::Span {
        start: rate.time_of(from).unwrap(),
        duration: rate.time_of(frames).unwrap(),
    }
}

fn carousel() -> Composition {
    Composition {
        format: FORMAT,
        kind: Kind::Paged,
        canvas: Some(Canvas {
            width: 1080,
            height: 1350,
        }),
        frame_rate: None,
        tracks: vec![Track {
            id: "slides".into(),
            kind: TrackKind::Visual,
            items: vec![
                item(
                    "cover",
                    Placement::Page { page: 0 },
                    Content::Template {
                        template: "carousel.ten-signs@1".into(),
                        slots: [("title".to_string(), "ده نشانه".to_string())].into(),
                    },
                ),
                item("second", Placement::Page { page: 1 }, text("متن اسلاید دوم")),
            ],
        }],
    }
}

fn video() -> Composition {
    let fps = FrameRate::whole(30);
    Composition {
        format: FORMAT,
        kind: Kind::Timed,
        canvas: Some(Canvas {
            width: 1080,
            height: 1920,
        }),
        frame_rate: Some(fps),
        tracks: vec![
            Track {
                id: "picture".into(),
                kind: TrackKind::Visual,
                items: vec![
                    item("clip-a", span(fps, 0, 90), media("obj-1")),
                    item("clip-b", span(fps, 90, 60), media("obj-2")),
                ],
            },
            Track {
                id: "titles".into(),
                kind: TrackKind::Visual,
                items: vec![item("title", span(fps, 15, 45), text("سلام"))],
            },
            Track {
                id: "sound".into(),
                kind: TrackKind::Audio,
                items: vec![item(
                    "music",
                    // Audio is not held to the frame grid.
                    Placement::Span {
                        start: Time::ZERO,
                        duration: Time::from_millis(4999),
                    },
                    media("obj-3"),
                )],
            },
        ],
    }
}

fn codes(c: &Composition) -> Vec<&'static str> {
    c.validate()
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|i| i.code)
        .collect()
}

#[test]
fn a_carousel_and_a_video_are_valid() {
    assert_eq!(carousel().validate(), Ok(()));
    assert_eq!(video().validate(), Ok(()));
}

#[test]
fn derived_sizes() {
    let c = carousel();
    assert_eq!(c.page_count(), 2);
    assert_eq!(c.duration(), Time::ZERO);
    assert_eq!(c.frame_count(), None);

    let mut v = video();
    assert_eq!(v.page_count(), 0);
    // The picture ends at frame 150 (5 s); the music ends a millisecond early.
    assert_eq!(v.duration(), Time::from_secs(5));
    assert_eq!(v.frame_count(), Some(150));
    // A longer sound that ends off the frame grid leaves no exact frame count.
    v.tracks[2].items[0].at = Placement::Span {
        start: Time::ZERO,
        duration: Time::from_millis(5001),
    };
    assert_eq!(v.validate(), Ok(()));
    assert_eq!(v.frame_count(), None);
}

#[test]
fn json_round_trip_keeps_the_document() {
    for c in [carousel(), video()] {
        let text = serde_json::to_string(&c).unwrap();
        let back: Composition = serde_json::from_str(&text).unwrap();
        assert_eq!(back, c);
    }
}

#[test]
fn the_wire_shape_is_plain() {
    let v = serde_json::to_value(carousel()).unwrap();
    assert_eq!(v["kind"], "paged");
    assert_eq!(v["tracks"][0]["items"][0]["at"], json!({ "page": 0 }));
    assert_eq!(v["tracks"][0]["items"][0]["content"]["type"], "template");
    assert!(v.get("frame_rate").is_none());

    let v = serde_json::to_value(video()).unwrap();
    assert_eq!(v["frame_rate"], json!({ "num": 30, "den": 1 }));
    assert_eq!(
        v["tracks"][0]["items"][1]["at"],
        json!({ "start": 2_116_800_000_i64, "duration": 1_411_200_000_i64 })
    );
}

#[test]
fn unknown_fields_are_refused() {
    let mut v = serde_json::to_value(carousel()).unwrap();
    v["surprise"] = json!(true);
    assert!(serde_json::from_value::<Composition>(v).is_err());

    let mut v = serde_json::to_value(carousel()).unwrap();
    v["tracks"][0]["items"][0]["at"] = json!({ "page": 0, "start": 0, "duration": 1 });
    assert!(serde_json::from_value::<Composition>(v).is_err());
}

#[test]
fn the_schema_names_the_parts() {
    let schema = Composition::schema();
    let text = schema.to_string();
    for part in [
        "tracks",
        "frame_rate",
        "canvas",
        "Placement",
        "Content",
        "trim_start",
    ] {
        assert!(text.contains(part), "schema lacks {part}");
    }
}

#[test]
fn format_canvas_and_frame_rate_rules() {
    let mut c = carousel();
    c.format = 2;
    assert_eq!(codes(&c), ["studio.format.unknown"]);

    let mut c = carousel();
    c.canvas = None;
    assert_eq!(codes(&c), ["studio.canvas.missing"]);

    let mut c = carousel();
    c.canvas = Some(Canvas {
        width: 0,
        height: limits::CANVAS_SIDE + 1,
    });
    assert_eq!(codes(&c), ["studio.canvas.size"]);

    let mut c = carousel();
    c.frame_rate = Some(FrameRate::whole(30));
    assert_eq!(codes(&c), ["studio.frame_rate.unexpected"]);

    let mut v = video();
    v.frame_rate = None;
    assert_eq!(codes(&v), ["studio.frame_rate.missing"]);

    let mut v = video();
    v.frame_rate = Some(FrameRate::whole(11));
    assert_eq!(codes(&v), ["studio.frame_rate.unsupported"]);
}

#[test]
fn an_audio_only_composition_needs_no_canvas_or_frame_rate() {
    let mut v = video();
    v.tracks.retain(|t| t.kind == TrackKind::Audio);
    v.canvas = None;
    v.frame_rate = None;
    assert_eq!(v.validate(), Ok(()));
}

#[test]
fn ids_are_unique_across_the_whole_document() {
    let mut v = video();
    v.tracks[1].items[0].id = "clip-a".into();
    assert_eq!(codes(&v), ["studio.id.duplicate"]);

    let mut v = video();
    v.tracks[1].id = "music".into();
    assert_eq!(codes(&v), ["studio.id.duplicate"]);

    let mut v = video();
    v.tracks[0].items[0].id = "has space".into();
    v.tracks[0].items[1].id = String::new();
    assert_eq!(codes(&v), ["studio.id.invalid", "studio.id.invalid"]);
}

#[test]
fn placement_must_match_the_kind() {
    let mut c = carousel();
    c.tracks[0].items[1].at = span(FrameRate::whole(30), 0, 30);
    assert_eq!(codes(&c), ["studio.placement.mismatch"]);

    let mut v = video();
    v.tracks[1].items[0].at = Placement::Page { page: 0 };
    assert_eq!(codes(&v), ["studio.placement.mismatch"]);

    assert_eq!(limits::PAGES, 20);
    let mut c = carousel();
    c.tracks[0].items[1].at = Placement::Page {
        page: limits::PAGES - 1,
    };
    assert_eq!(c.validate(), Ok(()));
    let mut c = carousel();
    c.tracks[0].items[1].at = Placement::Page {
        page: limits::PAGES,
    };
    assert_eq!(codes(&c), ["studio.page.out_of_range"]);

    // One item a page on a track: a second layer is a second track.
    let mut c = carousel();
    c.tracks[0].items[1].at = Placement::Page { page: 0 };
    assert_eq!(codes(&c), ["studio.page.overlap"]);
}

#[test]
fn span_rules() {
    let fps = FrameRate::whole(30);

    let mut v = video();
    v.tracks[1].items[0].at = Placement::Span {
        start: Time(-1),
        duration: Time(1),
    };
    assert_eq!(codes(&v), ["studio.span.invalid"]);

    let mut v = video();
    v.tracks[1].items[0].at = Placement::Span {
        start: Time::ZERO,
        duration: Time::ZERO,
    };
    assert_eq!(codes(&v), ["studio.span.invalid"]);

    let mut v = video();
    v.tracks[1].items[0].at = Placement::Span {
        start: limits::DURATION,
        duration: fps.time_of(1).unwrap(),
    };
    assert_eq!(codes(&v), ["studio.span.too_long"]);

    let mut v = video();
    v.tracks[1].items[0].at = Placement::Span {
        start: Time(i64::MAX),
        duration: Time(1),
    };
    assert_eq!(codes(&v), ["studio.span.too_long"]);

    let mut v = video();
    v.tracks[1].items[0].at = Placement::Span {
        start: Time::ZERO,
        duration: Time::from_millis(50),
    };
    assert_eq!(codes(&v), ["studio.span.off_grid"]);
}

#[test]
fn items_on_one_track_may_touch_but_not_overlap() {
    let fps = FrameRate::whole(30);
    let mut v = video();
    v.tracks[0].items[1].at = span(fps, 89, 60);
    let issues = v.validate().unwrap_err();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].code, "studio.span.overlap");
    assert_eq!(issues[0].at, "tracks[0].items[1]");

    // The title sits over clip-a on another track: layers, not an overlap.
    assert_eq!(video().validate(), Ok(()));
}

#[test]
fn audio_rules() {
    let mut v = video();
    v.tracks[2].items[0].content = text("not sound");
    assert_eq!(codes(&v), ["studio.content.not_audio"]);

    let mut c = carousel();
    c.tracks.push(Track {
        id: "sound".into(),
        kind: TrackKind::Audio,
        items: vec![],
    });
    assert_eq!(codes(&c), ["studio.track.audio_in_paged"]);
}

#[test]
fn content_rules() {
    let mut v = video();
    v.tracks[0].items[0].content = Content::Media {
        asset: "../etc".into(),
        trim_start: Some(Time(-5)),
    };
    assert_eq!(codes(&v), ["studio.asset.invalid", "studio.trim.negative"]);

    let mut c = carousel();
    c.tracks[0].items[1].content = text(&"ب".repeat(limits::TEXT_LEN + 1));
    assert_eq!(codes(&c), ["studio.text.too_long"]);
    c.tracks[0].items[1].content = text(&"ب".repeat(limits::TEXT_LEN));
    assert_eq!(c.validate(), Ok(()));

    let mut c = carousel();
    c.tracks[0].items[0].content = Content::Template {
        template: String::new(),
        slots: Default::default(),
    };
    assert_eq!(codes(&c), ["studio.template.invalid"]);
}

#[test]
fn size_limits() {
    let mut c = carousel();
    let track = c.tracks[0].clone();
    c.tracks = (0..=limits::TRACKS)
        .map(|n| Track {
            id: format!("t{n}"),
            items: vec![],
            ..track.clone()
        })
        .collect();
    assert_eq!(codes(&c), ["studio.tracks.too_many"]);

    let mut c = carousel();
    c.tracks[0].items[0].props = (0..=limits::PROPS)
        .map(|n| (format!("p{n}"), json!(n)))
        .collect();
    assert_eq!(codes(&c), ["studio.props.too_many"]);
}

#[test]
fn every_broken_rule_is_reported_together() {
    let mut v = video();
    v.format = 9;
    v.canvas = None;
    v.tracks[1].items[0].id = "clip-a".into();
    assert_eq!(
        codes(&v),
        [
            "studio.format.unknown",
            "studio.canvas.missing",
            "studio.id.duplicate"
        ]
    );
    let shown = v.validate().unwrap_err()[2].to_string();
    assert!(
        shown.starts_with("studio.id.duplicate at tracks[1].items[0].id:"),
        "{shown}"
    );
}
