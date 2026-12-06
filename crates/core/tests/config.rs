use ground_core::config::Config;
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
