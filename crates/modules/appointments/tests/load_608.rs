//! #608 measurement harness: how write waiting and the WAL behave under
//! concurrent writers, on the program's own paths (real `db::open`, real
//! command layer, real booking overlap grid). It measures; it changes nothing.
//!
//! Ignored by default (it runs for minutes). Run on purpose:
//!
//! ```text
//! LOAD_SCENARIO=s1 LOAD_WRITERS=1,4,8,16,32 LOAD_SECS=60 LOAD_PREFILL=0 \
//!   cargo test -p karb-module-appointments --test load_608 --release -- --ignored --nocapture
//! ```
//!
//! Env: `LOAD_SCENARIO` s1 (contended booking burst), s2 (mixed: distinct
//! bookings plus list reads), s3 (s2 with one long reader held open, then
//! released); `LOAD_WRITERS` list; `LOAD_SECS` per run; `LOAD_PREFILL`
//! bookings written first (small 0, medium about 20000); `LOAD_SETTLE` seconds
//! to wait after the last writer before the final WAL size (300 for the real
//! run); `LOAD_GATE=1` queues the writers first come first served before the
//! write lock; `LOAD_LIMIT=1` sets `journal_size_limit` (64 MB); `LOAD_TRUNCATE=1`
//! runs `wal_checkpoint(TRUNCATE)` when the long reader closes; `LOAD_AFTER`
//! (default 50) writes after the reader closes, then the WAL is measured again. Prints one markdown row per run; paste the rows, with `uptime`.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_appointments::Appointments;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// First slot of the prefill: about 285 years out, so no load (whatever its
/// speed in 60 s) reaches it and no conflict with it can appear.
const PREFILL_FROM: u64 = 5_000_000;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

struct Clinic {
    loc: String,
    svc: String,
    providers: Vec<String>,
}

async fn clinic(s: &Site, providers: usize) -> Clinic {
    let loc = s
        .create("location", json!({"name": "کلینیک"}))
        .await
        .unwrap();
    let svc = s
        .create(
            "service",
            json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
        )
        .await
        .unwrap();
    let mut ps = Vec::new();
    for i in 0..providers {
        ps.push(
            s.create(
                "provider",
                json!({"name": format!("دکتر {i}"), "location": loc}),
            )
            .await
            .unwrap(),
        );
    }
    Clinic {
        loc,
        svc,
        providers: ps,
    }
}

/// A booking in half-hour slot number `k` (from 2027-01-01), on `provider`.
fn booking(c: &Clinic, provider: &str, k: u64) -> Value {
    let base = chrono::DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let start = base + chrono::Duration::minutes(30 * k as i64);
    let end = start + chrono::Duration::minutes(30);
    json!({
        "service": c.svc, "provider": provider, "location": c.loc,
        "location_mode": "in_person",
        "start_at": start.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "end_at": end.format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "local_date": start.format("%Y-%m-%d").to_string(), "status": "booked",
        "name": "مریم", "mobile": "09123456789", "source": "web"
    })
}

#[derive(Default)]
struct Tally {
    ok: u64,
    conflict: u64,
    locked: u64,
    other: u64,
    waits: Vec<Duration>,
}

fn kind(e: &str) -> &'static str {
    if e.contains("locked") || e.contains("busy") {
        "locked"
    } else if e.contains("slot.taken") || e.contains("overlap") {
        "conflict"
    } else {
        "other"
    }
}

async fn db_file_bytes(s: &Site) -> (u64, u64) {
    let path: String =
        sqlx::query_scalar("SELECT file FROM pragma_database_list WHERE name='main'")
            .fetch_one(s.pool())
            .await
            .unwrap();
    let main = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let wal = std::fs::metadata(format!("{path}-wal"))
        .map(|m| m.len())
        .unwrap_or(0);
    (main, wal)
}

/// What the database file sits on: the filesystem type and device of the longest
/// mount point that is a prefix of its path (`/proc/mounts`; "unknown" off Linux).
async fn storage(s: &Site) -> String {
    let path: String =
        sqlx::query_scalar("SELECT file FROM pragma_database_list WHERE name='main'")
            .fetch_one(s.pool())
            .await
            .unwrap();
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    mounts
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            (f.len() > 2 && path.starts_with(f[1]))
                .then(|| (f[1].len(), format!("{} {}", f[2], f[0])))
        })
        .max_by_key(|(n, _)| *n)
        .map(|(_, v)| v)
        .unwrap_or_else(|| "unknown".to_owned())
}

async fn events(s: &Site) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM event_log")
        .fetch_one(s.pool())
        .await
        .unwrap()
}

fn pct(v: &[Duration], p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let i = (((v.len() - 1) as f64) * p).round() as usize;
    v[i].as_secs_f64() * 1000.0
}

async fn one_run(scenario: &str, writers: usize, secs: u64, prefill: u64, settle: u64) {
    let s = Arc::new(Site::new(vec![Box::new(Appointments)]).await);
    let c = Arc::new(clinic(&s, 50).await);
    // Prefill: far in the past of the load's slots, spread over the providers,
    // written one at a time through the same command path.
    for i in 0..prefill {
        let p = &c.providers[(i as usize) % c.providers.len()];
        s.create("booking", booking(&c, p, PREFILL_FROM + i / 50))
            .await
            .unwrap();
    }
    // LOAD_LIMIT=1: `journal_size_limit` (64 MB) on every pooled connection
    // (the pragma is per connection; the pool holds 8). Harness only: this is
    // what the program would set in `db::open`, to see what it would change.
    if env_or("LOAD_LIMIT", "0") == "1" {
        let mut held = Vec::new();
        for _ in 0..8 {
            let mut conn = s.pool().acquire().await.unwrap();
            sqlx::query("PRAGMA journal_size_limit = 67108864")
                .execute(&mut *conn)
                .await
                .unwrap();
            held.push(conn);
        }
    }
    let (main0, _) = db_file_bytes(&s).await;
    let ev0 = events(&s).await;

    let stop = Arc::new(AtomicBool::new(false));
    let counter = Arc::new(AtomicU64::new(0));
    // LOAD_GATE=1: writers queue in the program, first come first served,
    // before they ask SQLite for the write lock. Harness only.
    let gate = (env_or("LOAD_GATE", "0") == "1").then(|| Arc::new(tokio::sync::Mutex::new(())));
    let mut tasks = Vec::new();
    for w in 0..writers {
        let (s, c, stop, counter) = (s.clone(), c.clone(), stop.clone(), counter.clone());
        let scen = scenario.to_owned();
        let gate = gate.clone();
        tasks.push(tokio::spawn(async move {
            let mut t = Tally::default();
            while !stop.load(Ordering::Relaxed) {
                let n = counter.fetch_add(1, Ordering::Relaxed);
                // s1: four tries compete for every slot of one provider.
                // s2/s3: every try has its own slot and provider.
                let (provider, k) = if scen == "s1" {
                    (&c.providers[0], n / 4)
                } else {
                    (&c.providers[(w + n as usize) % c.providers.len()], n)
                };
                let start = Instant::now();
                let turn = match &gate {
                    Some(g) => Some(g.lock().await),
                    None => None,
                };
                let r = s.create("booking", booking(&c, provider, k)).await;
                drop(turn);
                t.waits.push(start.elapsed());
                match r {
                    Ok(_) => t.ok += 1,
                    Err(e) => match kind(&format!("{e:?}")) {
                        "conflict" => t.conflict += 1,
                        "locked" => t.locked += 1,
                        _ => t.other += 1,
                    },
                }
            }
            t
        }));
    }
    // Readers for s2/s3: a dashboard list in a loop.
    let mut readers = Vec::new();
    if scenario != "s1" {
        for _ in 0..2 {
            let (s, stop) = (s.clone(), stop.clone());
            readers.push(tokio::spawn(async move {
                let mut n = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    let _ = s.list("booking").await;
                    n += 1;
                }
                n
            }));
        }
    }
    // s3: one long reader holds a read transaction open for the whole run.
    let mut long_reader = None;
    if scenario == "s3" {
        let mut conn = s.pool().acquire().await.unwrap();
        sqlx::query("BEGIN").execute(&mut *conn).await.unwrap();
        let _: i64 = sqlx::query_scalar("SELECT count(*) FROM event_log")
            .fetch_one(&mut *conn)
            .await
            .unwrap();
        long_reader = Some(conn);
    }

    // Sample the WAL once a second for the peak.
    let mut peak_wal = 0u64;
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(secs) {
        tokio::time::sleep(Duration::from_secs(1)).await;
        peak_wal = peak_wal.max(db_file_bytes(&s).await.1);
    }
    stop.store(true, Ordering::Relaxed);
    let mut all = Tally::default();
    for t in tasks {
        let t = t.await.unwrap();
        all.ok += t.ok;
        all.conflict += t.conflict;
        all.locked += t.locked;
        all.other += t.other;
        all.waits.extend(t.waits);
    }
    let mut reads = 0;
    for r in readers {
        reads += r.await.unwrap();
    }
    peak_wal = peak_wal.max(db_file_bytes(&s).await.1);
    // Close the long reader, then wait and look at the WAL again.
    if let Some(mut conn) = long_reader {
        sqlx::query("COMMIT").execute(&mut *conn).await.unwrap();
    }
    // LOAD_TRUNCATE=1: what a periodic `wal_checkpoint(TRUNCATE)` would do now.
    if env_or("LOAD_TRUNCATE", "0") == "1" {
        sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(s.pool())
            .await
            .unwrap();
    }
    let wal_closed = db_file_bytes(&s).await.1;
    // A little writing after the reader is gone (LOAD_AFTER tries, one at a
    // time): does the WAL shrink, stay, or get reused?
    let after_writes: u64 = env_or("LOAD_AFTER", "50").parse().unwrap();
    for i in 0..after_writes {
        let k = 4_000_000 + i;
        let _ = s.create("booking", booking(&c, &c.providers[0], k)).await;
    }
    let wal_rewritten = db_file_bytes(&s).await.1;
    tokio::time::sleep(Duration::from_secs(settle)).await;
    let (main1, wal_after) = db_file_bytes(&s).await;
    let ev1 = events(&s).await;

    all.waits.sort();
    let total = (all.ok + all.conflict + all.locked + all.other).max(1);
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let store = storage(&s).await;
    println!(
        "| {scenario} | {writers} | {secs}s | {prefill} | {total} | {ok} | {conf} | {locked} ({share:.2}%) | {other} | {p50:.1} | {p99:.1} | {p999:.1} | {max:.1} | {reads} | {ev:.2} | {bytes:.0} | {peak:.1} | {closed:.1} | {rewritten:.1} | {after:.1} | {load} | {store} |",
        ok = all.ok,
        conf = all.conflict,
        locked = all.locked,
        share = 100.0 * all.locked as f64 / total as f64,
        other = all.other,
        p50 = pct(&all.waits, 0.50),
        p99 = pct(&all.waits, 0.99),
        p999 = pct(&all.waits, 0.999),
        max = pct(&all.waits, 1.0),
        ev = (ev1 - ev0) as f64 / total as f64,
        bytes = (main1.saturating_sub(main0)) as f64 / total as f64,
        peak = peak_wal as f64 / 1_048_576.0,
        closed = wal_closed as f64 / 1_048_576.0,
        rewritten = wal_rewritten as f64 / 1_048_576.0,
        after = wal_after as f64 / 1_048_576.0,
        load = load
            .split_whitespace()
            .take(3)
            .collect::<Vec<_>>()
            .join(" "),
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "measurement, minutes long: run on purpose (see the file header)"]
async fn measure_write_load() {
    let scenario = env_or("LOAD_SCENARIO", "s1");
    assert!(["s1", "s2", "s3"].contains(&scenario.as_str()));
    let secs: u64 = env_or("LOAD_SECS", "10").parse().unwrap();
    let prefill: u64 = env_or("LOAD_PREFILL", "0").parse().unwrap();
    let settle: u64 = env_or("LOAD_SETTLE", "10").parse().unwrap();
    println!(
        "| scenario | writers | length | prefill | tries | ok | conflict (expected) | locked | other errors | p50 ms | p99 ms | p99.9 ms | max ms | list reads | events/try | db bytes/try | WAL peak MB | WAL reader closed MB | WAL after rewrite MB | WAL after settle MB | loadavg | storage |"
    );
    println!(
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
    );
    for w in env_or("LOAD_WRITERS", "1,4,8").split(',') {
        one_run(&scenario, w.trim().parse().unwrap(), secs, prefill, settle).await;
    }
}
