//! The pure half of a change of shape, on an invented notice: its text in one
//! piece becomes a list of paragraphs.

use karb_core::shape_change::{Change, Unfit, check_write, declared, read};
use serde_json::{Value, json};

fn up(mut d: Value) -> Option<Value> {
    let body = d.as_object_mut()?.remove("body")?;
    let body = body.as_str()?;
    let parts: Vec<&str> = if body.is_empty() {
        vec![]
    } else {
        body.split("\n\n").collect()
    };
    d["parts"] = json!(parts);
    Some(d)
}

fn down(mut d: Value) -> Option<Value> {
    let parts = d.as_object_mut()?.remove("parts")?;
    let parts: Vec<String> = serde_json::from_value(parts).ok()?;
    d["body"] = json!(parts.join("\n\n"));
    Some(d)
}

const fn parts(writes: bool) -> Change {
    Change {
        to: 2,
        old: &["body"],
        new: &["parts"],
        writes,
        up,
        down,
    }
}

const R1: &[Change] = &[parts(false)];
const R2: &[Change] = &[parts(true)];

#[test]
fn each_release_works_in_the_shape_it_writes() {
    let old = json!({"kind": "service", "body": "a\n\nb"});
    let new = json!({"kind": "service", "parts": ["a", "b"]});
    for row in [&old, &new] {
        assert_eq!(read(R1, row.clone()).unwrap(), old);
        assert_eq!(read(R2, row.clone()).unwrap(), new);
    }
    check_write(R1, &old).unwrap();
    check_write(R2, &new).unwrap();
    assert_eq!(check_write(R1, &new), Err(Unfit::NotConverted));
    assert_eq!(check_write(R2, &old), Err(Unfit::NotConverted));
}

#[test]
fn empty_text_and_the_empty_list_are_a_pair() {
    let (old, new) = (json!({"body": ""}), json!({"parts": []}));
    assert_eq!(read(R2, old.clone()).unwrap(), new);
    assert_eq!(read(R1, new.clone()).unwrap(), old);
}

#[test]
fn a_row_with_neither_key_is_left_alone_and_one_with_both_is_not_read() {
    let neither = json!({"kind": "offer"});
    for changes in [R1, R2] {
        assert_eq!(read(changes, neither.clone()).unwrap(), neither);
        check_write(changes, &neither).unwrap();
        let both = json!({"body": "a", "parts": ["a"]});
        assert_eq!(read(changes, both.clone()), Err(Unfit::BothShapes));
        assert_eq!(check_write(changes, &both), Err(Unfit::BothShapes));
        assert_eq!(read(changes, json!("text")), Err(Unfit::NotAnObject));
    }
}

#[test]
fn what_does_not_come_back_the_same_is_refused() {
    // A paragraph holding a blank line would come back as two, and a list of
    // one empty paragraph as none.
    for bad in [json!({"parts": ["a\n\nb"]}), json!({"parts": [""]})] {
        assert_eq!(check_write(R2, &bad), Err(Unfit::NotTheSame), "{bad}");
        assert_eq!(read(R1, bad), Err(Unfit::NotTheSame));
    }
    assert_eq!(read(R2, json!({"body": 1})), Err(Unfit::NotConverted));
}

#[test]
fn a_function_may_touch_only_the_keys_it_declared() {
    fn greedy(mut d: Value) -> Option<Value> {
        d.as_object_mut()?.remove("kind");
        up(d)
    }
    let changes = [Change {
        up: greedy,
        ..parts(true)
    }];
    let row = json!({"kind": "service", "body": "a"});
    assert_eq!(read(&changes, row), Err(Unfit::NotConverted));
}

#[test]
fn a_chain_is_read_from_either_end() {
    fn count_up(mut d: Value) -> Option<Value> {
        let parts = d.as_object_mut()?.remove("parts")?;
        d["blocks"] = json!(
            parts
                .as_array()?
                .iter()
                .map(|p| json!({"text": p}))
                .collect::<Vec<_>>()
        );
        Some(d)
    }
    fn count_down(mut d: Value) -> Option<Value> {
        let blocks = d.as_object_mut()?.remove("blocks")?;
        let parts: Option<Vec<Value>> = blocks
            .as_array()?
            .iter()
            .map(|b| b.get("text").cloned())
            .collect();
        d["parts"] = json!(parts?);
        Some(d)
    }
    let blocks = |writes| Change {
        to: 3,
        old: &["parts"],
        new: &["blocks"],
        writes,
        up: count_up,
        down: count_down,
    };
    let first = json!({"body": "a"});
    let second = json!({"parts": ["a"]});
    let third = json!({"blocks": [{"text": "a"}]});
    let reading_third = [parts(true), blocks(false)];
    let writing_third = [parts(true), blocks(true)];
    for row in [&first, &second, &third] {
        assert_eq!(read(&reading_third, row.clone()).unwrap(), second);
        assert_eq!(read(&writing_third, row.clone()).unwrap(), third);
    }
    declared(&writing_third).unwrap();
    check_write(&writing_third, &third).unwrap();
    check_write(&reading_third, &second).unwrap();
}

#[test]
fn a_chain_that_cannot_be_told_apart_stops() {
    let c = parts(true);
    for bad in [
        vec![Change { to: 3, ..c }],
        vec![Change { old: &[], ..c }],
        vec![Change {
            new: &["body"],
            ..c
        }],
        vec![
            c,
            Change {
                to: 3,
                old: &["parts"],
                new: &["body"],
                ..c
            },
        ],
        vec![
            c,
            Change {
                to: 3,
                old: &["body"],
                new: &["x"],
                ..c
            },
        ],
        vec![
            parts(false),
            Change {
                to: 3,
                old: &["parts"],
                new: &["x"],
                ..c
            },
        ],
    ] {
        assert!(declared(&bad).is_err(), "{bad:?}");
    }
    declared(&[]).unwrap();
    declared(R1).unwrap();
}

/// F2's pair: an empty text becomes no key at all, and no key an empty text.
/// The way back gives the row, but no read would take it.
#[test]
fn a_row_of_neither_shape_is_not_a_conversion() {
    fn up(mut d: Value) -> Option<Value> {
        let o = d.as_object_mut()?;
        let body = o.remove("body")?;
        if body != "" {
            o.insert("parts".to_owned(), json!([body]));
        }
        Some(d)
    }
    fn down(mut d: Value) -> Option<Value> {
        let o = d.as_object_mut()?;
        let body = o.remove("parts").unwrap_or_else(|| json!([""]));
        o.insert("body".to_owned(), body[0].clone());
        Some(d)
    }
    let change = [Change {
        to: 2,
        old: &["body"],
        new: &["parts"],
        writes: true,
        up,
        down,
    }];
    let row = json!({"kind": "x", "body": ""});
    assert_eq!(read(&change, row), Err(Unfit::NotConverted));
}

#[test]
fn null_is_a_key_that_is_there() {
    fn same(d: Value) -> Option<Value> {
        Some(d)
    }
    let change = [Change {
        to: 2,
        old: &["body"],
        new: &["parts"],
        writes: true,
        up: same,
        down: same,
    }];
    let row = json!({"body": "a", "parts": null});
    assert_eq!(read(&change, row), Err(Unfit::BothShapes));
}

#[test]
fn a_panic_is_that_rows_alone() {
    fn broken(_: Value) -> Option<Value> {
        panic!("a test's")
    }
    let change = [Change {
        to: 2,
        old: &["body"],
        new: &["parts"],
        writes: true,
        up: broken,
        down: broken,
    }];
    let row = json!({"body": "a"});
    assert_eq!(read(&change, row), Err(Unfit::NotConverted));
}
