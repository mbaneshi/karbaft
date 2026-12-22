//! The inbound provider contract's helpers, through the public API.

use karb_core::capability::inbound::{Reply, check_lane, constant_time_eq};
use karb_core::capability::{FakeInbound, Headers, InboundProvider, Query, SecretSet, SiteLane};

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
