//! A record whose shape changes (`docs/architecture/change-of-shape.md`), the
//! pure half: no database, no kernel type, only values.
//!
//! The declared keys of the first level tell the shape a row is in, never the
//! two functions: a key of `old` is old, a key of `new` is new, both cannot be
//! read, neither is left alone. The round trip is checked every time.
//! `null` is a value like any other: a key that holds it is there.

use serde_json::{Map, Value};

/// One change of one record type, from shape `to - 1` to shape `to`.
#[derive(Debug, Clone, Copy)]
pub struct Change {
    pub to: u32,
    /// The keys only the old shape has.
    pub old: &'static [&'static str],
    /// The keys only the new shape has.
    pub new: &'static [&'static str],
    /// `false` in the first release, which reads both and writes old; `true`
    /// in the second, which writes new.
    pub writes: bool,
    /// Old to new. `None`: this row cannot be converted. Both functions look
    /// at their input alone: no new id, no clock. What they give for a row of
    /// one shape has a key of the other. A panic counts as `None`.
    pub up: fn(Value) -> Option<Value>,
    /// New to old.
    pub down: fn(Value) -> Option<Value>,
}

/// Why a row cannot be read or written. No value is in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unfit {
    NotAnObject,
    BothShapes,
    /// A function said no, or gave something that is not the other shape.
    NotConverted,
    /// There and back is not the same row.
    NotTheSame,
}

impl std::fmt::Display for Unfit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for Unfit {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Old,
    New,
    Neither,
}

/// The shape a program of this chain writes: what its stamp says.
pub fn written(changes: &[Change]) -> u32 {
    changes.iter().rfind(|c| c.writes).map_or(1, |c| c.to)
}

/// Every key a chain names, of either shape.
pub(crate) fn keys(changes: &[Change]) -> impl Iterator<Item = &'static str> + '_ {
    changes
        .iter()
        .flat_map(|c| c.old.iter().chain(c.new))
        .copied()
}

/// Panics unless the type can hold its chain: a wiring bug, found at start.
/// `schema` is the struct's; `named` says which keys are read by name.
pub(crate) fn assert_type(
    type_: &str,
    changes: &[Change],
    schema: &Value,
    named: impl Fn(&str) -> bool,
) {
    if let Err(why) = declared(changes) {
        panic!("{type_}: {why}");
    }
    // The struct is the shape this program writes. A new key that was another
    // field's would make that field's old rows look converted.
    let has = |k: &&str| schema["properties"].get(*k).is_some();
    for c in changes {
        let (mine, other) = if c.writes {
            (c.new, c.old)
        } else {
            (c.old, c.new)
        };
        assert!(
            mine.iter().all(has) && !other.iter().any(has),
            "{type_}: the struct holds the shape this program writes, and it alone"
        );
    }
    for key in keys(changes) {
        assert!(
            !named(key),
            "{type_}: {key} is read by name; it cannot change shape"
        );
    }
}

/// [`check_write`], naming the field as this program knows it.
pub(crate) fn storable(changes: &[Change], row: &Value) -> Result<(), (&'static str, Unfit)> {
    for c in changes {
        let field = if c.writes { c.new } else { c.old }[0];
        check_write(std::slice::from_ref(c), row).map_err(|why| (field, why))?;
    }
    Ok(())
}

/// Checks a type's chain at start. The error says what is wrong with it.
pub fn declared(changes: &[Change]) -> Result<(), &'static str> {
    let mut used: Vec<&str> = Vec::new();
    let mut gone: Vec<&str> = Vec::new();
    let mut reads_only = false;
    for (to, c) in (2..).zip(changes) {
        if c.to != to {
            return Err("the shapes are numbered 2, 3 and on, in order");
        }
        if c.old.is_empty() || c.new.is_empty() {
            return Err("a change names a key of each shape");
        }
        if c.new.iter().any(|k| used.contains(k) || c.old.contains(k)) {
            return Err("a new shape takes a new key");
        }
        if c.old.iter().any(|k| gone.contains(k)) {
            return Err("a key an earlier change removed cannot be removed again");
        }
        if reads_only && c.writes {
            return Err("a change cannot be written before the one under it");
        }
        reads_only |= !c.writes;
        used.extend(c.old.iter().chain(c.new));
        gone.extend(c.old);
    }
    Ok(())
}

fn shape(c: &Change, row: &Map<String, Value>) -> Result<Shape, Unfit> {
    let has = |keys: &[&str]| keys.iter().any(|k| row.contains_key(*k));
    match (has(c.old), has(c.new)) {
        (true, true) => Err(Unfit::BothShapes),
        (true, false) => Ok(Shape::Old),
        (false, true) => Ok(Shape::New),
        (false, false) => Ok(Shape::Neither),
    }
}

/// What a row that holds both shapes of a change could have meant: with the
/// new keys off (as a program from before the change wrote it over), and with
/// the old keys off. `None` for a row that holds both of no change. The kernel
/// never picks one: a person does.
pub(crate) fn sides(changes: &[Change], row: &Value) -> Option<(Value, Value)> {
    let object = row.as_object()?;
    let both: Vec<&Change> = changes
        .iter()
        .filter(|c| shape(c, object) == Err(Unfit::BothShapes))
        .collect();
    if both.is_empty() {
        return None;
    }
    let without = |keys: fn(&Change) -> &'static [&'static str]| {
        let mut side = object.clone();
        side.retain(|k, _| !both.iter().any(|c| keys(c).contains(&k.as_str())));
        Value::Object(side)
    };
    Some((without(|c| c.new), without(|c| c.old)))
}

/// One row's trouble, not the whole list's.
fn caught(f: fn(Value) -> Option<Value>, row: Value) -> Option<Value> {
    std::panic::catch_unwind(move || f(row)).ok().flatten()
}

/// `row`, in shape `from`, as the other shape; the way back must give `row`.
fn convert(c: &Change, row: &Value, from: Shape) -> Result<Value, Unfit> {
    let (there, back, want) = match from {
        Shape::Old => (c.up, c.down, Shape::New),
        _ => (c.down, c.up, Shape::Old),
    };
    let out = caught(there, row.clone()).ok_or(Unfit::NotConverted)?;
    let (Some(before), Some(after)) = (row.as_object(), out.as_object()) else {
        return Err(Unfit::NotConverted);
    };
    // Every other key passes through as it was, and none is made up.
    let of_change = |k: &str| c.old.contains(&k) || c.new.contains(&k);
    let others = |m: &Map<String, Value>| {
        let mut left = m.clone();
        left.retain(|k, _| !of_change(k));
        left
    };
    // Not `Neither`: a read leaves such a row alone, so the way back would
    // not be the one checked here.
    if shape(c, after) != Ok(want) || others(before) != others(after) {
        return Err(Unfit::NotConverted);
    }
    match caught(back, out.clone()) {
        Some(again) if again == *row => Ok(out),
        _ => Err(Unfit::NotTheSame),
    }
}

/// A stored row in the shape this program works in: what the second release of
/// a change wrote is taken down first, what is older is then taken up.
pub fn read(changes: &[Change], mut row: Value) -> Result<Value, Unfit> {
    if changes.is_empty() {
        return Ok(row);
    }
    let down = changes.iter().rev().filter(|c| !c.writes);
    let up = changes.iter().filter(|c| c.writes);
    for c in down.chain(up) {
        let object = row.as_object().ok_or(Unfit::NotAnObject)?;
        let stale = if c.writes { Shape::Old } else { Shape::New };
        if shape(c, object)? == stale {
            row = convert(c, &row, stale)?;
        }
    }
    Ok(row)
}

/// May `row` be stored? It holds no key of a shape this program does not
/// write, and every change can take it across and back.
pub fn check_write(changes: &[Change], row: &Value) -> Result<(), Unfit> {
    if changes.is_empty() {
        return Ok(());
    }
    let object = row.as_object().ok_or(Unfit::NotAnObject)?;
    for c in changes {
        let found = shape(c, object)?;
        let other = if c.writes { Shape::Old } else { Shape::New };
        if found == other {
            return Err(Unfit::NotConverted);
        }
        // A row under a later change's keys is that change's to check.
        if found != Shape::Neither {
            convert(c, row, found)?;
        }
    }
    Ok(())
}
