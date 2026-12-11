use karb_fleet_proto::*;
use ring::signature::Ed25519KeyPair;

const NONCE: &str = "00112233445566778899aabbccddeeff";
const EXPECTED: &str = "KARB-FLEET-V1\nGET\n/v1/status\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\n1765400000\n00112233445566778899aabbccddeeff";

// TEST-ONLY key. Never used anywhere real; published in the repo on purpose.
const TEST_ONLY_PKCS8_HEX: &str = "3051020101300506032b6570042204204bafdcd5181e39f8eb807c8f7d72c9fc88b9ce13eb76ebaa8dac73e5c5142baa812100aa061e539de1cb56b823f058bffaa1b094b2e369e0d0ae688f5f3517e144ac61";
const TEST_ONLY_SIG_B64: &str =
    "WM6LU/XVf56fjrZ0dJMmsJXNseW6M+JCeFaDMoa5T/+nGpapGz3MVzKU0aSn0g2qNOMR1b+wYntxlshxMtVCDQ==";

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn fresh() -> SigningKey {
    let doc = Ed25519KeyPair::generate_pkcs8(&ring::rand::SystemRandom::new()).unwrap();
    SigningKey::from_pkcs8(doc.as_ref()).unwrap()
}

#[test]
fn string_to_sign_is_exact() {
    assert_eq!(
        string_to_sign("GET", "/v1/status", b"", 1765400000, NONCE),
        EXPECTED
    );
}

#[test]
fn sign_then_verify_roundtrip() {
    let k = fresh();
    let n = new_nonce();
    assert_eq!(n.len(), 32);
    let h = k.sign_request("POST", "/v1/x", b"{}", 1765400000, &n);
    assert_eq!(h.key_id, k.public_key().key_id());
    assert_eq!(h.key_id.len(), 16);
    verify(&[k.public_key()], "POST", "/v1/x", b"{}", &h).unwrap();

    let mut map = http::HeaderMap::new();
    h.apply(&mut map);
    assert_eq!(SignedHeaders::from_headers(&map).unwrap(), h);
    let pk = PublicKey::from_base64(&k.public_key().to_base64()).unwrap();
    assert_eq!(pk, k.public_key());
}

#[test]
fn verify_rejects_tampered_path() {
    let k = fresh();
    let h = k.sign_request("GET", "/v1/status", b"", 1, NONCE);
    assert!(matches!(
        verify(&[k.public_key()], "GET", "/v1/other", b"", &h),
        Err(ProtoError::BadSignature)
    ));
}

#[test]
fn verify_rejects_tampered_body() {
    let k = fresh();
    let h = k.sign_request("POST", "/v1/x", b"a", 1, NONCE);
    assert!(matches!(
        verify(&[k.public_key()], "POST", "/v1/x", b"b", &h),
        Err(ProtoError::BadSignature)
    ));
}

#[test]
fn verify_rejects_unknown_key_id() {
    let (a, b) = (fresh(), fresh());
    let h = a.sign_request("GET", "/v1/status", b"", 1, NONCE);
    let err = verify(&[b.public_key()], "GET", "/v1/status", b"", &h).unwrap_err();
    assert!(matches!(err, ProtoError::UnknownKey));
    assert!(!err.to_string().contains(&h.signature));
}

#[test]
fn fixed_vector() {
    let k = SigningKey::from_pkcs8(&unhex(TEST_ONLY_PKCS8_HEX)).unwrap();
    let h = k.sign_request("GET", "/v1/status", b"", 1765400000, NONCE);
    assert_eq!(h.signature, TEST_ONLY_SIG_B64);
    verify(&[k.public_key()], "GET", "/v1/status", b"", &h).unwrap();
}

#[test]
fn status_report_roundtrips_json() {
    let r = StatusReport {
        protocol: PROTOCOL.into(),
        agent_version: "0.1.0".into(),
        host_id: "arvan-box".into(),
        generated_at: "2026-12-11T00:00:00Z".into(),
        disk_free_bytes: 42,
        sites: vec![SiteStatus {
            site: "a".into(),
            domain: "a.example".into(),
            unit: "karb@a".into(),
            version: Some("0.13.0".into()),
            ready: true,
            newest_backup_at: None,
        }],
        offsite: Some(OffsiteStatus {
            sent_at: "t".into(),
            sites: vec!["a".into()],
        }),
    };
    let j = serde_json::to_string(&r).unwrap();
    assert_eq!(serde_json::from_str::<StatusReport>(&j).unwrap(), r);
    assert_eq!(
        serde_json::to_string(&SideEffect::Lifecycle).unwrap(),
        "\"lifecycle\""
    );
}

#[test]
fn status_report_tolerates_unknown_fields() {
    let j = r#"{"protocol":"v1","agent_version":"0.2.0","host_id":"h","generated_at":"t",
      "disk_free_bytes":1,"future_top":true,
      "sites":[{"site":"a","domain":"d","unit":"u","version":null,"ready":false,
        "newest_backup_at":null,"future_site_field":42}],"offsite":null}"#;
    let r: StatusReport = serde_json::from_str(j).unwrap();
    assert_eq!(r.sites.len(), 1);
}
