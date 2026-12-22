//! Edits: a change is a list of ops applied as a whole, and the result is
//! always a valid composition or an error.

use karb_module_studio::{
    Canvas, Composition, Content, EditError, FrameRate, Item, Kind, Op, Placement, Time, TrackKind,
    limits,
};
use serde_json::json;

fn fps() -> FrameRate {
    FrameRate::whole(30)
}

fn frames(n: i64) -> Time {
    fps().time_of(n).unwrap()
}

fn at(from: i64, len: i64) -> Placement {
    Placement::Span {
        start: frames(from),
        duration: frames(len),
    }
}

fn media(id: &str, asset: &str, at: Placement) -> Item {
    let content = Content::Media {
        asset: asset.into(),
        trim_start: None,
    };
    Item {
        id: id.into(),
        at,
        content,
        props: Default::default(),
    }
}

fn text(id: &str, s: &str, at: Placement) -> Item {
    Item {
        id: id.into(),
        at,
        content: Content::Text { text: s.into() },
        props: Default::default(),
    }
}

fn add_track(id: &str, kind: TrackKind) -> Op {
    Op::AddTrack {
        id: id.into(),
        kind,
        index: None,
    }
}

fn add_item(track: &str, item: Item) -> Op {
    Op::AddItem {
        track: track.into(),
        item,
    }
}

fn video() -> Composition {
    Composition::new(Kind::Timed)
        .apply(&[
            Op::SetCanvas {
                canvas: Some(Canvas {
                    width: 1080,
                    height: 1920,
                }),
            },
            Op::SetFrameRate {
                frame_rate: Some(fps()),
            },
            add_track("picture", TrackKind::Visual),
            add_track("titles", TrackKind::Visual),
            add_item("picture", media("clip-a", "obj-1", at(0, 90))),
            add_item("picture", media("clip-b", "obj-2", at(90, 60))),
            add_item("titles", text("title", "سلام", at(15, 45))),
        ])
        .unwrap()
}

fn find<'a>(c: &'a Composition, id: &str) -> (&'a str, &'a Item) {
    let (track, item) = c.items().find(|(_, i)| i.id == id).unwrap();
    (track.id.as_str(), item)
}

fn op_error(c: &Composition, ops: &[Op]) -> (usize, &'static str) {
    match c.apply(ops) {
        Err(EditError::Op { index, code, .. }) => (index, code),
        other => panic!("expected a failed op, got {other:?}"),
    }
}

fn broken_rules(c: &Composition, ops: &[Op]) -> Vec<&'static str> {
    match c.apply(ops) {
        Err(EditError::Invalid(issues)) => issues.into_iter().map(|i| i.code).collect(),
        other => panic!("expected broken rules, got {other:?}"),
    }
}

#[test]
fn an_empty_composition_is_valid() {
    assert_eq!(Composition::new(Kind::Paged).validate(), Ok(()));
    assert_eq!(Composition::new(Kind::Timed).validate(), Ok(()));
}

#[test]
fn a_carousel_is_built_from_nothing() {
    let c = Composition::new(Kind::Paged)
        .apply(&[
            Op::SetCanvas {
                canvas: Some(Canvas {
                    width: 1080,
                    height: 1350,
                }),
            },
            add_track("slides", TrackKind::Visual),
            add_item(
                "slides",
                text("one", "اسلاید یک", Placement::Page { page: 0 }),
            ),
            add_item(
                "slides",
                text("two", "اسلاید دو", Placement::Page { page: 1 }),
            ),
        ])
        .unwrap();
    assert_eq!(c.page_count(), 2);
    assert_eq!(c.validate(), Ok(()));
}

#[test]
fn the_starting_composition_is_never_changed() {
    let start = video();
    let copy = start.clone();
    let next = start
        .apply(&[Op::RemoveItem {
            id: "clip-b".into(),
        }])
        .unwrap();
    assert_eq!(start, copy);
    assert_ne!(next, start);
    assert_eq!(next.duration(), frames(90));

    // A change with no ops gives back an equal composition.
    assert_eq!(start.apply(&[]).unwrap(), start);
}

#[test]
fn a_failing_op_stops_the_whole_change_and_names_its_place() {
    let start = video();
    let ops = [
        Op::RemoveItem { id: "title".into() },
        Op::RemoveItem {
            id: "no-such-item".into(),
        },
        Op::RemoveItem {
            id: "clip-a".into(),
        },
    ];
    assert_eq!(op_error(&start, &ops), (1, "studio.edit.item_not_found"));
    let shown = start.apply(&ops).unwrap_err().to_string();
    assert!(
        shown.starts_with("studio.edit.item_not_found in op 1:"),
        "{shown}"
    );
}

#[test]
fn a_result_that_breaks_the_rules_is_refused() {
    let start = video();
    // clip-b pulled back over clip-a on the same track.
    let ops = [Op::PlaceItem {
        id: "clip-b".into(),
        at: at(60, 60),
        track: None,
    }];
    assert_eq!(broken_rules(&start, &ops), ["studio.span.overlap"]);

    // A visual track with no canvas and no frame rate.
    let empty = Composition::new(Kind::Timed);
    assert_eq!(
        broken_rules(&empty, &[add_track("picture", TrackKind::Visual)]),
        ["studio.canvas.missing", "studio.frame_rate.missing"]
    );

    // The same change is fine once the canvas and rate come first, in one go.
    let ops = [
        add_track("picture", TrackKind::Visual),
        Op::SetCanvas {
            canvas: Some(Canvas {
                width: 1920,
                height: 1080,
            }),
        },
        Op::SetFrameRate {
            frame_rate: Some(fps()),
        },
    ];
    assert!(empty.apply(&ops).is_ok());
}

#[test]
fn rules_are_checked_once_at_the_end_of_a_change() {
    // Swapping two clips passes through an overlap; only the end counts.
    let next = video()
        .apply(&[
            Op::PlaceItem {
                id: "clip-b".into(),
                at: at(0, 60),
                track: None,
            },
            Op::PlaceItem {
                id: "clip-a".into(),
                at: at(60, 90),
                track: None,
            },
        ])
        .unwrap();
    assert_eq!(find(&next, "clip-b").1.at, at(0, 60));
    assert_eq!(find(&next, "clip-a").1.at, at(60, 90));
}

#[test]
fn place_item_moves_in_time_and_between_tracks() {
    let start = video();
    let next = start
        .apply(&[Op::PlaceItem {
            id: "title".into(),
            at: at(150, 30),
            track: None,
        }])
        .unwrap();
    assert_eq!(
        find(&next, "title"),
        ("titles", &text("title", "سلام", at(150, 30)))
    );
    assert_eq!(next.duration(), frames(180));

    let next = start
        .apply(&[Op::PlaceItem {
            id: "title".into(),
            at: at(150, 30),
            track: Some("picture".into()),
        }])
        .unwrap();
    assert_eq!(find(&next, "title").0, "picture");
    assert!(next.tracks[1].items.is_empty());

    let ops = [Op::PlaceItem {
        id: "title".into(),
        at: at(0, 30),
        track: Some("nowhere".into()),
    }];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.track_not_found"));
}

#[test]
fn split_cuts_media_and_moves_the_second_part_inside_the_file() {
    let split = |id: &str, frame: i64, new_id: &str| Op::SplitItem {
        id: id.into(),
        at: frames(frame),
        new_id: new_id.into(),
    };
    let next = video().apply(&[split("clip-a", 30, "clip-a2")]).unwrap();
    assert_eq!(find(&next, "clip-a").1.at, at(0, 30));
    let (track, second) = find(&next, "clip-a2");
    assert_eq!(track, "picture");
    assert_eq!(second.at, at(30, 60));
    assert_eq!(
        second.content,
        Content::Media {
            asset: "obj-1".into(),
            trim_start: Some(frames(30))
        }
    );
    assert_eq!(next.duration(), video().duration());

    // Cutting the second part again adds to where it already starts.
    let next = next.apply(&[split("clip-a2", 50, "clip-a3")]).unwrap();
    assert_eq!(
        find(&next, "clip-a3").1.content,
        Content::Media {
            asset: "obj-1".into(),
            trim_start: Some(frames(50))
        }
    );
    let order: Vec<&str> = next.tracks[0].items.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(order, ["clip-a", "clip-a2", "clip-a3", "clip-b"]);

    // Text is copied to both parts.
    let next = video().apply(&[split("title", 30, "title-2")]).unwrap();
    assert_eq!(find(&next, "title").1, &text("title", "سلام", at(15, 15)));
    assert_eq!(
        find(&next, "title-2").1,
        &text("title-2", "سلام", at(30, 30))
    );
}

#[test]
fn split_refusals() {
    let start = video();
    let split = |frame: i64, new_id: &str| {
        [Op::SplitItem {
            id: "clip-b".into(),
            at: frames(frame),
            new_id: new_id.into(),
        }]
    };
    // clip-b runs from frame 90 to 150.
    for frame in [0, 90, 150, 151] {
        assert_eq!(
            op_error(&start, &split(frame, "new")),
            (0, "studio.edit.split_outside")
        );
    }
    assert_eq!(
        op_error(&start, &split(100, "clip-a")),
        (0, "studio.edit.id_taken")
    );
    assert_eq!(
        op_error(&start, &split(100, "titles")),
        (0, "studio.edit.id_taken")
    );

    // A cut between two frames applies, then the frame rule refuses it.
    let off_grid = [Op::SplitItem {
        id: "clip-b".into(),
        at: Time(frames(100).0 + 1),
        new_id: "new".into(),
    }];
    assert_eq!(
        broken_rules(&start, &off_grid),
        ["studio.span.off_grid", "studio.span.off_grid"]
    );

    let carousel = Composition::new(Kind::Paged)
        .apply(&[
            Op::SetCanvas {
                canvas: Some(Canvas {
                    width: 1080,
                    height: 1080,
                }),
            },
            add_track("slides", TrackKind::Visual),
            add_item("slides", text("one", "یک", Placement::Page { page: 0 })),
        ])
        .unwrap();
    let ops = [Op::SplitItem {
        id: "one".into(),
        at: frames(1),
        new_id: "two".into(),
    }];
    assert_eq!(op_error(&carousel, &ops), (0, "studio.edit.not_timed"));
}

#[test]
fn a_new_id_must_be_free_across_tracks_and_items() {
    let start = video();
    let ops = [add_item("titles", text("clip-a", "x", at(60, 30)))];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.id_taken"));
    assert_eq!(
        op_error(&start, &[add_track("title", TrackKind::Visual)]),
        (0, "studio.edit.id_taken")
    );
    let ops = [add_item("nowhere", text("new", "x", at(60, 30)))];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.track_not_found"));

    // An id freed earlier in the same change can be used again.
    let ops = [
        Op::RemoveItem { id: "title".into() },
        add_item("titles", text("title", "x", at(0, 30))),
    ];
    assert!(start.apply(&ops).is_ok());

    // A malformed id passes the op and is caught by the document rules.
    let ops = [add_item("titles", text("has space", "x", at(60, 30)))];
    assert_eq!(broken_rules(&start, &ops), ["studio.id.invalid"]);
}

#[test]
fn tracks_are_added_moved_and_removed() {
    let order = |c: &Composition| c.tracks.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
    let start = video();
    assert_eq!(order(&start), ["picture", "titles"]);

    let next = start
        .apply(&[
            Op::AddTrack {
                id: "backdrop".into(),
                kind: TrackKind::Visual,
                index: Some(0),
            },
            add_track("sound", TrackKind::Audio),
        ])
        .unwrap();
    assert_eq!(order(&next), ["backdrop", "picture", "titles", "sound"]);

    let next = next
        .apply(&[Op::MoveTrack {
            id: "sound".into(),
            index: 0,
        }])
        .unwrap();
    assert_eq!(order(&next), ["sound", "backdrop", "picture", "titles"]);
    let next = next
        .apply(&[Op::MoveTrack {
            id: "sound".into(),
            index: 3,
        }])
        .unwrap();
    assert_eq!(order(&next), ["backdrop", "picture", "titles", "sound"]);

    let next = next
        .apply(&[Op::RemoveTrack {
            id: "picture".into(),
        }])
        .unwrap();
    assert_eq!(order(&next), ["backdrop", "titles", "sound"]);
    assert_eq!(next.items().count(), 1);

    let ops = [Op::AddTrack {
        id: "far".into(),
        kind: TrackKind::Visual,
        index: Some(3),
    }];
    assert_eq!(
        op_error(&start, &ops),
        (0, "studio.edit.index_out_of_range")
    );
    let ops = [Op::MoveTrack {
        id: "picture".into(),
        index: 2,
    }];
    assert_eq!(
        op_error(&start, &ops),
        (0, "studio.edit.index_out_of_range")
    );
    let ops = [Op::RemoveTrack {
        id: "nowhere".into(),
    }];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.track_not_found"));
    let ops = [Op::MoveTrack {
        id: "nowhere".into(),
        index: 0,
    }];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.track_not_found"));
}

#[test]
fn content_and_props_are_replaced_and_patched() {
    let start = video();
    let next = start
        .apply(&[
            Op::SetContent {
                id: "title".into(),
                content: Content::Text {
                    text: "درود".into(),
                },
            },
            Op::SetProps {
                id: "title".into(),
                set: [
                    ("size".to_string(), json!(48)),
                    ("color".to_string(), json!("#fff")),
                ]
                .into(),
                remove: vec![],
            },
        ])
        .unwrap();
    let title = find(&next, "title").1;
    assert_eq!(
        title.content,
        Content::Text {
            text: "درود".into()
        }
    );
    assert_eq!(title.props.len(), 2);

    // Remove runs before set, so a key in both ends up set.
    let next = next
        .apply(&[Op::SetProps {
            id: "title".into(),
            set: [("size".to_string(), json!(64))].into(),
            remove: vec!["size".into(), "color".into(), "never-there".into()],
        }])
        .unwrap();
    assert_eq!(
        find(&next, "title").1.props,
        [("size".to_string(), json!(64))].into()
    );

    // Text on an audio track is refused by the document rules.
    let ops = [
        add_track("sound", TrackKind::Audio),
        add_item("sound", media("music", "obj-9", at(0, 30))),
        Op::SetContent {
            id: "music".into(),
            content: Content::Text { text: "x".into() },
        },
    ];
    assert_eq!(broken_rules(&start, &ops), ["studio.content.not_audio"]);

    let ops = [Op::SetProps {
        id: "nobody".into(),
        set: Default::default(),
        remove: vec![],
    }];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.item_not_found"));
    let ops = [Op::SetContent {
        id: "nobody".into(),
        content: Content::Text { text: "x".into() },
    }];
    assert_eq!(op_error(&start, &ops), (0, "studio.edit.item_not_found"));
}

#[test]
fn the_wire_shape_of_an_op_is_plain() {
    let op = Op::PlaceItem {
        id: "one".into(),
        at: Placement::Page { page: 1 },
        track: None,
    };
    assert_eq!(
        serde_json::to_value(&op).unwrap(),
        json!({ "op": "place_item", "id": "one", "at": { "page": 1 } })
    );

    let ops: Vec<Op> = serde_json::from_value(json!([
        { "op": "set_canvas", "canvas": { "width": 1080, "height": 1350 } },
        { "op": "add_track", "id": "slides", "kind": "visual" },
        { "op": "add_item", "track": "slides", "item": {
            "id": "cover",
            "at": { "page": 0 },
            "content": { "type": "template", "template": "carousel.ten-signs@1",
                         "slots": { "title": "ده نشانه" } }
        } },
        { "op": "set_props", "id": "cover", "set": { "accent": "#0a7" } },
        { "op": "split_item", "id": "x", "at": 705_600_000_i64, "new_id": "y" },
        { "op": "set_frame_rate", "frame_rate": null }
    ]))
    .unwrap();
    assert_eq!(ops.len(), 6);
    let built = Composition::new(Kind::Paged).apply(&ops[..4]).unwrap();
    assert_eq!(built.page_count(), 1);
    for op in &ops {
        let back: Op = serde_json::from_value(serde_json::to_value(op).unwrap()).unwrap();
        assert_eq!(&back, op);
    }

    for bad in [
        json!({ "op": "explode", "id": "x" }),
        json!({ "op": "remove_item", "id": "x", "also": 1 }),
        json!({ "op": "remove_item" }),
        json!({ "id": "x" }),
    ] {
        assert!(serde_json::from_value::<Op>(bad.clone()).is_err(), "{bad}");
    }
}

#[test]
fn the_op_schema_names_every_op() {
    let schema = Op::schema().to_string();
    for name in [
        "set_canvas",
        "set_frame_rate",
        "add_track",
        "remove_track",
        "move_track",
        "add_item",
        "remove_item",
        "place_item",
        "split_item",
        "set_content",
        "set_props",
    ] {
        assert!(schema.contains(name), "schema lacks {name}");
    }
}

#[test]
fn a_change_has_a_size_limit() {
    let op = Op::SetFrameRate { frame_rate: None };
    let start = Composition::new(Kind::Paged);
    assert!(start.apply(&vec![op.clone(); limits::OPS]).is_ok());
    assert_eq!(
        op_error(&start, &vec![op; limits::OPS + 1]),
        (limits::OPS, "studio.edit.too_many_ops")
    );
}
