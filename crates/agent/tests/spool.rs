//! The lifecycle verbs (`provision`, `suspend`, `resume`) and `job`, through
//! the spool the root job runner reads.

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use karb_agent::spool::{JobRequest, Spool, SpoolError};
use karb_agent::{AgentState, Config, Ops, router};
use karb_fleet_proto::{
    Capabilities, ClientDetails, JobAccepted, JobState, ProvisionRequest, SideEffect, SigningKey,
    SiteJobRequest, new_nonce,
};
use ring::rand::SystemRandom;
use ring::signature::Ed25519KeyPair;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tower::ServiceExt;

const NOW: i64 = 1_765_400_000;
const ID: &str = "0123456789abcdef0123456789abcdef";
const ID2: &str = "fedcba9876543210fedcba9876543210";
const ID3: &str = "00112233445566778899aabbccddeeff";

fn key() -> SigningKey {
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    SigningKey::from_pkcs8(pkcs8.as_ref()).unwrap()
}

struct NoOps;

#[async_trait::async_trait]
impl Ops for NoOps {
    async fn status_json(&self) -> anyhow::Result<Vec<u8>> {
        Ok(b"[]".to_vec())
    }
}

/// A temporary host: spool, state and result directories.
struct Host {
    _root: tempfile::TempDir,
    spool: PathBuf,
    state: PathBuf,
    result: PathBuf,
}

impl Host {
    fn new() -> Host {
        let root = tempfile::tempdir().unwrap();
        let spool = root.path().join("jobs");
        let state = root.path().join("state");
        let result = root.path().join("results");
        for d in [&spool, &state, &result] {
            std::fs::create_dir(d).unwrap();
        }
        Host {
            _root: root,
            spool,
            state,
            result,
        }
    }

    fn spool(&self) -> Spool {
        Spool::new(&self.spool, &self.state, &self.result)
    }

    fn config(&self, key: &SigningKey) -> Config {
        let text = format!(
            "host_id = \"host-1\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{}\"]\n\
             allowed_verbs = [\"ping\", \"capabilities\", \"provision\", \"suspend\", \"resume\", \"relink\", \"job\"]\n\
             spool_dir = \"{}\"\nstate_dir = \"{}\"\nresult_dir = \"{}\"\n",
            key.public_key().to_base64(),
            self.spool.display(),
            self.state.display(),
            self.result.display(),
        );
        Config::parse(&text).unwrap()
    }

    fn app(&self, key: &SigningKey) -> Router {
        let state = AgentState::new(self.config(key), Arc::new(NoOps), Arc::new(|| NOW)).unwrap();
        router(state)
    }

    fn spool_names(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(&self.spool)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }
}

fn signed(key: &SigningKey, method: &str, path: &str, body: Vec<u8>) -> Request<Body> {
    let h = key.sign_request("host-1", method, path, &body, NOW, &new_nonce());
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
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

fn provision(id: &str) -> ProvisionRequest {
    ProvisionRequest {
        job_id: id.into(),
        site: "d1994".into(),
        pack: "professional".into(),
        release: Some("stable".into()),
        business_name: "کلینیک «تابان» 'x' \"y\" $(z) `w` {{city}}".into(),
        city: "شیراز".into(),
        details: ClientDetails::default(),
        look: None,
        sample_data: false,
        primary_color: None,
        accent_color: None,
    }
}

async fn post_json<T: serde::Serialize>(
    app: &Router,
    key: &SigningKey,
    path: &str,
    body: &T,
) -> (StatusCode, HeaderMap, Bytes) {
    let body = serde_json::to_vec(body).unwrap();
    send(app, signed(key, "POST", path, body)).await
}

fn mode(p: &Path) -> u32 {
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

#[tokio::test]
async fn provision_writes_job_and_vars_files() {
    let k = key();
    let h = Host::new();
    let (status, _, body) = post_json(&h.app(&k), &k, "/v1/provision", &provision(ID)).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let a: JobAccepted = serde_json::from_slice(&body).unwrap();
    assert_eq!(a.job_id, ID);

    assert_eq!(
        h.spool_names(),
        vec![format!("{ID}.job"), format!("{ID}.vars")],
        "no temporary file is left"
    );
    let job = h.spool.join(format!("{ID}.job"));
    let vars = h.spool.join(format!("{ID}.vars"));
    assert_eq!(
        std::fs::read_to_string(&job).unwrap(),
        format!("id={ID}\nverb=provision\nsite=d1994\npack=professional\nrelease=stable\n")
    );
    assert_eq!(
        std::fs::read_to_string(&vars).unwrap(),
        "business_name=کلینیک «تابان» 'x' \"y\" $(z) `w` {{city}}\ncity=شیراز\n"
    );
    assert_eq!(mode(&job), 0o600);
    assert_eq!(mode(&vars), 0o600);
}

#[tokio::test]
async fn provision_with_details_and_a_look_writes_them() {
    let k = key();
    let h = Host::new();
    let mut p = provision(ID);
    p.details = ClientDetails {
        phone: Some("021 0000 0000".into()),
        mobile: None,
        address: Some("خیابان نمونه، پلاک ۱ $(x) `y` {{city}}".into()),
        map_link: Some("https://example.com/map?q=1".into()),
        instagram: Some("example_page".into()),
        hours: Some("شنبه تا چهارشنبه ۹ تا ۱۷".into()),
        tagline: None,
    };
    p.look = Some("calm".into());
    p.sample_data = true;
    p.primary_color = Some("#112233".into());
    let (status, _, _) = post_json(&h.app(&k), &k, "/v1/provision", &p).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        std::fs::read_to_string(h.spool.join(format!("{ID}.job"))).unwrap(),
        format!(
            "id={ID}\nverb=provision\nsite=d1994\npack=professional\nrelease=stable\nlook=calm\nsample=1\nprimary=112233\n"
        )
    );
    assert_eq!(
        std::fs::read_to_string(h.spool.join(format!("{ID}.vars"))).unwrap(),
        "business_name=کلینیک «تابان» 'x' \"y\" $(z) `w` {{city}}\ncity=شیراز\n\
         phone=021 0000 0000\naddress=خیابان نمونه، پلاک ۱ $(x) `y` {{city}}\n\
         map_link=https://example.com/map?q=1\ninstagram=example_page\n\
         hours=شنبه تا چهارشنبه ۹ تا ۱۷\n",
        "what is set, in the pack's order; what is not set has no line"
    );
    // A look and no release: the look is the fifth line.
    let mut p = provision(ID2);
    p.release = None;
    p.look = Some("warm".into());
    let (status, _, _) = post_json(&h.app(&k), &k, "/v1/provision", &p).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        std::fs::read_to_string(h.spool.join(format!("{ID2}.job"))).unwrap(),
        format!("id={ID2}\nverb=provision\nsite=d1994\npack=professional\nlook=warm\n")
    );
}

#[tokio::test]
async fn a_request_without_the_new_fields_is_the_old_request() {
    let k = key();
    let h = Host::new();
    // The bytes a control room from before the details sends.
    let body = format!(
        r#"{{"job_id":"{ID}","site":"d1994","pack":"professional","business_name":"x","city":"y"}}"#
    );
    let (status, _, _) = send(
        &h.app(&k),
        signed(&k, "POST", "/v1/provision", body.into_bytes()),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        std::fs::read_to_string(h.spool.join(format!("{ID}.vars"))).unwrap(),
        "business_name=x\ncity=y\n"
    );
    assert_eq!(
        std::fs::read_to_string(h.spool.join(format!("{ID}.job"))).unwrap(),
        format!("id={ID}\nverb=provision\nsite=d1994\npack=professional\n")
    );
}

#[tokio::test]
async fn a_bad_detail_or_look_is_422_and_writes_nothing() {
    let k = key();
    let h = Host::new();
    type Change = Box<dyn Fn(&mut ProvisionRequest)>;
    let cases: Vec<Change> = vec![
        Box::new(|p| p.details.phone = Some("call me".into())),
        Box::new(|p| p.details.mobile = Some("0900\n0000000".into())),
        Box::new(|p| p.details.address = Some("ش".repeat(201))),
        Box::new(|p| p.details.address = Some("خط اول\nlook=warm".into())),
        Box::new(|p| p.details.map_link = Some("javascript:alert(1)".into())),
        Box::new(|p| p.details.instagram = Some("a b".into())),
        Box::new(|p| p.details.hours = Some(String::new())),
        Box::new(|p| p.details.tagline = Some("x\ry".into())),
        Box::new(|p| p.look = Some("Calm".into())),
        Box::new(|p| p.look = Some("calm\nrelease=x".into())),
        Box::new(|p| p.look = Some("default".into())),
        Box::new(|p| p.look = Some(String::new())),
        // Each value allowed, the file over its limit.
        Box::new(|p| {
            p.business_name = "ش".repeat(100);
            p.city = "ش".repeat(100);
            p.details.address = Some("𐎠".repeat(200));
            p.details.map_link = Some(format!("https://{}", "ش".repeat(292)));
            p.details.hours = Some("𐎠".repeat(80));
            p.details.tagline = Some("𐎠".repeat(100));
        }),
    ];
    for (i, change) in cases.iter().enumerate() {
        let mut p = provision(ID);
        change(&mut p);
        let (status, _, _) = post_json(&h.app(&k), &k, "/v1/provision", &p).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "case {i}");
        assert!(h.spool_names().is_empty(), "case {i}");
    }
}

#[tokio::test]
async fn provision_without_release_has_no_release_line() {
    let k = key();
    let h = Host::new();
    let mut p = provision(ID);
    p.release = None;
    let (status, _, _) = post_json(&h.app(&k), &k, "/v1/provision", &p).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        std::fs::read_to_string(h.spool.join(format!("{ID}.job"))).unwrap(),
        format!("id={ID}\nverb=provision\nsite=d1994\npack=professional\n")
    );
}

#[tokio::test]
async fn suspend_and_resume_write_a_job_without_vars() {
    let k = key();
    let h = Host::new();
    let app = h.app(&k);
    for (path, id, verb) in [
        ("/v1/suspend", ID, "suspend"),
        ("/v1/resume", ID2, "resume"),
        ("/v1/relink", ID3, "relink"),
    ] {
        let req = SiteJobRequest {
            job_id: id.into(),
            site: "d1994".into(),
        };
        let (status, _, body) = post_json(&app, &k, path, &req).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{path}");
        let a: JobAccepted = serde_json::from_slice(&body).unwrap();
        assert_eq!(a.job_id, id);
        assert_eq!(
            std::fs::read_to_string(h.spool.join(format!("{id}.job"))).unwrap(),
            format!("id={id}\nverb={verb}\nsite=d1994\n")
        );
        assert!(!h.spool.join(format!("{id}.vars")).exists());
    }
}

#[tokio::test]
async fn same_job_id_twice_is_one_job() {
    let k = key();
    let h = Host::new();
    let app = h.app(&k);
    let (s1, _, _) = post_json(&app, &k, "/v1/provision", &provision(ID)).await;
    let before = std::fs::read(h.spool.join(format!("{ID}.job"))).unwrap();
    // A retry, even with a changed body, is the same job: nothing is rewritten.
    let mut again = provision(ID);
    again.site = "other-site".into();
    let (s2, _, body) = post_json(&app, &k, "/v1/provision", &again).await;
    assert_eq!((s1, s2), (StatusCode::ACCEPTED, StatusCode::ACCEPTED));
    let a: JobAccepted = serde_json::from_slice(&body).unwrap();
    assert_eq!(a.job_id, ID);
    assert_eq!(
        std::fs::read(h.spool.join(format!("{ID}.job"))).unwrap(),
        before
    );
    assert_eq!(h.spool_names().len(), 2);

    // Once the runner has taken the job (job file gone, state file written),
    // the same id is still the same job.
    std::fs::remove_file(h.spool.join(format!("{ID}.job"))).unwrap();
    std::fs::remove_file(h.spool.join(format!("{ID}.vars"))).unwrap();
    std::fs::write(h.state.join(ID), "verb=provision\nsteps=queued\n").unwrap();
    let (s3, _, _) = post_json(&app, &k, "/v1/provision", &provision(ID)).await;
    assert_eq!(s3, StatusCode::ACCEPTED);
    assert!(h.spool_names().is_empty(), "no second job is queued");
}

async fn assert_422(h: &Host, path: &str, body: Vec<u8>) {
    let k = key();
    let (status, headers, resp) = send(&h.app(&k), signed(&k, "POST", path, body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        headers.get("content-type").unwrap(),
        "application/problem+json"
    );
    let v: serde_json::Value = serde_json::from_slice(&resp).unwrap();
    assert_eq!(v["status"], 422);
    assert!(h.spool_names().is_empty(), "nothing is written");
}

#[tokio::test]
async fn invalid_site_is_422_and_writes_nothing() {
    let h = Host::new();
    for site in ["ab", "../x", "Taban", "-x1", "a/bc"] {
        let mut p = provision(ID);
        p.site = site.into();
        assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
        let s = SiteJobRequest {
            job_id: ID.into(),
            site: site.into(),
        };
        assert_422(&h, "/v1/suspend", serde_json::to_vec(&s).unwrap()).await;
    }
}

#[tokio::test]
async fn invalid_id_pack_release_or_json_is_422() {
    let h = Host::new();
    let mut p = provision(ID);
    p.job_id = "not-a-job-id".into();
    assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
    let mut p = provision(ID);
    p.pack = "../professional".into();
    assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
    let mut p = provision(ID);
    p.release = Some("/opt/karb/bin".into());
    assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
    assert_422(&h, "/v1/provision", b"{not json".to_vec()).await;
    assert_422(&h, "/v1/resume", br#"{"job_id":"x"}"#.to_vec()).await;
}

#[tokio::test]
async fn free_text_over_100_chars_is_422() {
    let h = Host::new();
    // 100 Persian characters (200 bytes) are fine; 101 are not.
    let mut ok = provision(ID);
    ok.business_name = "ب".repeat(100);
    ok.city = "ش".repeat(100);
    let k = key();
    let (status, _, _) = post_json(&h.app(&k), &k, "/v1/provision", &ok).await;
    assert_eq!(status, StatusCode::ACCEPTED);

    let h = Host::new();
    let mut p = provision(ID);
    p.business_name = "ب".repeat(101);
    assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
    let mut p = provision(ID);
    p.city = "a".repeat(101);
    assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
}

#[tokio::test]
async fn free_text_with_newline_is_422() {
    let h = Host::new();
    for bad in ["a\nsite=evil", "a\rb", "a\0b", "tab\there", "\u{7f}"] {
        let mut p = provision(ID);
        p.business_name = bad.into();
        assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
        let mut p = provision(ID);
        p.city = bad.into();
        assert_422(&h, "/v1/provision", serde_json::to_vec(&p).unwrap()).await;
    }
}

#[tokio::test]
async fn full_spool_is_503() {
    let k = key();
    let h = Host::new();
    for i in 0..64 {
        std::fs::write(h.spool.join(format!("{i:032x}.job")), "x").unwrap();
    }
    let (status, headers, _) = post_json(&h.app(&k), &k, "/v1/provision", &provision(ID)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        headers.get("content-type").unwrap(),
        "application/problem+json"
    );
    assert!(!h.spool.join(format!("{ID}.job")).exists());
}

#[tokio::test]
async fn missing_spool_dir_is_502() {
    let k = key();
    let h = Host::new();
    std::fs::remove_dir(&h.spool).unwrap();
    let (status, _, body) = post_json(&h.app(&k), &k, "/v1/provision", &provision(ID)).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    let text = String::from_utf8_lossy(&body);
    assert!(
        !text.contains(&h.spool.display().to_string()),
        "no path in the body"
    );
}

async fn get_job(app: &Router, key: &SigningKey, id: &str) -> (StatusCode, Bytes) {
    let (status, _, body) =
        send(app, signed(key, "GET", &format!("/v1/job?id={id}"), vec![])).await;
    (status, body)
}

#[tokio::test]
async fn job_returns_token_once() {
    let k = key();
    let h = Host::new();
    let app = h.app(&k);
    std::fs::write(
        h.state.join(ID),
        "verb=provision\nsteps=queued,allocated,provisioned,pack_applied,owner_created,ready\n",
    )
    .unwrap();
    let token = h.result.join(format!("{ID}.token"));
    std::fs::write(&token, "Tok3n-abc_DEF\n").unwrap();

    let (status, body) = get_job(&app, &k, ID).await;
    assert_eq!(status, StatusCode::OK);
    let s: JobState = serde_json::from_slice(&body).unwrap();
    assert_eq!(s.job_id, ID);
    assert_eq!(s.verb, "provision");
    assert_eq!(
        s.steps,
        vec![
            "queued",
            "allocated",
            "provisioned",
            "pack_applied",
            "owner_created",
            "ready"
        ]
    );
    assert_eq!(s.failed_step, None);
    assert_eq!(s.setup_token.as_deref(), Some("Tok3n-abc_DEF"));
    assert!(!token.exists(), "the token file is removed once returned");

    let (status, body) = get_job(&app, &k, ID).await;
    assert_eq!(status, StatusCode::OK);
    let s: JobState = serde_json::from_slice(&body).unwrap();
    assert_eq!(s.setup_token, None);
    assert!(!String::from_utf8_lossy(&body).contains("setup_token"));
}

#[tokio::test]
async fn job_reports_the_failed_step() {
    let k = key();
    let h = Host::new();
    std::fs::write(
        h.state.join(ID),
        "verb=provision\nsteps=queued,allocated,provisioned\nfailed=pack_applied\n",
    )
    .unwrap();
    let (status, body) = get_job(&h.app(&k), &k, ID).await;
    assert_eq!(status, StatusCode::OK);
    let s: JobState = serde_json::from_slice(&body).unwrap();
    assert_eq!(s.steps, vec!["queued", "allocated", "provisioned"]);
    assert_eq!(s.failed_step.as_deref(), Some("pack_applied"));
    // A runner from before the reason writes none.
    assert_eq!(s.failed_reason, None);
}

#[tokio::test]
async fn job_reports_why_it_failed() {
    let k = key();
    let h = Host::new();
    let state = |extra: &str| {
        let text = format!("verb=provision\nsteps=queued\n{extra}");
        std::fs::write(h.state.join(ID), text).unwrap();
    };
    let reason = |body: axum::body::Bytes| {
        serde_json::from_slice::<JobState>(&body)
            .unwrap()
            .failed_reason
    };
    state("failed=pack_applied\nreason=Error: vars line 2: phone = takes digits\n");
    let (_, body) = get_job(&h.app(&k), &k, ID).await;
    assert_eq!(
        reason(body).as_deref(),
        Some("Error: vars line 2: phone = takes digits")
    );
    // Only printable ASCII, and no more than the screen takes.
    state(&format!(
        "failed=ready\nreason=a\u{7}b ژ{}\n",
        "x".repeat(400)
    ));
    let (_, body) = get_job(&h.app(&k), &k, ID).await;
    let got = reason(body).unwrap();
    assert_eq!(got.len(), 300);
    assert!(got.starts_with("ab x"), "{got}");
    // A reason belongs to a failure.
    state("reason=something\n");
    let (_, body) = get_job(&h.app(&k), &k, ID).await;
    assert_eq!(reason(body), None);
}

#[tokio::test]
async fn job_still_in_the_spool_is_queued() {
    let k = key();
    let h = Host::new();
    let app = h.app(&k);
    let req = SiteJobRequest {
        job_id: ID.into(),
        site: "d1994".into(),
    };
    post_json(&app, &k, "/v1/suspend", &req).await;
    let (status, body) = get_job(&app, &k, ID).await;
    assert_eq!(status, StatusCode::OK);
    let s: JobState = serde_json::from_slice(&body).unwrap();
    assert_eq!(s.verb, "suspend");
    assert_eq!(s.steps, vec!["queued"]);
}

#[tokio::test]
async fn job_unknown_id_is_404() {
    let k = key();
    let h = Host::new();
    let app = h.app(&k);
    let (status, body) = get_job(&app, &k, ID).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.is_empty());
    for bad in ["", "..%2Fx", "XYZ", "0123456789abcdef0123456789abcdeg"] {
        let (status, _) = get_job(&app, &k, bad).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
    let (status, _, _) = send(&app, signed(&k, "GET", "/v1/job", vec![])).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn malformed_state_file_is_502() {
    let k = key();
    let h = Host::new();
    std::fs::write(h.state.join(ID), "steps=queued\n").unwrap();
    let (status, _) = get_job(&h.app(&k), &k, ID).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn lifecycle_verbs_are_off_unless_allowed() {
    let k = key();
    let h = Host::new();
    let text = format!(
        "host_id = \"host-1\"\nlisten = \"10.77.0.2:7700\"\ntrusted_keys = [\"{}\"]\nspool_dir = \"{}\"\n",
        k.public_key().to_base64(),
        h.spool.display()
    );
    let cfg = Config::parse(&text).unwrap();
    let app = router(AgentState::new(cfg, Arc::new(NoOps), Arc::new(|| NOW)).unwrap());
    let (status, _, _) = post_json(&app, &k, "/v1/provision", &provision(ID)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(h.spool_names().is_empty());

    let (_, _, body) = send(&app, signed(&k, "GET", "/v1/capabilities", vec![])).await;
    let c: Capabilities = serde_json::from_slice(&body).unwrap();
    assert!(c.verbs.iter().all(|v| v.class == SideEffect::Read));
}

#[tokio::test]
async fn capabilities_lists_lifecycle_verbs_when_allowed() {
    let k = key();
    let h = Host::new();
    let (_, _, body) = send(&h.app(&k), signed(&k, "GET", "/v1/capabilities", vec![])).await;
    let c: Capabilities = serde_json::from_slice(&body).unwrap();
    let classes: Vec<_> = c.verbs.iter().map(|v| (v.name.as_str(), v.class)).collect();
    assert_eq!(
        classes,
        vec![
            ("ping", SideEffect::Read),
            ("capabilities", SideEffect::Read),
            ("provision", SideEffect::Lifecycle),
            ("suspend", SideEffect::Lifecycle),
            ("resume", SideEffect::Lifecycle),
            ("relink", SideEffect::Lifecycle),
            ("job", SideEffect::Read),
        ]
    );
}

#[test]
fn spool_submit_and_read_directly() {
    let h = Host::new();
    let spool = h.spool();
    let p = provision(ID);
    assert_eq!(
        spool
            .submit("provision", JobRequest::Provision(&p))
            .unwrap(),
        ID
    );
    // A verb that does not match the request is refused.
    let s = SiteJobRequest {
        job_id: ID2.into(),
        site: "d1994".into(),
    };
    assert!(matches!(
        spool.submit("provision", JobRequest::Site(&s)),
        Err(SpoolError::Invalid)
    ));
    assert!(matches!(
        spool.submit("reboot", JobRequest::Site(&s)),
        Err(SpoolError::Invalid)
    ));
    assert!(matches!(
        spool.submit("suspend", JobRequest::Provision(&provision(ID2))),
        Err(SpoolError::Invalid)
    ));
    assert_eq!(spool.read(ID2).unwrap(), None);
    assert_eq!(spool.read(ID).unwrap().unwrap().steps, vec!["queued"]);
    assert!(matches!(spool.read("nope"), Err(SpoolError::Invalid)));
}

#[test]
fn stale_temporary_file_does_not_block_a_job() {
    let h = Host::new();
    std::fs::write(h.spool.join(format!(".{ID}.job.tmp")), "half").unwrap();
    std::fs::write(h.spool.join(format!(".{ID}.vars.tmp")), "half").unwrap();
    h.spool()
        .submit("provision", JobRequest::Provision(&provision(ID)))
        .unwrap();
    assert_eq!(
        h.spool_names(),
        vec![format!("{ID}.job"), format!("{ID}.vars")]
    );
}
