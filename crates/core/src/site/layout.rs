//! Layout rules a schema cannot state (UI primitives stage 5b, #670).

use super::node::{Node, SECTION, doc_pointer};
use crate::theme::Band;
use crate::theme::palette::Surface;
use crate::theme::scale::Responsive;
use serde_json::Value;

/// `{"base": s}` with neither `tablet` nor `desktop`: one meaning, one form (B21).
fn base_alone<T>(r: &Option<Responsive<T>>) -> bool {
    matches!(
        r,
        Some(Responsive::By {
            tablet: None,
            desktop: None,
            ..
        })
    )
}

/// With whole-page pointers, code `style.value`: a box whose props set
/// `backdrop` needs `surface: inverse` and a `scrim` (B8); `tracks` with
/// `columns` (B6); a per-screen value with only its base (B21).
pub fn check_layout(root: &Node) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut held = vec![];
    for (path, n) in root.walk() {
        let at = format!("/doc{}", doc_pointer(&path));
        let mut bad = |key: &str| out.push((format!("{at}/style/{key}"), "style.value".into()));
        let s = n.style.unwrap_or_default();
        let backdrop = n.props.get("backdrop").and_then(Value::as_str);
        if backdrop.is_some_and(|b| !b.is_empty()) {
            if s.surface != Some(Surface::Band(Band::Inverse)) {
                bad("surface");
            }
            if s.scrim.is_none() {
                bad("scrim");
            }
        }
        if s.tracks.is_some() && s.columns.is_some() {
            bad("tracks");
        }
        // Both write the block's one animation on the same axis: a block takes one.
        if s.enter.is_some() && s.scroll.is_some() {
            bad("scroll");
        }
        // A held scene is one block (two that both stay would lie on each other) with at least
        // two entering blocks in it: with fewer nothing would play, an empty stretch of scrolling.
        let entering = || {
            let entering = n
                .walk()
                .filter(|(_, x)| x.style.is_some_and(|st| st.enter.is_some()));
            entering.count() >= 2
        };
        if n.type_ == SECTION && s.hold.is_some() && (n.children.len() != 1 || !entering()) {
            held.push((
                format!("/doc/sections/{}/hold", path[0]),
                "style.value".into(),
            ));
        }
        let alone = [
            ("direction", base_alone(&s.direction)),
            ("columns", base_alone(&s.columns)),
            ("align", base_alone(&s.align)),
            ("justify", base_alone(&s.justify)),
            ("pad", base_alone(&s.pad)),
            ("span", base_alone(&s.span)),
            ("span_rows", base_alone(&s.span_rows)),
            ("stay", base_alone(&s.stay)),
        ];
        for (key, _) in alone.into_iter().filter(|(_, a)| *a) {
            bad(key);
        }
    }
    out.extend(held);
    out
}
