//! Which packs this build can apply, for the tests that apply every pack: a
//! pack that lists a module left out of the build is not for it.
//!
//! Only a module whose feature is off is a reason. A pack that names anything
//! else this build does not know stays in, and fails where it is applied.

use std::path::Path;

const LEFT_OUT: &[(&str, bool)] = &[
    ("leads", !cfg!(feature = "leads")),
    ("appointments", !cfg!(feature = "appointments")),
    ("shop", !cfg!(feature = "shop")),
    ("licenses", !cfg!(feature = "licenses")),
    ("journeys", !cfg!(feature = "journeys")),
    ("redirects", !cfg!(feature = "redirects")),
    ("seo", !cfg!(feature = "seo")),
    ("aliases", !cfg!(feature = "aliases")),
];

/// Whether every module the pack in `dir` lists is in this build.
pub fn for_this_build(dir: &Path) -> bool {
    let text = std::fs::read_to_string(dir.join("pack.json")).unwrap();
    let pack: serde_json::Value = serde_json::from_str(&text).unwrap();
    !pack["modules"].as_array().into_iter().flatten().any(|m| {
        LEFT_OUT
            .iter()
            .any(|(id, out)| *out && m.as_str() == Some(id))
    })
}
