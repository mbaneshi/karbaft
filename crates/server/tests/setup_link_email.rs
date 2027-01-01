//! `karb user create-owner --setup-link --email`, against a stand-in for Resend on this
//! machine. No real key, address or mail.

use assert_cmd::Command;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const TO: &str = "owner-made-up@example.pt";

type Seen = Arc<Mutex<Vec<String>>>;

/// Answers every request with `status` and keeps what was asked.
fn stand_in(status: &'static str) -> (String, Seen) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap());
    let seen = Seen::default();
    let kept = seen.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            let mut got = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = s.read(&mut buf).unwrap_or(0);
                got.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&got);
                let whole = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    head.to_lowercase()
                        .lines()
                        .find_map(|h| h.strip_prefix("content-length:")?.trim().parse().ok())
                        .is_some_and(|len: usize| body.len() >= len)
                });
                if n == 0 || whole {
                    break;
                }
            }
            kept.lock()
                .unwrap()
                .push(String::from_utf8_lossy(&got).into_owned());
            let body = r#"{"id":"made-up-id","name":"made_up_error"}"#;
            let _ = write!(
                s,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (base, seen)
}

fn write_config(dir: &Path, lane: &str, api_base: Option<&str>) -> PathBuf {
    let key = dir.join("resend.key");
    std::fs::write(&key, "made-up-key\n").unwrap();
    let resend = api_base.map_or(String::new(), |base| {
        format!(
            "[resend]\nkey_file = {key:?}\nfrom = \"Site <hello@example.pt>\"\napi_base = {base:?}\n"
        )
    });
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"https://site.example.pt/\"\n\
             lane = {lane:?}\ncountry = \"PT\"\n{resend}",
            dir.join("data")
        ),
    )
    .unwrap();
    path
}

fn create_owner(cfg: &Path, email: &str) -> std::process::Output {
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "create-owner", "owner", "--setup-link", "--email"])
        .arg(email)
        .arg("--config")
        .arg(cfg)
        .output()
        .unwrap()
}

/// Whether any file under `dir` holds `needle`.
fn holds(dir: &Path, needle: &str) -> bool {
    std::fs::read_dir(dir).unwrap().any(|e| {
        let p = e.unwrap().path();
        if p.is_dir() {
            holds(&p, needle)
        } else {
            std::fs::read(&p)
                .unwrap()
                .windows(needle.len())
                .any(|w| w == needle.as_bytes())
        }
    })
}

#[test]
fn an_iran_site_with_the_block_does_not_start() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path(), "iran", Some("http://127.0.0.1:1/"));
    let out = create_owner(&cfg, TO);
    assert!(!out.status.success());
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(
        said.contains("[resend]") && said.contains("foreign"),
        "{said}"
    );
    assert!(!dir.path().join("data").exists());
}

#[test]
fn a_sent_link_is_not_printed_or_kept() {
    let (base, seen) = stand_in("200 OK");
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path(), "foreign", Some(&base));
    let out = create_owner(&cfg, TO);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    assert!(out.stdout.is_empty());

    let asked = seen.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    let body: serde_json::Value =
        serde_json::from_str(asked[0].split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body["to"][0], TO);
    assert_eq!(body["subject"], "O seu site site.example.pt está pronto");
    let text = body["text"].as_str().unwrap();
    let token = text
        .split_once("https://site.example.pt/admin/setup?token=")
        .unwrap()
        .1
        .trim();
    assert!(token.len() >= 20, "{text}");
    assert!(!said.contains(token) && !said.contains(TO), "{said}");
    let data = dir.path().join("data");
    assert!(!holds(&data, token) && !holds(&data, TO));
}

#[test]
fn a_link_that_could_not_be_sent_is_printed() {
    let (base, seen) = stand_in("500 Internal Server Error");
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path(), "foreign", Some(&base));
    let out = create_owner(&cfg, TO);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    let token = String::from_utf8(out.stdout).unwrap();
    let token = token.trim();
    assert!(token.len() >= 20);
    assert!(said.contains("not sent by e-mail"), "{said}");
    assert!(!said.contains(token) && !said.contains(TO), "{said}");
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn what_cannot_be_sent_is_refused_before_the_owner_exists() {
    let (base, seen) = stand_in("200 OK");
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path(), "foreign", None);
    assert!(!create_owner(&cfg, TO).status.success(), "no [resend]");
    let cfg = write_config(dir.path(), "foreign", Some(&base));
    assert!(!create_owner(&cfg, "not-an-address").status.success());
    assert!(seen.lock().unwrap().is_empty());
    assert!(create_owner(&cfg, TO).status.success());
}

fn setup_link(cfg: &Path, email: &str) -> std::process::Output {
    Command::cargo_bin("karb")
        .unwrap()
        .args(["user", "setup-link", "owner", "--email"])
        .arg(email)
        .arg("--config")
        .arg(cfg)
        .output()
        .unwrap()
}

fn sent_text(request: &str) -> String {
    let body: serde_json::Value =
        serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
    body["text"].as_str().unwrap().to_owned()
}

#[test]
fn a_new_link_is_sent_the_same_way() {
    let (base, seen) = stand_in("200 OK");
    let dir = tempfile::tempdir().unwrap();
    let cfg = write_config(dir.path(), "foreign", Some(&base));
    assert!(create_owner(&cfg, TO).status.success());
    // An address that cannot be used leaves the first link as it was.
    assert!(!setup_link(&cfg, "not-an-address").status.success());
    assert_eq!(seen.lock().unwrap().len(), 1);

    let out = setup_link(&cfg, TO);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    assert!(out.stdout.is_empty());
    let asked = seen.lock().unwrap().clone();
    assert_eq!(asked.len(), 2);
    assert_ne!(sent_text(&asked[0]), sent_text(&asked[1]));
    let key = |r: &str| {
        r.lines()
            .find(|l| l.to_lowercase().starts_with("idempotency-key:"))
            .unwrap()
            .to_owned()
    };
    assert_ne!(key(&asked[0]), key(&asked[1]));
    assert!(!said.contains(TO) && !said.contains("token="), "{said}");
}
