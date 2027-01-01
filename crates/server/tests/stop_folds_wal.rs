//! A clean stop closes the database, so the wal is folded into it and a copy
//! of the database file alone holds everything.
#![cfg(unix)]

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn a_clean_stop_folds_the_wal_into_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cfg = dir.path().join("site.toml");
    std::fs::write(
        &cfg,
        format!("data_dir = {data:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n"),
    )
    .unwrap();
    let mut server = Command::new(env!("CARGO_BIN_EXE_karb"))
        .args(["serve", "--config"])
        .arg(&cfg)
        .env("RUST_LOG", "info")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = BufReader::new(server.stderr.take().unwrap()).lines();
    let listening = log.any(|line| line.unwrap().contains("listening on"));
    assert!(listening, "the server did not start");
    let drain = std::thread::spawn(move || log.for_each(drop));
    let wal = data.join("karb.db-wal");
    let held = || std::fs::metadata(&wal).map_or(0, |m| m.len());
    assert!(
        held() > 0,
        "nothing in the wal: the test would prove nothing"
    );

    let stop = Command::new("kill")
        .args(["-TERM", &server.id().to_string()])
        .status()
        .unwrap();
    assert!(stop.success());
    let asked = Instant::now();
    let status = loop {
        if let Some(status) = server.try_wait().unwrap() {
            break status;
        }
        if asked.elapsed() > Duration::from_secs(30) {
            let _ = server.kill();
            panic!("the server did not stop");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    drain.join().unwrap();
    assert!(status.success(), "{status}");
    assert_eq!(held(), 0, "the wal still holds writes after a clean stop");
}
