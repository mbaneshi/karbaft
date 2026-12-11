//! The key commands in deploy/README.md ("Host agent (#191)") must produce
//! keys this crate accepts. Skipped when `openssl` is not on PATH.

use karb_fleet_proto::{PublicKey, SigningKey};
use std::process::{Command, Stdio};

fn openssl(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("openssl")
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

#[test]
fn openssl_generated_key_roundtrips() {
    if openssl(&["version"]).is_none() {
        eprintln!("note: openssl not on PATH; skipping openssl_generated_key_roundtrips");
        return;
    }
    if Command::new("base64").arg("--version").output().is_err()
        && Command::new("sh")
            .args(["-c", "command -v base64"])
            .output()
            .map_or(true, |o| !o.status.success())
    {
        eprintln!("note: base64 not on PATH; skipping openssl_generated_key_roundtrips");
        return;
    }
    let dir = std::env::temp_dir().join(format!("karb-openssl-key-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let key = dir.join("control.key");
    let key_s = key.to_str().unwrap();

    // The README commands, verbatim apart from the path.
    openssl(&[
        "genpkey",
        "-algorithm",
        "ed25519",
        "-outform",
        "DER",
        "-out",
        key_s,
    ])
    .expect("genpkey");
    let spki = openssl(&[
        "pkey", "-inform", "DER", "-in", key_s, "-pubout", "-outform", "DER",
    ])
    .expect("pkey -pubout");
    let raw = &spki[spki.len() - 32..]; // `tail -c 32`
    let b64 = {
        use std::io::Write;
        let mut child = Command::new("base64")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("base64");
        child.stdin.take().unwrap().write_all(raw).unwrap();
        let out = child.wait_with_output().unwrap();
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };

    let signing = SigningKey::from_pkcs8(&std::fs::read(&key).unwrap()).expect("from_pkcs8");
    let public = PublicKey::from_base64(&b64).expect("from_base64");
    assert_eq!(b64, signing.public_key().to_base64());
    assert_eq!(public.key_id(), signing.public_key().key_id());
    std::fs::remove_dir_all(&dir).ok();
}
