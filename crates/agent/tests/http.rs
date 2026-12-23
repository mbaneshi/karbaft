//! HTTP behaviour of the agent: signed requests, replay, verbs, status.

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use karb_agent::{AgentState, Config, Ops, router, self_test};
use karb_fleet_proto::{Capabilities, Pong, SigningKey, StatusReport, new_nonce};
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use std::io::Write;
use std::sync::Arc;
use tower::ServiceExt;

const NOW: i64 = 1_765_400_000;

fn key() -> SigningKey {
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    SigningKey::from_pkcs8(pkcs8.as_ref()).unwrap()
}

fn config(key: &SigningKey, extra: &str) -> Config {
    let text = format!(
        "host_id = \"host-1\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{}\"]\n{extra}",
        key.public_key().to_base64()
    );
    Config::parse(&text).unwrap()
}

struct FakeOps(Result<Vec<u8>, String>);

#[async_trait::async_trait]
impl Ops for FakeOps {
    async fn status_json(&self) -> anyhow::Result<Vec<u8>> {
        self.0.clone().map_err(anyhow::Error::msg)
    }
}

const CTL_JSON: &str = r#"[
{"site":"alpha","domain":"alpha.example","unit":"active","version":"0.12.0","ready":true,"newest_backup":"karb-20261211T033000Z.db","care":{"backup_bytes":4096,"oldest_backup":"karb-20261112T033000Z.db","check_ok":true,"restored_at":null},"usage":{"memory_bytes":1048576,"run":"ab","a_later_field":1}},
  {"site":"beta","domain":"beta.example","unit":"failed","version":null,"ready":false,"newest_backup":null,"extra":"ignored","usage":{"memory_bytes":"not a number"}}
]"#;

fn app_with(cfg: Config, ops: FakeOps) -> Router {
    let state = AgentState::new(cfg, Arc::new(ops), Arc::new(|| NOW)).unwrap();
    router(state)
}

fn app(key: &SigningKey) -> Router {
    app_with(config(key, ""), FakeOps(Ok(CTL_JSON.as_bytes().to_vec())))
}

fn signed(key: &SigningKey, method: &str, path: &str, body: Vec<u8>, ts: i64) -> Request<Body> {
    let nonce = new_nonce();
    signed_with_nonce(key, method, path, body, ts, &nonce)
}

fn signed_with_nonce(
    key: &SigningKey,
    method: &str,
    path: &str,
    body: Vec<u8>,
    ts: i64,
    nonce: &str,
) -> Request<Body> {
    signed_for_host(key, "host-1", method, path, body, ts, nonce)
}

fn signed_for_host(
    key: &SigningKey,
    host: &str,
    method: &str,
    path: &str,
    body: Vec<u8>,
    ts: i64,
    nonce: &str,
) -> Request<Body> {
    let h = key.sign_request(host, method, path, &body, ts, nonce);
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::from(body))
        .unwrap();
    h.apply(req.headers_mut());
    req
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, Bytes) {
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    (status, headers, body)
}

#[tokio::test]
async fn signed_ping_is_200() {
    let k = key();
    let (status, _, body) = send(&app(&k), signed(&k, "GET", "/v1/ping", vec![], NOW)).await;
    assert_eq!(status, StatusCode::OK);
    let pong: Pong = serde_json::from_slice(&body).unwrap();
    assert_eq!(pong.host_id, "host-1");
    assert!(!pong.agent_version.is_empty());
}

#[tokio::test]
async fn unsigned_is_401() {
    let k = key();
    let req = Request::get("/v1/ping").body(Body::empty()).unwrap();
    let (status, _, body) = send(&app(&k), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty(), "401 must carry no body");
}

#[tokio::test]
async fn unsigned_unknown_path_is_401() {
    let k = key();
    let req = Request::get("/v1/nope").body(Body::empty()).unwrap();
    let (status, _, body) = send(&app(&k), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty());
}

#[tokio::test]
async fn wrong_key_is_401() {
    let trusted = key();
    let other = key();
    let (status, _, body) = send(
        &app(&trusted),
        signed(&other, "GET", "/v1/ping", vec![], NOW),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty());
}

#[tokio::test]
async fn request_signed_for_another_host_is_401() {
    let k = key();
    let req = signed_for_host(&k, "host-2", "GET", "/v1/ping", vec![], NOW, &new_nonce());
    let (status, _, body) = send(&app(&k), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty());
}

#[tokio::test]
async fn tampered_path_is_401() {
    let k = key();
    let mut req = signed(&k, "GET", "/v1/ping", vec![], NOW);
    *req.uri_mut() = "/v1/status".parse().unwrap();
    let (status, _, _) = send(&app(&k), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn stale_timestamp_is_401() {
    let k = key();
    let (status, _, body) = send(&app(&k), signed(&k, "GET", "/v1/ping", vec![], NOW - 61)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty());
}

#[tokio::test]
async fn future_timestamp_is_401() {
    let k = key();
    let (status, _, _) = send(&app(&k), signed(&k, "GET", "/v1/ping", vec![], NOW + 61)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn timestamp_at_window_edge_is_200() {
    let k = key();
    let a = app(&k);
    let (s1, _, _) = send(&a, signed(&k, "GET", "/v1/ping", vec![], NOW - 60)).await;
    let (s2, _, _) = send(&a, signed(&k, "GET", "/v1/ping", vec![], NOW + 60)).await;
    assert_eq!((s1, s2), (StatusCode::OK, StatusCode::OK));
}

#[tokio::test]
async fn replayed_nonce_is_401() {
    let k = key();
    let a = app(&k);
    let nonce = new_nonce();
    let (first, _, _) = send(
        &a,
        signed_with_nonce(&k, "GET", "/v1/ping", vec![], NOW, &nonce),
    )
    .await;
    let (second, _, body) = send(
        &a,
        signed_with_nonce(&k, "GET", "/v1/ping", vec![], NOW, &nonce),
    )
    .await;
    assert_eq!(first, StatusCode::OK);
    assert_eq!(second, StatusCode::UNAUTHORIZED);
    assert!(body.is_empty());
}

#[tokio::test]
async fn failed_verification_does_not_burn_the_nonce() {
    // A forged request carrying a nonce must not block the real one.
    let k = key();
    let other = key();
    let a = app(&k);
    let nonce = new_nonce();
    let (forged, _, _) = send(
        &a,
        signed_with_nonce(&other, "GET", "/v1/ping", vec![], NOW, &nonce),
    )
    .await;
    let (real, _, _) = send(
        &a,
        signed_with_nonce(&k, "GET", "/v1/ping", vec![], NOW, &nonce),
    )
    .await;
    assert_eq!(forged, StatusCode::UNAUTHORIZED);
    assert_eq!(real, StatusCode::OK);
}

#[tokio::test]
async fn status_merges_ops_and_offsite() {
    let k = key();
    let dir = tempfile::tempdir().unwrap();
    let offsite = dir.path().join("offsite-status.json");
    std::fs::write(
        &offsite,
        r#"{"sent_at":"2026-12-11T04:30:12Z","sites":[
            {"site":"alpha","file":"karb-20261211T033000Z.db","db_sha256":"aa","gpg_sha256":"bb"},
            {"site":"beta","file":"karb-20261211T033100Z.db","db_sha256":"cc","gpg_sha256":"dd"}]}"#,
    )
    .unwrap();
    let extra = format!(
        "offsite_status = \"{}\"\ndisk_path = \"{}\"\n",
        offsite.display(),
        dir.path().display()
    );
    let a = app_with(
        config(&k, &extra),
        FakeOps(Ok(CTL_JSON.as_bytes().to_vec())),
    );
    let (status, _, body) = send(&a, signed(&k, "GET", "/v1/status", vec![], NOW)).await;
    assert_eq!(status, StatusCode::OK);
    let r: StatusReport = serde_json::from_slice(&body).unwrap();
    assert_eq!(r.protocol, "v1");
    assert_eq!(r.host_id, "host-1");
    assert_eq!(r.generated_at, "2025-12-10T20:53:20Z");
    assert!(r.disk_free_bytes.is_some_and(|n| n > 0));
    assert!(r.disk_total_bytes >= r.disk_free_bytes, "{r:?}");
    assert_eq!(r.sites.len(), 2);
    let alpha = &r.sites[0];
    assert_eq!(alpha.site, "alpha");
    assert_eq!(alpha.domain, "alpha.example");
    assert_eq!(alpha.unit, "active");
    assert_eq!(alpha.version.as_deref(), Some("0.12.0"));
    assert!(alpha.ready);
    assert_eq!(
        alpha.newest_backup_at.as_deref(),
        Some("2026-12-11T03:30:00Z")
    );
    let beta = &r.sites[1];
    assert!(!beta.ready);
    assert_eq!(beta.version, None);
    assert_eq!(beta.newest_backup_at, None);
    // The host's numbers are passed on, the oldest copy's name as its time.
    let care = alpha.care.as_ref().expect("alpha has numbers");
    assert_eq!(care.backup_bytes, Some(4096));
    assert_eq!(care.check_ok, Some(true));
    assert_eq!(care.restored_at, None);
    assert!(
        care.oldest_backup_at
            .as_deref()
            .is_some_and(|t| t.starts_with("2026-11-12T03:30:00")),
        "{care:?}"
    );
    assert_eq!(beta.care, None, "a host without the jobs sends none");
    // Usage passes through; one this agent cannot read is left out.
    let usage = alpha.usage.as_ref().expect("alpha reports usage");
    assert_eq!(usage.memory_bytes, Some(1_048_576));
    assert_eq!(usage.run.as_deref(), Some("ab"));
    assert_eq!(beta.usage, None);
    let off = r.offsite.expect("offsite present");
    assert_eq!(off.sent_at, "2026-12-11T04:30:12Z");
    assert_eq!(off.sites, vec!["alpha".to_string(), "beta".to_string()]);
}

#[tokio::test]
async fn status_without_offsite_file_is_none() {
    let k = key();
    let dir = tempfile::tempdir().unwrap();
    let extra = format!(
        "offsite_status = \"{}\"\n",
        dir.path().join("missing.json").display()
    );
    let a = app_with(
        config(&k, &extra),
        FakeOps(Ok(CTL_JSON.as_bytes().to_vec())),
    );
    let (status, _, body) = send(&a, signed(&k, "GET", "/v1/status", vec![], NOW)).await;
    assert_eq!(status, StatusCode::OK);
    let r: StatusReport = serde_json::from_slice(&body).unwrap();
    assert!(r.offsite.is_none());
}

#[tokio::test]
async fn status_with_unreadable_or_malformed_offsite_is_none_and_200() {
    use std::os::unix::fs::PermissionsExt;
    let k = key();
    let dir = tempfile::tempdir().unwrap();
    let malformed = dir.path().join("malformed.json");
    std::fs::write(&malformed, "{not json").unwrap();
    let unreadable = dir.path().join("unreadable.json");
    std::fs::write(&unreadable, r#"{"sent_at":"t","sites":[]}"#).unwrap();
    std::fs::set_permissions(&unreadable, std::fs::Permissions::from_mode(0o000)).unwrap();
    let mut cases = vec![&malformed];
    // Root reads a file whatever its mode, so that case cannot be set up.
    if std::fs::read(&unreadable).is_ok() {
        eprintln!("skipped: the unreadable case, this user can read a 0000 file");
    } else {
        cases.push(&unreadable);
    }
    for p in cases {
        let extra = format!("offsite_status = \"{}\"\n", p.display());
        let a = app_with(
            config(&k, &extra),
            FakeOps(Ok(CTL_JSON.as_bytes().to_vec())),
        );
        let (status, _, body) = send(&a, signed(&k, "GET", "/v1/status", vec![], NOW)).await;
        assert_eq!(status, StatusCode::OK);
        let r: StatusReport = serde_json::from_slice(&body).unwrap();
        assert!(r.offsite.is_none());
    }
}

#[tokio::test]
async fn status_disk_free_is_none_when_unreadable() {
    let k = key();
    let a = app_with(
        config(&k, "disk_path = \"/nonexistent/karb-agent-disk\"\n"),
        FakeOps(Ok(CTL_JSON.as_bytes().to_vec())),
    );
    let (status, _, body) = send(&a, signed(&k, "GET", "/v1/status", vec![], NOW)).await;
    assert_eq!(status, StatusCode::OK);
    let r: StatusReport = serde_json::from_slice(&body).unwrap();
    assert_eq!(r.disk_free_bytes, None);
    assert_eq!(r.disk_total_bytes, None);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(v["disk_free_bytes"].is_null());
}

async fn assert_ops_failed(ops: FakeOps) {
    let k = key();
    let a = app_with(config(&k, ""), ops);
    let (status, headers, body) = send(&a, signed(&k, "GET", "/v1/status", vec![], NOW)).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(
        headers.get("content-type").unwrap(),
        "application/problem+json"
    );
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(v["type"].as_str().unwrap().ends_with("ops_failed"));
    assert_eq!(v["status"], 502);
    let text = String::from_utf8_lossy(&body);
    assert!(!text.contains("SECRET-STDERR"), "no ops detail in the body");
}

#[tokio::test]
async fn ops_failure_is_502() {
    assert_ops_failed(FakeOps(Err("SECRET-STDERR exit 1".into()))).await;
}

#[tokio::test]
async fn malformed_ops_json_is_502() {
    assert_ops_failed(FakeOps(Ok(b"SECRET-STDERR not json".to_vec()))).await;
    assert_ops_failed(FakeOps(Ok(br#"{"site":"alpha"}"#.to_vec()))).await;
}

#[tokio::test]
async fn capabilities_lists_allowed_verbs_only() {
    let k = key();
    let a = app_with(
        config(&k, "allowed_verbs = [\"ping\", \"capabilities\"]\n"),
        FakeOps(Ok(CTL_JSON.as_bytes().to_vec())),
    );
    let (status, _, body) = send(&a, signed(&k, "GET", "/v1/capabilities", vec![], NOW)).await;
    assert_eq!(status, StatusCode::OK);
    let c: Capabilities = serde_json::from_slice(&body).unwrap();
    assert_eq!(c.protocol, "v1");
    assert_eq!(c.host_id, "host-1");
    let names: Vec<_> = c.verbs.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, vec!["ping", "capabilities"]);
    assert!(c.verbs.iter().all(|v| v.version == 1));
    assert_eq!(c.transports, vec!["http".to_string()]);

    let (disallowed, _, _) = send(&a, signed(&k, "GET", "/v1/status", vec![], NOW)).await;
    let (unknown, _, _) = send(&a, signed(&k, "GET", "/v1/reboot", vec![], NOW)).await;
    assert_eq!(disallowed, StatusCode::NOT_FOUND);
    assert_eq!(unknown, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn wrong_method_is_404() {
    let k = key();
    let (status, _, _) = send(&app(&k), signed(&k, "POST", "/v1/ping", vec![], NOW)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn oversized_body_rejected() {
    let k = key();
    let body = vec![b'a'; 65 * 1024];
    let (status, _, _) = send(&app(&k), signed(&k, "POST", "/v1/ping", body, NOW)).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn dotdot_path_is_404_before_auth() {
    let k = key();
    let req = Request::get("/v1/../v1/ping").body(Body::empty()).unwrap();
    let (status, _, _) = send(&app(&k), req).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

fn write_config(text: &str) -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(text.as_bytes()).unwrap();
    f
}

#[test]
fn self_test_refuses_wildcard_listen() {
    let k = key();
    for listen in ["0.0.0.0:7700", "[::]:7700"] {
        let f = write_config(&format!(
            "host_id = \"host-1\"\nlisten = \"{listen}\"\ntrusted_keys = [\"{}\"]\nops_command = [\"/bin/sh\"]\n",
            k.public_key().to_base64()
        ));
        let mut out = Vec::new();
        let err = self_test(f.path(), &mut out).unwrap_err();
        assert!(err.to_string().contains("listen"), "{err}");
    }
}

/// A fake ops wrapper: prints `body` and exits with `code`. Run it through
/// `/bin/sh` (see `self_test_with_ops`), not exec'd directly: another test
/// thread forking while this file is open for writing makes exec fail with
/// ETXTBSY ("text file busy"), a flake seen in CI.
fn fake_ops(dir: &tempfile::TempDir, body: &str, code: i32) -> String {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.path().join("ops.sh");
    std::fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s' '{body}'\nexit {code}\n"),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.display().to_string()
}

fn self_test_with_ops(ops: &str) -> (anyhow::Result<Config>, String) {
    let k = key();
    let f = write_config(&format!(
        "host_id = \"host-1\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{}\"]\nops_command = [\"/bin/sh\", \"{ops}\"]\n",
        k.public_key().to_base64()
    ));
    let mut out = Vec::new();
    let r = self_test(f.path(), &mut out);
    (r, String::from_utf8(out).unwrap())
}

#[test]
fn self_test_passes_on_a_good_config() {
    let dir = tempfile::tempdir().unwrap();
    let (r, text) = self_test_with_ops(&fake_ops(&dir, "[]", 0));
    r.unwrap();
    assert_eq!(text.lines().count(), 5, "{text}");
    assert!(text.contains("ok    ops command runs status"), "{text}");
}

#[test]
fn self_test_fails_when_ops_exits_nonzero() {
    let dir = tempfile::tempdir().unwrap();
    let (r, text) = self_test_with_ops(&fake_ops(&dir, "[]", 3));
    assert!(r.is_err());
    assert!(text.contains("FAIL  ops command runs status"), "{text}");
}

#[test]
fn self_test_fails_when_ops_prints_non_json() {
    let dir = tempfile::tempdir().unwrap();
    let (r, text) = self_test_with_ops(&fake_ops(&dir, "SECRET-not-json", 0));
    assert!(r.is_err());
    assert!(text.contains("FAIL  ops command runs status"), "{text}");
    assert!(
        !text.contains("SECRET"),
        "output must not be echoed: {text}"
    );
}

#[test]
fn self_test_rejects_bad_key_and_missing_command() {
    let f = write_config(
        "host_id = \"host-1\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"bm90LWEta2V5\"]\n",
    );
    assert!(self_test(f.path(), &mut Vec::new()).is_err());
    let k = key();
    let f = write_config(&format!(
        "host_id = \"host-1\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{}\"]\nops_command = [\"/nonexistent/karb-agent-ops\"]\n",
        k.public_key().to_base64()
    ));
    assert!(self_test(f.path(), &mut Vec::new()).is_err());
}

#[test]
fn config_rejects_bad_values() {
    let k = key().public_key().to_base64();
    let bad = [
        format!("host_id = \"Host_1\"\nlisten = \"10.0.0.1:1\"\ntrusted_keys = [\"{k}\"]\n"),
        "host_id = \"h\"\nlisten = \"10.0.0.1:1\"\ntrusted_keys = []\n".to_string(),
        format!(
            "host_id = \"h\"\nlisten = \"10.0.0.1:1\"\ntrusted_keys = [\"{k}\"]\nallowed_verbs = [\"reboot\"]\n"
        ),
        format!(
            "host_id = \"h\"\nlisten = \"10.0.0.1:1\"\ntrusted_keys = [\"{k}\"]\nops_command = []\n"
        ),
        format!(
            "host_id = \"h\"\nlisten = \"10.0.0.1:1\"\ntrusted_keys = [\"{k}\"]\nsurprise = 1\n"
        ),
    ];
    for text in bad {
        assert!(Config::parse(&text).is_err(), "accepted: {text}");
    }
}

#[test]
fn config_defaults() {
    let k = key();
    let c = config(&k, "");
    assert_eq!(c.allowed_verbs, vec!["ping", "status", "capabilities"]);
    assert_eq!(
        c.ops_command,
        vec!["sudo", "-n", "/usr/local/sbin/karb-agent-ops"]
    );
    assert_eq!(
        c.offsite_status.as_deref(),
        Some(std::path::Path::new(
            "/var/lib/karb-offsite/offsite-status.json"
        ))
    );
    assert_eq!(c.disk_path, std::path::Path::new("/var/lib"));
    assert_eq!(
        c.spool_dir,
        std::path::Path::new("/var/lib/karb-agent/jobs")
    );
    assert_eq!(
        c.state_dir,
        std::path::Path::new("/var/lib/karb-agent/state")
    );
    assert_eq!(
        c.result_dir,
        std::path::Path::new("/var/lib/karb-agent/results")
    );
}
