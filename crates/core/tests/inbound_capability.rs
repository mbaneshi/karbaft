//! The inbound provider contract's helpers, through the public API.

use karb_core::capability::inbound::{Reply, Verified, check_lane, constant_time_eq};
use karb_core::capability::{FakeInbound, Headers, InboundProvider, Query, SecretSet, SiteLane};
use karb_core::capability::{Inbound, Refusal};

fn secrets() -> SecretSet {
    SecretSet::new(vec![b"s3cret-value".to_vec()])
}

#[test]
fn a_site_may_not_enable_a_provider_of_the_other_lane() {
    let foreign = FakeInbound::default();
    assert!(check_lane(&foreign, SiteLane::Foreign).is_ok());
    let err = check_lane(&foreign, SiteLane::Iran).unwrap_err();
    assert!(err.contains("fake"), "{err}");
}

#[test]
fn handshake_echoes_the_challenge_only_for_the_right_token() {
    let p = FakeInbound::default();
    let q = Query::default()
        .with("token", "s3cret-value")
        .with("challenge", "42");
    assert_eq!(
        p.handshake(&q, &secrets()),
        Some(Reply {
            status: 200,
            body: "42".into()
        })
    );
    let wrong = Query::default()
        .with("token", "nope")
        .with("challenge", "42");
    assert_eq!(p.handshake(&wrong, &secrets()), None);
}

#[test]
fn secrets_are_never_printed() {
    assert!(!format!("{:?}", secrets()).contains("s3cret"));
}

#[test]
fn comparison_needs_equal_bytes() {
    assert!(constant_time_eq(b"abc", b"abc"));
    assert!(!constant_time_eq(b"abc", b"abd"));
    assert!(!constant_time_eq(b"abc", b"ab"));
}

#[test]
fn an_empty_secret_set_answers_no_challenge() {
    let q = Query::default().with("token", "x").with("challenge", "42");
    assert_eq!(
        FakeInbound::default().handshake(&q, &SecretSet::default()),
        None
    );
    assert_eq!(
        FakeInbound::default().handshake(&q, &SecretSet::new(vec![Vec::new()])),
        None,
        "an empty secret is dropped, not matched"
    );
}

#[test]
fn headers_and_queries_print_their_names_and_never_their_values() {
    let h = Headers::default().with("X-Fake-Token", "TOPSECRETVALUE");
    let q = Query::default().with("token", "TOPSECRETVALUE");
    let shown = format!("{h:?} {q:?}");
    assert!(
        shown.contains("x-fake-token") && shown.contains("token"),
        "{shown}"
    );
    assert!(!shown.contains("TOPSECRETVALUE"), "{shown}");
}

/// A provider whose credential signs the body: the header holds a keyed digest of it.
struct Signed;

fn digest(secret: &[u8], raw: &[u8]) -> String {
    use hmac::{Hmac, KeyInit, Mac};
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(secret).unwrap();
    mac.update(raw);
    mac.finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl InboundProvider for Signed {
    fn id(&self) -> &str {
        "signed"
    }
    fn lane(&self) -> SiteLane {
        SiteLane::Foreign
    }
    fn verify(
        &self,
        headers: &Headers,
        raw: &[u8],
        secrets: &SecretSet,
    ) -> Result<Verified, Refusal> {
        let given = headers.get("x-sig").ok_or(Refusal::MissingCredential)?;
        let hit = secrets.iter().fold(false, |hit, s| {
            constant_time_eq(digest(s, raw).as_bytes(), given.as_bytes()) | hit
        });
        if !hit {
            return Err(Refusal::BadCredential);
        }
        let body =
            serde_json::from_slice::<serde_json::Value>(raw).map_err(|_| Refusal::Malformed)?;
        Ok(Verified {
            event_id: body["id"].as_str().ok_or(Refusal::Malformed)?.to_owned(),
            account: String::new(),
            timestamp: None,
        })
    }
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, Refusal> {
        Ok(vec![Inbound {
            kind: "message".into(),
            payload: serde_json::from_slice::<serde_json::Value>(raw)
                .map_err(|_| Refusal::Malformed)?,
        }])
    }
}

#[test]
fn a_provider_that_signs_the_body_passes_the_suite_with_the_tamper_check() {
    let raw = br#"{"id":"e1","text":"hello there"}"#;
    // The key is made at run time, like the passwords in the other tests.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let key = format!("k-{}-{nanos}", std::process::id()).into_bytes();
    let headers = Headers::default().with("x-sig", &digest(&key, raw));
    let secrets = SecretSet::new(vec![key]);
    karb_core::capability::contract::inbound_suite(&Signed, &headers, raw, &secrets, true);
}
