//! Outbound mode: check-ins signed by a host, commands signed by the control room.

use karb_fleet_proto::*;
use ring::signature::Ed25519KeyPair;

// TEST-ONLY key (the same one the request vectors use). Published on purpose.
const TEST_ONLY_PKCS8_HEX: &str = "3051020101300506032b6570042204204bafdcd5181e39f8eb807c8f7d72c9fc88b9ce13eb76ebaa8dac73e5c5142baa812100aa061e539de1cb56b823f058bffaa1b094b2e369e0d0ae688f5f3517e144ac61";
const HOST: &str = "ger";
const NOW: i64 = 1_765_400_000;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn test_key() -> SigningKey {
    SigningKey::from_pkcs8(&unhex(TEST_ONLY_PKCS8_HEX)).unwrap()
}

fn fresh() -> SigningKey {
    let doc = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    SigningKey::from_pkcs8(doc.as_ref()).unwrap()
}

fn cmd() -> Command {
    Command {
        id: "0123456789abcdef0123456789abcdef".into(),
        host_id: HOST.into(),
        verb: "status".into(),
        body: "{}".into(),
        issued_at: NOW,
        expires_at: NOW + 300,
    }
}

fn status(host: &str) -> StatusReport {
    StatusReport {
        protocol: PROTOCOL.into(),
        agent_version: "0.1.0".into(),
        host_id: host.into(),
        generated_at: "2026-12-22T04:00:00Z".into(),
        disk_free_bytes: Some(19_000_000_000),
        disk_total_bytes: None,
        public_ipv4: None,
        sites: vec![],
        offsite: None,
    }
}

fn checkin(host: &str) -> CheckIn {
    CheckIn {
        protocol: PROTOCOL.into(),
        agent_version: "0.1.0".into(),
        host_id: host.into(),
        clock_unix: NOW,
        status: status(host),
        results: vec![],
    }
}

#[test]
fn command_string_to_sign_is_exact() {
    assert_eq!(
        command_string_to_sign(&cmd()),
        "KARB-FLEET-V1-CMD\nger\n0123456789abcdef0123456789abcdef\nstatus\n44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a\n1765400000\n1765400300"
    );
}

#[test]
fn command_signature_vector_is_pinned() {
    // Ed25519 is deterministic: the same key and command always give this signature.
    let sc = test_key().sign_command(cmd());
    assert_eq!(sc.key_id, "c5977de30d90e4f8");
    assert_eq!(
        sc.signature,
        "4yuALwge5a3+3SDkSHPWHZSq/tarea243ZgoaWDkNIP14EbO1YUlpDzDyJp8xwF+P0cZzxv5ywPFauArlpK5Cg=="
    );
}

#[test]
fn command_roundtrip_verifies_for_its_host_inside_its_life() {
    let k = fresh();
    let sc = k.sign_command(cmd());
    let keys = [k.public_key()];
    assert_eq!(verify_command(&keys, &sc, HOST, NOW + 10).unwrap(), &cmd());
    // the first and last good seconds
    assert!(verify_command(&keys, &sc, HOST, NOW - CLOCK_SKEW_SECS).is_ok());
    assert!(verify_command(&keys, &sc, HOST, NOW + 299).is_ok());
}

#[test]
fn command_time_limits() {
    let k = fresh();
    let keys = [k.public_key()];
    let sc = k.sign_command(cmd());
    assert!(matches!(
        verify_command(&keys, &sc, HOST, NOW + 300),
        Err(ProtoError::CommandExpired)
    ));
    assert!(matches!(
        verify_command(&keys, &sc, HOST, NOW + 3600),
        Err(ProtoError::CommandExpired)
    ));
    assert!(matches!(
        verify_command(&keys, &sc, HOST, NOW - CLOCK_SKEW_SECS - 1),
        Err(ProtoError::CommandNotYetValid)
    ));
    // a life longer than the cap, or an expiry before the issue, is malformed
    let mut long = cmd();
    long.expires_at = long.issued_at + MAX_COMMAND_TTL_SECS + 1;
    assert!(matches!(
        verify_command(&keys, &k.sign_command(long), HOST, NOW),
        Err(ProtoError::BadCommand)
    ));
    let mut back = cmd();
    back.expires_at = back.issued_at;
    assert!(matches!(
        verify_command(&keys, &k.sign_command(back), HOST, NOW),
        Err(ProtoError::BadCommand)
    ));
    let mut exact = cmd();
    exact.expires_at = exact.issued_at + MAX_COMMAND_TTL_SECS;
    assert!(verify_command(&keys, &k.sign_command(exact), HOST, NOW).is_ok());
}

#[test]
fn command_for_another_host_is_refused() {
    let k = fresh();
    let keys = [k.public_key()];
    let sc = k.sign_command(cmd());
    assert!(matches!(
        verify_command(&keys, &sc, "arvan-box", NOW),
        Err(ProtoError::CommandWrongHost)
    ));
}

#[test]
fn every_signed_field_is_covered() {
    let k = fresh();
    let keys = [k.public_key()];
    let good = k.sign_command(cmd());
    let edits: [fn(&mut Command); 5] = [
        |c| c.id = "ffffffffffffffffffffffffffffffff".into(),
        |c| c.verb = "ping".into(),
        |c| c.body = r#"{"a":1}"#.into(),
        |c| c.issued_at += 1,
        |c| c.expires_at += 1,
    ];
    for edit in edits {
        let mut sc = good.clone();
        edit(&mut sc.command);
        assert!(
            matches!(
                verify_command(&keys, &sc, HOST, NOW),
                Err(ProtoError::BadSignature)
            ),
            "an edited command must not verify"
        );
    }
    // host id is covered too (and then also names another host)
    let mut sc = good.clone();
    sc.command.host_id = "arvan-box".into();
    assert!(matches!(
        verify_command(&keys, &sc, "arvan-box", NOW),
        Err(ProtoError::BadSignature)
    ));
}

#[test]
fn unknown_key_and_garbage_signature() {
    let (a, b) = (fresh(), fresh());
    let sc = a.sign_command(cmd());
    assert!(matches!(
        verify_command(&[b.public_key()], &sc, HOST, NOW),
        Err(ProtoError::UnknownKey)
    ));
    let mut bad = sc.clone();
    bad.signature = "not base64 !!".into();
    assert!(matches!(
        verify_command(&[a.public_key()], &bad, HOST, NOW),
        Err(ProtoError::BadSignature)
    ));
}

#[test]
fn malformed_commands_are_refused_before_any_key_is_tried() {
    let k = fresh();
    let keys = [k.public_key()];
    let mut cases = vec![];
    let mut c = cmd();
    c.id = "short".into();
    cases.push(c);
    let mut c = cmd();
    c.verb = "../etc/passwd".into();
    cases.push(c);
    let mut c = cmd();
    c.verb = "Status".into();
    cases.push(c);
    let mut c = cmd();
    c.host_id = CONTROL_AUDIENCE.into();
    cases.push(c);
    let mut c = cmd();
    c.body = "x".repeat(MAX_COMMAND_BODY + 1);
    cases.push(c);
    for c in cases {
        assert!(matches!(
            verify_command(&keys, &k.sign_command(c), HOST, NOW),
            Err(ProtoError::BadCommand)
        ));
    }
}

#[test]
fn host_ids_never_equal_the_control_room() {
    assert!(valid_host_id("ger"));
    assert!(valid_host_id("arvan-box"));
    assert!(!valid_host_id(CONTROL_AUDIENCE));
    assert!(!valid_host_id("Ger"));
    assert!(!valid_host_id("g"));
    assert!(!valid_host_id("a b"));
    assert!(
        valid_verb("status") && valid_verb("provision") && !valid_verb("p") && !valid_verb("a_b")
    );
}

#[test]
fn checkin_signs_for_the_control_room_and_roundtrips() {
    let k = fresh();
    let body = serde_json::to_vec(&checkin(HOST)).unwrap();
    let h = k.sign_checkin(&body, NOW, &new_nonce());
    let keys = [k.public_key()];
    verify_checkin(&keys, &body, &h).unwrap();
    // a changed body, or a signature from another key, fails
    let mut other = body.clone();
    other.push(b' ');
    assert!(matches!(
        verify_checkin(&keys, &other, &h),
        Err(ProtoError::BadSignature)
    ));
    assert!(matches!(
        verify_checkin(&[fresh().public_key()], &body, &h),
        Err(ProtoError::UnknownKey)
    ));
}

#[test]
fn a_checkin_is_not_a_request_for_an_agent_and_the_reverse() {
    let k = fresh();
    let keys = [k.public_key()];
    let body = serde_json::to_vec(&checkin(HOST)).unwrap();
    // a check-in signature does not verify as a request to any host
    let h = k.sign_checkin(&body, NOW, &new_nonce());
    assert!(matches!(
        verify(&keys, HOST, "POST", CHECKIN_PATH, &body, &h),
        Err(ProtoError::BadSignature)
    ));
    // a request signature for a host does not verify as a check-in
    let r = k.sign_request(HOST, "POST", CHECKIN_PATH, &body, NOW, &new_nonce());
    assert!(matches!(
        verify_checkin(&keys, &body, &r),
        Err(ProtoError::BadSignature)
    ));
}

#[test]
fn a_request_signature_cannot_stand_in_for_a_command_signature() {
    let k = fresh();
    let keys = [k.public_key()];
    let c = cmd();
    // sign the nearest request-shaped string and graft it onto a command
    let r = k.sign_request(
        HOST,
        "POST",
        "/v1/status",
        c.body.as_bytes(),
        NOW,
        &new_nonce(),
    );
    let sc = SignedCommand {
        key_id: r.key_id.clone(),
        signature: r.signature,
        command: c,
    };
    assert!(matches!(
        verify_command(&keys, &sc, HOST, NOW),
        Err(ProtoError::BadSignature)
    ));
}

#[test]
fn checkin_shape_checks() {
    assert!(checkin(HOST).validate().is_ok());
    let mut c = checkin(HOST);
    c.status.host_id = "arvan-box".into();
    assert!(matches!(c.validate(), Err(ProtoError::BadCommand)));
    let mut c = checkin(HOST);
    c.host_id = CONTROL_AUDIENCE.into();
    c.status.host_id = CONTROL_AUDIENCE.into();
    assert!(matches!(c.validate(), Err(ProtoError::BadCommand)));
    let mut c = checkin(HOST);
    c.results = (0..=MAX_RESULTS)
        .map(|_| CommandResult {
            id: cmd().id,
            outcome: CommandOutcome::Done,
            job: None,
        })
        .collect();
    assert!(matches!(c.validate(), Err(ProtoError::TooMany)));
    let mut c = checkin(HOST);
    c.results = vec![CommandResult {
        id: "nope".into(),
        outcome: CommandOutcome::Refused,
        job: None,
    }];
    assert!(matches!(c.validate(), Err(ProtoError::BadCommand)));
}

#[test]
fn reply_is_bounded_and_json_roundtrips() {
    let k = fresh();
    let reply = CheckInReply {
        server_time: NOW,
        commands: vec![k.sign_command(cmd())],
    };
    reply.validate().unwrap();
    let json = serde_json::to_string(&reply).unwrap();
    assert_eq!(serde_json::from_str::<CheckInReply>(&json).unwrap(), reply);
    // an old reply without `commands` still reads
    assert!(
        serde_json::from_str::<CheckInReply>(&format!(r#"{{"server_time":{NOW}}}"#))
            .unwrap()
            .commands
            .is_empty()
    );
    let many = CheckInReply {
        server_time: NOW,
        commands: (0..=MAX_COMMANDS).map(|_| k.sign_command(cmd())).collect(),
    };
    assert!(matches!(many.validate(), Err(ProtoError::TooMany)));
    // outcomes are lowercase words on the wire
    assert_eq!(
        serde_json::to_string(&CommandOutcome::Refused).unwrap(),
        "\"refused\""
    );
    let ci = checkin(HOST);
    let j = serde_json::to_string(&ci).unwrap();
    assert_eq!(serde_json::from_str::<CheckIn>(&j).unwrap(), ci);
}

#[test]
fn extreme_numbers_never_panic_and_are_malformed() {
    let k = fresh();
    let keys = [k.public_key()];
    for (issued, expires) in [
        (i64::MIN, i64::MAX),
        (i64::MAX, i64::MIN),
        (i64::MIN, 0),
        (0, i64::MAX),
        (i64::MAX, i64::MAX),
        (-1, i64::MAX),
    ] {
        let mut c = cmd();
        c.issued_at = issued;
        c.expires_at = expires;
        let sc = k.sign_command(c);
        assert!(
            matches!(
                verify_command(&keys, &sc, HOST, NOW),
                Err(ProtoError::BadCommand)
            ),
            "{issued} {expires}"
        );
        // and an extreme `now` does not panic either
        let _ = verify_command(&keys, &sc, HOST, i64::MAX);
        let _ = verify_command(&keys, &sc, HOST, i64::MIN);
    }
    // a good command with an extreme clock is expired or not yet valid, never a panic
    let sc = k.sign_command(cmd());
    assert!(matches!(
        verify_command(&keys, &sc, HOST, i64::MAX),
        Err(ProtoError::CommandExpired)
    ));
    assert!(matches!(
        verify_command(&keys, &sc, HOST, i64::MIN),
        Err(ProtoError::CommandNotYetValid)
    ));
}
