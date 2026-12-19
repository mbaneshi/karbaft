use karb_core::config::Config;
use std::path::Path;

fn write(dir: &Path, extra: &str) -> std::path::PathBuf {
    let path = dir.join("site.toml");
    std::fs::write(
        &path,
        format!(
            "data_dir = \"/tmp/x\"\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n{extra}"
        ),
    )
    .unwrap();
    path
}

#[test]
fn default_timezone_is_tehran() {
    let dir = tempfile::tempdir().unwrap();
    let c = Config::load(&write(dir.path(), "")).unwrap();
    assert_eq!(c.timezone, "Asia/Tehran");
    assert_eq!(c.tz(), chrono_tz::Asia::Tehran);
}

#[test]
fn bad_timezone_is_rejected_with_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "timezone = \"Mars/Olympus\"\n");
    let err = format!("{:#}", Config::load(&path).unwrap_err());
    assert!(err.contains("Mars/Olympus"), "{err}");
    assert!(err.contains(&path.display().to_string()), "{err}");
}

#[test]
fn bale_is_optional_defaults_its_api_base_and_hides_its_token() {
    let dir = tempfile::tempdir().unwrap();
    let c = Config::load(&write(dir.path(), "")).unwrap();
    assert!(c.bale.is_none());

    let c = Config::load(&write(dir.path(), "[bale]\ntoken = \"1:SECRET\"\n")).unwrap();
    let bale = c.bale.as_ref().unwrap();
    assert_eq!(bale.token, "1:SECRET");
    assert_eq!(bale.api_base.as_str(), "https://tapi.bale.ai/");
    let shown = format!("{c:?}");
    assert!(!shown.contains("SECRET"), "{shown}");

    let c = Config::load(&write(
        dir.path(),
        "[bale]\ntoken = \"1:x\"\napi_base = \"http://127.0.0.1:9/\"\n",
    ))
    .unwrap();
    assert_eq!(c.bale.unwrap().api_base.as_str(), "http://127.0.0.1:9/");
}

#[test]
fn bad_bale_section_errors_never_echo_the_token() {
    let dir = tempfile::tempdir().unwrap();
    for (case, extra) in [
        ("unknown key", "[bale]\ntokn = \"1:SECRET-xyz\"\n"),
        ("wrong type", "[bale]\ntoken = 987654321\n"),
        ("syntax", "[bale]\ntoken = \"1:SECRET-xyz\n"),
        (
            "bad url",
            "[bale]\ntoken = \"1:SECRET-xyz\"\napi_base = \"not a url\"\n",
        ),
        (
            "missing token",
            "[bale]\napi_base = \"https://tapi.bale.ai/\"\n# 1:SECRET-xyz\n",
        ),
        ("not a table", "bale = \"1:SECRET-xyz\"\n"),
    ] {
        let path = write(dir.path(), extra);
        let err = format!(
            "{:#} | {:?}",
            Config::load(&path).unwrap_err(),
            Config::load(&path).unwrap_err()
        );
        assert!(!err.contains("SECRET"), "{case}: {err}");
        assert!(!err.contains("987654321"), "{case}: {err}");
        assert!(err.contains(&path.display().to_string()), "{case}: {err}");
    }
}

#[test]
fn apps_table_defaults_empty_and_parses() {
    let dir = tempfile::tempdir().unwrap();
    let c = Config::load(&write(dir.path(), "")).unwrap();
    assert!(c.apps.is_empty());

    let c = Config::load(&write(dir.path(), "[apps]\ncad = \"/x\"\n")).unwrap();
    assert_eq!(c.apps.len(), 1);
    assert_eq!(c.apps["cad"], Path::new("/x"));
}

#[test]
fn mellipayamak_sms_entries_parse_and_reject_bad_input() {
    let load = |extra: &str| {
        let dir = tempfile::tempdir().unwrap();
        Config::load(&write(dir.path(), extra))
    };
    const MP: &str = "[[sms]]\nprovider = \"mellipayamak\"\nkey_file = \"/k/mp\"\n\
                      user = \"u\"\nsender = \"5000100\"\n";
    let c = load(MP).unwrap();
    let m = &c.sms[0];
    assert_eq!(m.provider, "mellipayamak");
    assert_eq!(m.user.as_deref(), Some("u"));
    assert_eq!(m.sender.as_deref(), Some("5000100"));
    assert_eq!(m.timeout_secs, 10);
    assert!(load(&format!("{MP}timeout_secs = 4\n")).is_ok());
    // a login is required; smsgate-only knobs are refused
    let no_user = "[[sms]]\nprovider = \"mellipayamak\"\nkey_file = \"/k\"\nsender = \"1\"\n";
    assert!(load(no_user).is_err());
    assert!(load(&format!("{MP}daily_cap = 5\n")).is_err());
    assert!(load(&format!("{MP}cooldown_secs = 5\n")).is_err());
    // kavenegar still refuses `user`
    assert!(load("[[sms]]\nprovider = \"kavenegar\"\nkey_file = \"/k\"\nuser = \"u\"\n").is_err());
}
