//! `lane` and `[[inbound]]` in the site configuration.

use karb_core::capability::inbound::SiteLane;
use karb_core::config::Config;
use std::path::Path;

const BASE: &str =
    "data_dir = \"/tmp/x\"\nbind = \"127.0.0.1:0\"\nbase_url = \"https://example.org/\"\n";

fn load(extra: &str, creds: Option<&Path>) -> (tempfile::TempDir, anyhow::Result<Config>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("site.toml");
    std::fs::write(&path, format!("{BASE}{extra}")).unwrap();
    let r = Config::load_with_credentials(&path, creds);
    (dir, r)
}

#[test]
fn a_site_is_in_the_iranian_lane_with_no_inbound_providers_unless_it_says_otherwise() {
    let (_d, c) = load("", None);
    let c = c.unwrap();
    assert_eq!(c.lane, SiteLane::Iran);
    assert!(c.inbound.is_empty());
}

#[test]
fn a_foreign_site_lists_its_inbound_providers_with_secret_files() {
    let (d, c) = load(
        "lane = \"foreign\"\n[[inbound]]\nprovider = \"telegram\"\npath_secret_file = \"/etc/s/path\"\nsecret_files = [\"/etc/s/a\", \"/etc/s/b\"]\nmax_body = 4096\n",
        None,
    );
    let c = c.unwrap();
    drop(d);
    assert_eq!(c.lane, SiteLane::Foreign);
    assert_eq!(c.inbound.len(), 1);
    assert_eq!(c.inbound[0].provider, "telegram");
    assert_eq!(c.inbound[0].secret_files.len(), 2);
    assert_eq!(c.inbound[0].max_body, Some(4096));
}

#[test]
fn a_bare_file_name_means_the_sites_key_directory_or_the_credential_directory() {
    let extra = "lane = \"foreign\"\n[[inbound]]\nprovider = \"telegram\"\npath_secret_file = \"tg-path\"\nsecret_files = [\"tg-hook\"]\n";
    let (dir, c) = load(extra, None);
    let c = c.unwrap();
    assert_eq!(
        c.inbound[0].path_secret_file,
        dir.path().join("site.d/tg-path")
    );
    assert_eq!(
        c.inbound[0].secret_files[0],
        dir.path().join("site.d/tg-hook")
    );

    let creds = Path::new("/run/credentials/karb.service");
    let (_d, c) = load(extra, Some(creds));
    let c = c.unwrap();
    assert_eq!(c.inbound[0].path_secret_file, creds.join("keys_tg-path"));
}

#[test]
fn a_path_with_a_directory_in_it_is_refused() {
    let (_d, c) = load(
        "[[inbound]]\nprovider = \"telegram\"\npath_secret_file = \"../up/path\"\nsecret_files = [\"a\"]\n",
        None,
    );
    let e = format!("{:#}", c.unwrap_err());
    assert!(e.contains("path_secret_file"), "{e}");
}

#[test]
fn one_or_two_secret_files_a_valid_id_and_no_repeats() {
    let entry = |p: &str, files: &str| {
        format!(
            "[[inbound]]\nprovider = \"{p}\"\npath_secret_file = \"p\"\nsecret_files = {files}\n"
        )
    };
    assert!(load(&entry("telegram", "[]"), None).1.is_err(), "none");
    assert!(
        load(&entry("telegram", "[\"a\", \"b\", \"c\"]"), None)
            .1
            .is_err(),
        "three"
    );
    assert!(
        load(&entry("Tele gram", "[\"a\"]"), None).1.is_err(),
        "bad id"
    );
    assert!(load(&entry("", "[\"a\"]"), None).1.is_err(), "empty id");
    let twice = format!(
        "{}{}",
        entry("telegram", "[\"a\"]"),
        entry("telegram", "[\"b\"]")
    );
    let e = format!("{:#}", load(&twice, None).1.unwrap_err());
    assert!(e.contains("listed twice"), "{e}");
}

#[test]
fn a_misspelt_key_or_lane_is_an_error_not_a_default() {
    assert!(load("lane = \"abroad\"\n", None).1.is_err());
    assert!(load("[[inbound]]\nprovider = \"t\"\npath_secret_file = \"p\"\nsecret_files = [\"a\"]\nsecret = \"x\"\n", None).1.is_err());
}

#[test]
fn an_alert_telegram_section_names_two_files_and_nothing_secret() {
    let (_d, c) = load(
        "[alert.telegram]\ntoken_file = \"/etc/s/tg-token\"\nchat_id_file = \"/etc/s/tg-chat\"\n",
        None,
    );
    let t = c.unwrap().alert.telegram.unwrap();
    assert_eq!(t.token_file, Path::new("/etc/s/tg-token"));
    assert_eq!(t.chat_id_file, Path::new("/etc/s/tg-chat"));
    assert!(t.api_base.is_none());
}

#[test]
fn no_alert_section_means_no_alert_and_a_relative_path_is_refused() {
    let (_d, c) = load("", None);
    assert!(c.unwrap().alert.telegram.is_none());
    let (_d, c) = load(
        "[alert.telegram]\ntoken_file = \"a/b\"\nchat_id_file = \"chat\"\n",
        None,
    );
    assert!(c.is_err());
}
