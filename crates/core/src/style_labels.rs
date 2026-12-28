//! The block style keys by kind, and the Persian label of each, in the order of
//! the keys. An area of its own, naming no other: the style forms ask it.

use serde_json::{Value, json};

/// The style keys a section takes, in form order.
pub const SECTION_STYLE: [&str; 6] = [
    "surface",
    "space_block",
    "gap",
    "width",
    "hide_below",
    "hide_from",
];
/// The style keys a page block takes, in form order.
pub const BLOCK_STYLE: [&str; 3] = ["space_after", "hide_below", "hide_from"];
/// The motion keys every page block takes, in form order (stage 6a); served
/// as their own kind so the section and block forms stay as they were.
pub const MOTION_STYLE: [&str; 4] = ["enter", "hover", "scroll", "motion"];
/// The look keys a leaf block may declare on its entry (#670 package 1), in
/// form order.
pub const LEAF_STYLE: [&str; 3] = ["size", "surface", "text_fill"];
/// The keys of [`LEAF_STYLE`] a container may declare too. Every other key
/// of that list is a leaf's alone, and every key outside it a container's.
pub const SHARED_STYLE: [&str; 1] = ["surface"];
/// Every style key: a section's, then `space_after`, then a container's own,
/// then the motion keys, then a leaf's look keys.
pub const STYLE_KEYS: [&str; 29] = [
    "surface",
    "space_block",
    "gap",
    "width",
    "hide_below",
    "hide_from",
    "space_after",
    "direction",
    "columns",
    "tracks",
    "align",
    "justify",
    "flow",
    "pad",
    "radius",
    "height",
    "scrim",
    "shadow",
    "enter",
    "hover",
    "sequence",
    "connector",
    "scroll",
    "motion",
    "size",
    "text_fill",
    "span",
    "span_rows",
    "stay",
];

pub(crate) const STYLE_LABELS: [(&str, &str); 29] = [
    ("surface", "رنگ زمینه"),
    ("space_block", "فاصلهٔ بالا و پایین"),
    ("gap", "فاصلهٔ میان بلوک‌ها"),
    ("width", "پهنای محتوا"),
    ("space_after", "فاصلهٔ پس از بلوک"),
    ("hide_below", "پنهان در صفحه‌های کوچک‌تر از"),
    ("hide_from", "پنهان از این اندازه به بالا"),
    ("direction", "جهت چیدن"),
    ("columns", "شمار ستون‌ها"),
    ("tracks", "پهنای ستون‌ها"),
    ("align", "تراز"),
    ("justify", "پخش در راستا"),
    ("flow", "ترتیب چیدن"),
    ("pad", "فاصلهٔ درون کادر"),
    ("radius", "گردی گوشه"),
    ("height", "کمترین بلندی"),
    ("scrim", "پردهٔ روی تصویر"),
    ("shadow", "سایه"),
    ("enter", "ورود به دید"),
    ("hover", "زیر نشانگر"),
    ("scroll", "حرکت با پیمایش"),
    ("motion", "حرکت همیشگی"),
    ("sequence", "یکی پس از دیگری"),
    ("connector", "خط پیوند"),
    ("size", "اندازهٔ نوشته"),
    ("text_fill", "پر کردن نوشته با آمیزه"),
    ("span", "چند ستون"),
    ("span_rows", "چند ردیف"),
    ("stay", "ماندن در دید"),
];

/// A step list of a style form offers "default" too: `null`, after the steps.
pub(crate) fn offer_default(p: &mut Value) {
    for (key, last) in [("enum", Value::Null), ("x-labels", json!("پیش‌فرض"))] {
        if let Some(a) = p.get_mut(key).and_then(Value::as_array_mut)
            && a.last() != Some(&last)
        {
            a.push(last);
        }
    }
    if p["type"] == "string" && p["enum"].is_array() {
        p["type"] = json!(["string", "null"]);
    }
    p.as_object_mut().map(|o| o.remove("description"));
}

/// The endless movement of a block.
pub const MOTION_WORDS: [&str; 1] = ["motion"];

/// Whether this release writes [`MOTION_WORDS`]; read before written, as
/// [`WRITES_SCROLL`].
pub const WRITES_MOTION: bool = false;

#[cfg(feature = "testkit")]
thread_local! {
    static MOTION_IN_TESTS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Lets a test of what `motion` does write it, on its own thread.
#[cfg(feature = "testkit")]
pub fn write_motion_in_tests() {
    MOTION_IN_TESTS.set(true);
}

/// [`WRITES_MOTION`], or a test that asked to write it.
pub fn writes_motion() -> bool {
    #[cfg(feature = "testkit")]
    if MOTION_IN_TESTS.get() {
        return true;
    }
    WRITES_MOTION
}
