//! Every folder the server embeds at compile time (`#[folder = "../../x/"]`)
//! must be copied into the release Docker build (`deploy/Dockerfile`).
//!
//! v0.18.9 was tagged and then failed to build: `/whats-new` embeds
//! `docs/releases/`, the Dockerfile copied only `crates`, `themes`, `packs` and
//! the dashboard build, and CI never builds that image. This test is the CI side.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `#[folder = "../../docs/releases/"]` -> `docs/releases`.
fn embedded_folders() -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root().join("crates/server/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            let line = line.trim();
            if let Some(dir) = line
                .strip_prefix("#[folder = \"../../")
                .and_then(|rest| rest.split('"').next())
            {
                found.push(dir.trim_end_matches('/').to_string());
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

/// Destinations of the Dockerfile's `COPY ... <dest>` lines, as repo-relative paths.
fn copied_destinations() -> Vec<String> {
    std::fs::read_to_string(root().join("deploy/Dockerfile"))
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("COPY ") && !l.contains("<<"))
        .filter_map(|l| l.split_whitespace().last())
        .map(|d| d.trim_start_matches("./").trim_end_matches('/').to_string())
        .collect()
}

#[test]
fn every_embedded_folder_reaches_the_docker_build() {
    let dests = copied_destinations();
    let folders = embedded_folders();
    assert!(
        !folders.is_empty(),
        "found no #[folder = \"../../...\"] embeds: did the pattern change?"
    );
    for dir in folders {
        assert!(
            dests
                .iter()
                .any(|d| dir == *d || dir.starts_with(&format!("{d}/"))),
            "crates/server embeds `{dir}` but deploy/Dockerfile never copies it, so the release build fails. \
             Add `COPY {dir} ./{dir}` before the cargo build (copied: {dests:?})."
        );
    }
}
