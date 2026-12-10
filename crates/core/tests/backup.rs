//! H0-6: backups are consistent copies, and rotation removes only this
//! tool's own files past the keep window (D3: 30 days).

use chrono::{Duration, TimeZone, Utc};
use ground_core::{backup, db};

#[tokio::test]
async fn backup_writes_a_named_copy_and_rotation_keeps_recent_ones() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(&dir.path().join("data")).await.unwrap();
    let out = dir.path().join("backups");
    let now = Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap();

    let file = backup::backup_into(&pool, &out, now).await.unwrap();
    assert_eq!(
        file.file_name().unwrap().to_str().unwrap(),
        "ground-20261207T120000Z.db"
    );
    assert!(std::fs::metadata(&file).unwrap().len() > 0);
    // The time is recorded for the dashboard overview.
    assert_eq!(backup::last_recorded(&pool).await.unwrap(), Some(now));
    // A second backup in the same second is refused, never overwritten.
    assert!(backup::backup_into(&pool, &out, now).await.is_err());

    for name in [
        "ground-20261101T000000Z.db", // 36 days old: removed
        "ground-20261110T000000Z.db", // 27 days old: kept
        "notes.txt",                  // not ours: kept
        "ground-latest.db",           // not our name pattern: kept
    ] {
        std::fs::write(out.join(name), b"x").unwrap();
    }
    let removed = backup::rotate(&out, now - Duration::days(30)).unwrap();
    assert_eq!(removed.len(), 1);
    let mut left: Vec<String> = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            "ground-20261110T000000Z.db",
            "ground-20261207T120000Z.db",
            "ground-latest.db",
            "notes.txt"
        ]
    );
}

#[tokio::test]
async fn the_backup_mark_only_moves_forward() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(&dir.path().join("data")).await.unwrap();
    assert_eq!(backup::last_recorded(&pool).await.unwrap(), None);
    let late = Utc.with_ymd_and_hms(2026, 12, 7, 12, 0, 0).unwrap();
    let early = Utc.with_ymd_and_hms(2026, 12, 6, 12, 0, 0).unwrap();
    backup::record(&pool, late).await.unwrap();
    backup::record(&pool, early).await.unwrap();
    assert_eq!(backup::last_recorded(&pool).await.unwrap(), Some(late));
}
