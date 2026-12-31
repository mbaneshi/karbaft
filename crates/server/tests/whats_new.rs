//! #456: the public "What's new" page renders the release notes in
//! docs/releases, newest first, Persian, with no foreign URL.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::config::Config;
use karb_server::app::build_app;
use karb_server::whats_new::{one_note, releases};
use std::path::Path;
use tower::ServiceExt;

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn lists_the_notes_newest_first_without_foreign_urls() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let (status, body) = get(&app, "/whats-new").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("dir=\"rtl\""), "Persian, RTL");
    let at = |v: &str| {
        body.find(&format!("id=\"v{v}\""))
            .unwrap_or_else(|| panic!("note {v} missing"))
    };
    assert!(at("0.18.8") < at("0.18.7"), "newest first");
    assert!(at("0.18.7") < at("0.18.6"), "newest first");
    // No foreign asset may load: the site's footer credit is an ordinary
    // outbound link, but nothing is fetched from another origin.
    for external in [
        "src=\"http",
        "src=\"//",
        "url(http",
        "url(//",
        "url(\"http",
        "@import",
        "rel=\"stylesheet\"",
        "<link rel=\"preload\" href=\"http",
    ] {
        assert!(!body.contains(external), "foreign asset: {external}");
    }
    assert!(
        !body.contains("http://") && body.matches("https://").count() <= 1,
        "the only absolute URL is the footer credit link"
    );
}

#[tokio::test]
async fn the_page_does_not_need_a_cms_page_and_is_not_the_not_found_page() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let (status, body) = get(&app, "/whats-new").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("صفحه پیدا نشد"));
}

const OWNER: &str = "## چه چیزی برای صاحب سایت تغییر کرد";
const SERVER: &str = "## برای مدیر سرور";

/// A version written as one file and the same version written as a folder of
/// pieces are the same note, so the same page.
#[test]
fn a_folder_of_pieces_reads_as_the_single_file() {
    let single = format!("# نسخهٔ ۱\n\n{OWNER}\n\n- الف\n- ب\n\n{SERVER}\n\n- پ\n  ادامه\n- ت\n");
    // The first piece has nothing for the owner; its heading comes first all the same.
    let pieces = [
        format!("{SERVER}\n\n- پ\n  ادامه\n"),
        format!("{OWNER}\n\n- الف\n\n{SERVER}\n\n- ت\n"),
        format!("{OWNER}\n\n- ب"),
    ];
    let one = one_note(&[single]);
    assert_eq!(one_note(&pieces), one);
    assert_eq!(
        karb_server::markdown::markdown_to_html(&one_note(&pieces)),
        karb_server::markdown::markdown_to_html(&one)
    );
    // A file and a folder of one version are one note too: the file comes first.
    let begun = format!("# نسخهٔ ۱\n\n{OWNER}\n\n- الف\n\n{SERVER}\n\n- پ\n  ادامه\n");
    let later = format!("{OWNER}\n\n- ب\n\n{SERVER}\n\n- ت\n");
    assert_eq!(one_note(&[begun, later]), one);
}

/// Several files lose no line but their titles: every note that is there is
/// read together with a piece, as if its version got a folder.
#[test]
fn a_note_and_a_piece_lose_no_line() {
    let piece = format!("{SERVER}\n\n- قطعهٔ آزمایشی\n");
    let mut before_a_heading = 0;
    for release in releases() {
        let one = one_note(&[release.body.clone(), piece.clone()]);
        let lines: Vec<&str> = one.lines().collect();
        for line in release.body.lines().chain(piece.lines()) {
            let kept = line.trim().is_empty() || lines.contains(&line);
            assert!(kept, "v{} loses: {line}", release.version);
        }
        let first = release.body.lines().find(|l| !l.trim().is_empty());
        before_a_heading += usize::from(first.is_some_and(|l| !l.starts_with("## ")));
    }
    assert!(
        before_a_heading > 0,
        "no note begins with a sentence: the case is not tried"
    );
}

/// Every single file that is there reads as it always did: all of it but its
/// title, not a line moved.
#[test]
fn a_single_file_is_untouched() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/releases");
    let mut read = 0;
    for release in releases() {
        let name = format!("v{}", release.version);
        if dir.join(&name).is_dir() {
            continue;
        }
        let text = std::fs::read_to_string(dir.join(format!("{name}.md"))).unwrap();
        let body = text
            .trim_start()
            .strip_prefix("# ")
            .map_or(text.as_str(), |rest| {
                rest.split_once('\n').map_or("", |(_, body)| body)
            });
        assert_eq!(
            release.body,
            karb_server::brand::current().fill(body.trim(), "fa"),
            "{name}"
        );
        read += 1;
    }
    assert!(read > 40, "{read} notes read");
}

/// A piece's file holds one or both of the two headings, a list under each,
/// and no title: anything else would be lost or stand in a wrong place.
#[test]
fn every_piece_has_the_form() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/releases");
    for folder in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
        if !folder.is_dir() {
            continue;
        }
        for piece in std::fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().path())
        {
            let text = std::fs::read_to_string(&piece).unwrap();
            assert_eq!(wrong(&text), None, "{}", piece.display());
        }
    }
    let good = format!("{OWNER}\n\n- الف\n  ادامه\n\n{SERVER}\n\n- ب\n");
    assert_eq!(wrong(&good), None);
    for bad in [
        String::new(),
        format!("# نسخه\n{SERVER}\n- ب"),
        "## دیگر\n- ب".to_owned(),
        format!("{SERVER}\n"),
        format!("{OWNER}\n{SERVER}\n- ب"),
        format!("{SERVER}\n- ب\n{SERVER}\n- پ"),
        format!("{SERVER}\n- ب\nجمله"),
    ] {
        assert!(wrong(&bad).is_some(), "{bad:?}");
    }
}

/// What is wrong with a piece's text, if anything.
fn wrong(text: &str) -> Option<String> {
    let mut seen: Vec<(&str, usize)> = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        if line == OWNER || line == SERVER {
            if seen.iter().any(|(h, _)| *h == line) {
                return Some(format!("twice: {line}"));
            }
            seen.push((line, 0));
            continue;
        }
        let items = &mut seen.last_mut().map(|(_, n)| n);
        match items {
            Some(n) if line.starts_with("- ") => **n += 1,
            Some(n) if line.starts_with("  ") && **n > 0 => {}
            _ => {
                return Some(format!(
                    "neither one of the two headings nor an item: {line}"
                ));
            }
        }
    }
    let empty = seen.iter().any(|(_, n)| *n == 0);
    (seen.is_empty() || empty).then(|| "a heading with nothing under it, or no heading".to_owned())
}
