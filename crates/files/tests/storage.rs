//! #90: the storage capability over the local-disk adapter: quotas,
//! multipart uploads, share links, expiry, the server-side small-file path
//! and wallet metering.

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::{Clock, FixedClock, to_db};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::sdk::async_trait;
use karb_core::storage::blob::ObjectMeta;
use karb_core::wallet::{self, PriceList, UnitPrice, WalletCtx};
use karb_files as storage;
use karb_files::{
    BlobError, BlobKey, BlobStore, CompletedPart, Disposition, Kind, Limits, PresignedRequest,
    Scope, StartUpload, Storage, StorageError,
};
use karb_provider_disk::LocalDisk;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const MIB: u64 = 1024 * 1024;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    disk: Arc<LocalDisk>,
    s: Storage,
}

async fn setup_with(limits: Limits, prices: Option<PriceList>) -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let disk = Arc::new(
        LocalDisk::new(
            dir.path().join("blobs"),
            "https://example.ir/".parse().unwrap(),
            vec![9; 32],
        )
        .unwrap(),
    );
    let s = Storage::new(pool.clone(), disk.clone(), limits, prices);
    T {
        _dir: dir,
        pool,
        disk,
        s,
    }
}

async fn setup() -> T {
    setup_with(Limits::default(), None).await
}

fn human() -> Ctx {
    Ctx::system(Actor {
        sub: "u1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    })
}

/// A caller at a time of its own.
fn at(clock: &dyn Clock) -> Ctx {
    Ctx {
        clock: Arc::new(FixedClock(clock.now())),
        ..human()
    }
}

fn query(url: &str) -> HashMap<String, String> {
    url::Url::parse(url)
        .unwrap()
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect()
}

fn start(subject: &str, size: u64) -> StartUpload {
    StartUpload {
        subject_id: subject.into(),
        kind: Kind::File,
        filename: "../گزارش.pdf".into(),
        content_type: "application/pdf".into(),
        size_bytes: size,
        expires_in_hours: None,
    }
}

/// Plays the browser: PUTs each part to its presigned URL.
async fn upload(t: &T, ctx: &Ctx, req: StartUpload, body: &[u8]) -> storage::FileView {
    let plan = t.s.start_upload(ctx, req).await.unwrap();
    assert!(!plan.direct);
    let mut parts = Vec::new();
    for (i, (req, chunk)) in plan
        .parts
        .iter()
        .zip(body.chunks(plan.part_size as usize))
        .enumerate()
    {
        let (k, u, n) = t.disk.verify_part(&query(&req.url), Utc::now()).unwrap();
        assert_eq!(n as usize, i + 1);
        let etag = t.disk.write_part(&k, &u, n, chunk).await.unwrap();
        parts.push(CompletedPart {
            part_number: n,
            etag,
        });
    }
    t.s.complete_upload(ctx, &plan.file.id, Scope::All, &parts)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_large_multipart_upload_round_trips() {
    let t = setup().await;
    let ctx = human();
    let body: Vec<u8> = (0..(12 * MIB + 7)).map(|i| (i % 251) as u8).collect();
    let f = upload(&t, &ctx, start("user-1", body.len() as u64), &body).await;
    assert_eq!(f.state, "ready");
    assert_eq!(f.size_bytes, Some(body.len() as u64));
    assert_eq!(f.filename, "گزارش.pdf");
    let (_, back) =
        t.s.read(&f.id, Scope::Subject("user-1"), 20 * MIB)
            .await
            .unwrap();
    assert_eq!(back, body);
    // Another subject sees nothing.
    assert!(matches!(
        t.s.read(&f.id, Scope::Subject("user-2"), 20 * MIB).await,
        Err(StorageError::NotFound)
    ));
    let q = t.s.quota("user-1", Utc::now()).await.unwrap();
    assert_eq!((q.used_bytes, q.reserved_bytes), (body.len() as u64, 0));
    // An event per upload, with no file name in it.
    let after: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'storage.uploaded' AND entity_id = ?",
    )
    .bind(&f.id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert!(
        !after.contains("گزارش") && after.contains("size_bytes"),
        "{after}"
    );
}

#[tokio::test]
async fn quota_is_checked_before_urls_and_reserves_unfinished_uploads() {
    let t = setup_with(
        Limits {
            default_quota_bytes: 10 * MIB,
            ..Limits::default()
        },
        None,
    )
    .await;
    let ctx = human();
    let first = t.s.start_upload(&ctx, start("s", 6 * MIB)).await.unwrap();
    // The first upload's 6 MiB is reserved, so a second 6 MiB is refused.
    let e =
        t.s.start_upload(&ctx, start("s", 6 * MIB))
            .await
            .unwrap_err();
    assert!(
        matches!(e, StorageError::QuotaExceeded { available, .. } if available == 4 * MIB),
        "{e:?}"
    );
    // Other subjects have their own quota.
    t.s.start_upload(&ctx, start("other", 6 * MIB))
        .await
        .unwrap();
    // Aborting frees the reservation.
    t.s.abort_upload(&ctx, &first.file.id, Scope::All)
        .await
        .unwrap();
    t.s.start_upload(&ctx, start("s", 6 * MIB)).await.unwrap();
    // A per-subject quota overrides the default.
    t.s.set_quota(&ctx, "s", 100 * MIB).await.unwrap();
    t.s.start_upload(&ctx, start("s", 50 * MIB)).await.unwrap();
    assert!(matches!(
        t.s.start_upload(&ctx, start("s", 6 * 1024 * MIB)).await,
        Err(StorageError::TooLarge { .. })
    ));
    // Only people with the permission (or the kernel) set quotas.
    let agent = Ctx::system(Actor::agent_for(&ctx.actor));
    assert!(matches!(
        t.s.set_quota(&agent, "s", 1).await,
        Err(StorageError::Forbidden)
    ));
    let visitor = Ctx::system(Actor::visitor(vec![]));
    assert!(matches!(
        t.s.set_quota(&visitor, "s", 1).await,
        Err(StorageError::Forbidden)
    ));
}

#[tokio::test]
async fn a_file_larger_than_declared_is_rejected_on_completion() {
    let t = setup_with(
        Limits {
            default_quota_bytes: 20 * MIB,
            ..Limits::default()
        },
        None,
    )
    .await;
    let ctx = human();
    let plan = t.s.start_upload(&ctx, start("s", 10)).await.unwrap();
    let (k, u, n) = t
        .disk
        .verify_part(&query(&plan.parts[0].url), Utc::now())
        .unwrap();
    // The client sends 15 MiB against a 10-byte reservation.
    let etag = t
        .disk
        .write_part(&k, &u, n, &vec![1; 15 * MIB as usize])
        .await
        .unwrap();
    let e =
        t.s.complete_upload(
            &ctx,
            &plan.file.id,
            Scope::All,
            &[CompletedPart {
                part_number: 1,
                etag,
            }],
        )
        .await
        .unwrap_err();
    assert!(matches!(e, StorageError::Invalid(_)), "{e:?}");
    assert!(t.disk.head(&k).await.unwrap().is_none());
    assert_eq!(t.s.quota("s", Utc::now()).await.unwrap().used_bytes, 0);
}

/// A file is ready only when it is as large as was declared: with a part left
/// out, or one that came out shorter, nothing stands. The last part of a whole
/// file is rightly shorter than the others.
#[tokio::test]
async fn only_an_upload_of_the_declared_size_is_ready() {
    let limits = Limits {
        part_size_bytes: 5 * MIB,
        ..Limits::default()
    };
    let t = setup_with(limits, None).await;
    let ctx = human();
    let whole: Vec<u8> = (0..(11 * MIB + 7)).map(|i| (i % 251) as u8).collect();
    for (what, keep, last, ready) in [
        ("whole", &[0, 1, 2][..], 0, true),
        ("no last part", &[0, 1], 0, false),
        ("no second part", &[0, 2], 0, false),
        ("a last part one byte short", &[0, 1, 2], 1, false),
    ] {
        let size = whole.len() as u64;
        let plan = t.s.start_upload(&ctx, start("s", size)).await.unwrap();
        assert_eq!(plan.parts.len(), 3);
        let mut parts = Vec::new();
        for (i, chunk) in whole.chunks(plan.part_size as usize).enumerate() {
            let url = query(&plan.parts[i].url);
            let (k, u, n) = t.disk.verify_part(&url, Utc::now()).unwrap();
            let chunk = &chunk[..chunk.len() - if i == 2 { last } else { 0 }];
            let etag = t.disk.write_part(&k, &u, n, chunk).await.unwrap();
            if keep.contains(&i) {
                parts.push(CompletedPart {
                    part_number: n,
                    etag,
                });
            }
        }
        let id = &plan.file.id;
        let done = t.s.complete_upload(&ctx, id, Scope::All, &parts).await;
        let used = t.s.quota("s", Utc::now()).await.unwrap();
        if ready {
            assert_eq!(done.unwrap().size_bytes, Some(size), "{what}");
            assert_eq!(used.used_bytes, size);
            t.s.delete(&ctx, id, Scope::All).await.unwrap();
            continue;
        }
        let e = done.unwrap_err();
        assert!(matches!(e, StorageError::Invalid(_)), "{what}: {e:?}");
        let gone = t.s.get(id, Scope::All).await;
        assert!(matches!(gone, Err(StorageError::NotFound)), "{what}");
        assert_eq!((used.used_bytes, used.reserved_bytes), (0, 0), "{what}");
        assert_eq!(objects(&t), 0, "{what}");
    }
    // What was refused is held against nobody's wallet.
    let open = "SELECT COUNT(*) FROM wallet_hold WHERE state = 'open'";
    let open: i64 = sqlx::query_scalar(open).fetch_one(&t.pool).await.unwrap();
    assert_eq!(open, 0);
}

#[tokio::test]
async fn share_links_expire_and_honour_the_download_limit() {
    let t = setup().await;
    let ctx = human();
    let f = upload(&t, &ctx, start("s", 5), b"hello").await;
    let (share, token) =
        t.s.create_share(&ctx, &f.id, Scope::All, 2, Some(2))
            .await
            .unwrap();
    assert_eq!(share.max_downloads, Some(2));
    let clock = FixedClock(Utc::now());
    let (_, url) = t.s.redeem_share(&at(&clock), &token).await.unwrap();
    let grant = t.disk.verify_get(&query(&url.url), Utc::now()).unwrap();
    assert_eq!(grant.content_type, "application/pdf");
    assert_eq!(grant.disposition, storage::Disposition::Attachment);
    t.s.redeem_share(&at(&clock), &token).await.unwrap();
    assert!(matches!(
        t.s.redeem_share(&at(&clock), &token).await,
        Err(StorageError::LinkGone)
    ));
    // Time-limited.
    let (_, token2) =
        t.s.create_share(&ctx, &f.id, Scope::All, 1, None)
            .await
            .unwrap();
    let later = FixedClock(Utc::now() + Duration::hours(2));
    assert!(matches!(
        t.s.redeem_share(&at(&later), &token2).await,
        Err(StorageError::LinkGone)
    ));
    // Revoked, unknown and malformed tokens.
    let (s3, token3) =
        t.s.create_share(&ctx, &f.id, Scope::All, 1, None)
            .await
            .unwrap();
    t.s.revoke_share(&ctx, &s3.id, Scope::All).await.unwrap();
    for bad in [token3.as_str(), "nope", "", &"x".repeat(500)] {
        assert!(matches!(
            t.s.redeem_share(&at(&clock), bad).await,
            Err(StorageError::LinkGone)
        ));
    }
    // Only the hash is stored.
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM storage_share WHERE token_hash = ?")
        .bind(&token)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(stored, 0);
    // Bounds; agents may not publish files.
    assert!(
        t.s.create_share(&ctx, &f.id, Scope::All, 0, None)
            .await
            .is_err()
    );
    assert!(
        t.s.create_share(&ctx, &f.id, Scope::All, 24 * 31, None)
            .await
            .is_err()
    );
    assert!(
        t.s.create_share(&ctx, &f.id, Scope::All, 1, Some(0))
            .await
            .is_err()
    );
    let agent = Ctx::system(Actor::agent_for(&ctx.actor));
    assert!(matches!(
        t.s.create_share(&agent, &f.id, Scope::All, 1, None).await,
        Err(StorageError::Forbidden)
    ));
    // Deleting the file kills its links.
    let (_, token4) =
        t.s.create_share(&ctx, &f.id, Scope::All, 1, None)
            .await
            .unwrap();
    t.s.delete(&ctx, &f.id, Scope::All).await.unwrap();
    assert!(matches!(
        t.s.redeem_share(&at(&clock), &token4).await,
        Err(StorageError::LinkGone)
    ));
}

#[tokio::test]
async fn concurrent_redemptions_never_exceed_the_limit() {
    let t = setup().await;
    let ctx = human();
    let f = upload(&t, &ctx, start("s", 3), b"abc").await;
    let (_, token) =
        t.s.create_share(&ctx, &f.id, Scope::All, 1, Some(3))
            .await
            .unwrap();
    let mut tasks = Vec::new();
    for _ in 0..12 {
        let (s, token) = (t.s.clone(), token.clone());
        tasks.push(tokio::spawn(async move {
            s.redeem_share(&human(), &token).await.is_ok()
        }));
    }
    let mut ok = 0;
    for task in tasks {
        ok += task.await.unwrap() as u32;
    }
    assert_eq!(ok, 3);
}

#[tokio::test]
async fn the_sweep_removes_expired_files_and_abandoned_uploads() {
    let t = setup().await;
    let ctx = human();
    let mut req = start("s", 4);
    req.expires_in_hours = Some(1);
    let f = upload(&t, &ctx, req, b"temp").await;
    let keep = upload(&t, &ctx, start("s", 4), b"keep").await;
    let (_, token) =
        t.s.create_share(&ctx, &f.id, Scope::All, 24, None)
            .await
            .unwrap();
    let pending = t.s.start_upload(&ctx, start("s", 100)).await.unwrap();
    let key = BlobKey::object(&f.id).unwrap();
    assert!(t.disk.head(&key).await.unwrap().is_some());

    // Before expiry nothing goes.
    let r = t.s.sweep(Arc::new(FixedClock(Utc::now()))).await.unwrap();
    assert_eq!((r.expired_files, r.abandoned_uploads), (0, 0));

    let later: Arc<dyn Clock> = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
    let r = t.s.sweep(later.clone()).await.unwrap();
    assert_eq!((r.expired_files, r.abandoned_uploads), (1, 1));
    assert!(t.disk.head(&key).await.unwrap().is_none());
    assert!(matches!(
        t.s.get(&f.id, Scope::All).await,
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        t.s.get(&pending.file.id, Scope::All).await,
        Err(StorageError::NotFound)
    ));
    assert!(t.s.get(&keep.id, Scope::All).await.is_ok());
    assert!(matches!(
        t.s.redeem_share(&at(later.as_ref()), &token).await,
        Err(StorageError::LinkGone)
    ));
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event_log WHERE event IN ('storage.expired', 'storage.abandoned')",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(events, 2);
    // Tombstones go after 30 days.
    let much_later = Arc::new(FixedClock(Utc::now() + Duration::days(32)));
    let r = t.s.sweep(much_later).await.unwrap();
    assert!(r.tombstones >= 2, "{r:?}");
}

/// One file whose key is odd, or whose bytes the store can't remove, before a
/// sound one: the sound one goes, of the expired and of the unfinished.
#[tokio::test]
async fn an_odd_file_keeps_no_other_past_its_day() {
    for key in ["", "../outside", "o/no such file", "\u{0}"] {
        let t = setup().await;
        let ctx = human();
        let mut files = Vec::new();
        for _ in 0..2 {
            let mut req = start("s", 4);
            req.expires_in_hours = Some(1);
            files.push(upload(&t, &ctx, req, b"temp").await.id);
            let upload = t.s.start_upload(&ctx, start("s", 100)).await.unwrap();
            files.push(upload.file.id);
        }
        // No two files may have one key.
        for (id, tail) in files.iter().zip(["", "2"]) {
            sqlx::query("UPDATE storage_object SET blob_key = ? WHERE id = ?")
                .bind(format!("{key}{tail}"))
                .bind(id)
                .execute(&t.pool)
                .await
                .unwrap();
        }
        let later = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
        t.s.sweep(later).await.unwrap();
        for id in &files[2..] {
            let gone = t.s.get(id, Scope::All).await;
            assert!(matches!(gone, Err(StorageError::NotFound)), "{key:?}");
        }
    }
}

/// Of the expired files none could go: the unfinished upload goes, and then the
/// sweep has failed and says of what.
#[tokio::test]
async fn a_sweep_of_which_none_went_has_failed() {
    let t = setup().await;
    let ctx = human();
    let mut req = start("s", 4);
    req.expires_in_hours = Some(1);
    let file = upload(&t, &ctx, req, b"temp").await.id;
    let pending = t.s.start_upload(&ctx, start("s", 100)).await.unwrap();
    sqlx::query("UPDATE storage_object SET blob_key = '../outside' WHERE id = ?")
        .bind(&file)
        .execute(&t.pool)
        .await
        .unwrap();
    let later = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
    let failed = t.s.sweep(later).await.unwrap_err().to_string();
    assert!(failed.contains("not one of 1 expired files"), "{failed}");
    let gone = t.s.get(&pending.file.id, Scope::All).await;
    assert!(matches!(gone, Err(StorageError::NotFound)));
}

/// The browser's parts of a started upload, put on the disk.
async fn parts_of(t: &T, plan: &storage::UploadPlan, body: &[u8]) -> Vec<CompletedPart> {
    let url = query(&plan.parts[0].url);
    let (key, upload, n) = t.disk.verify_part(&url, Utc::now()).unwrap();
    let etag = t.disk.write_part(&key, &upload, n, body).await.unwrap();
    vec![CompletedPart {
        part_number: n,
        etag,
    }]
}

/// Whether the file is there, ready and with its bytes, or gone with them.
async fn whole(t: &T, id: &str) -> bool {
    let key = BlobKey::object(id).unwrap();
    let bytes = t.disk.head(&key).await.unwrap().is_some();
    let ready = matches!(t.s.get(id, Scope::All).await, Ok(f) if f.state == "ready");
    assert_eq!(
        bytes, ready,
        "a file without bytes, or bytes without a file"
    );
    ready
}

/// An old upload is finished in the moment the sweep is at work: it stays, or
/// the person is told that it is gone. Never "ready" without its bytes.
#[tokio::test]
async fn an_upload_finished_while_the_sweep_is_at_work_is_whole_or_gone() {
    // Finished between the sweep's question and its second file: the trigger
    // marks it as the finishing does, its bytes are there.
    let t = setup().await;
    let ctx = human();
    let first = t.s.start_upload(&ctx, start("s", 4)).await.unwrap();
    let second = t.s.start_upload(&ctx, start("s", 4)).await.unwrap();
    let id = &second.file.id;
    t.disk
        .put(
            &BlobKey::object(id).unwrap(),
            b"body".to_vec(),
            "application/pdf",
        )
        .await
        .unwrap();
    let person = format!(
        "CREATE TRIGGER person AFTER UPDATE ON storage_object
         WHEN NEW.id = '{}' AND NEW.state = 'deleted'
         BEGIN UPDATE storage_object SET state = 'ready', size_bytes = 4, upload_id = NULL
               WHERE id = '{id}' AND state = 'uploading'; END",
        first.file.id
    );
    let person = sqlx::query(sqlx::AssertSqlSafe(person));
    person.execute(&t.pool).await.unwrap();
    let later = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
    let swept = t.s.sweep(later).await.unwrap();
    assert_eq!(swept.abandoned_uploads, 1);
    assert!(whole(&t, id).await);

    // Both at once, in earnest.
    let (mut kept, mut gone) = (0, 0);
    for _ in 0..40 {
        let t = Arc::new(setup().await);
        let plan = t.s.start_upload(&ctx, start("s", 4)).await.unwrap();
        let parts = parts_of(&t, &plan, b"body").await;
        let id = plan.file.id.clone();
        let sweep = {
            let t = t.clone();
            let later = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
            tokio::spawn(async move { t.s.sweep(later).await })
        };
        let done = t.s.complete_upload(&ctx, &id, Scope::All, &parts).await;
        sweep.await.unwrap().ok();
        let there = whole(&t, &id).await;
        assert_eq!(done.is_ok(), there, "what the person was told: {done:?}");
        if there { kept += 1 } else { gone += 1 }
    }
    println!("kept {kept}, gone {gone}");
}

/// The sweep was cut off after it had claimed an upload, and a store that
/// can't be reached: the next sweep takes it, bytes and all.
#[tokio::test]
async fn an_upload_the_sweep_had_begun_with_is_taken_by_the_next() {
    let t = setup().await;
    let ctx = human();
    let plan = t.s.start_upload(&ctx, start("s", 4)).await.unwrap();
    let cut = "UPDATE storage_object SET state = 'deleted', deleted_at = '2026'";
    sqlx::query(cut).execute(&t.pool).await.unwrap();
    let later = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
    let swept = t.s.sweep(later.clone()).await.unwrap();
    assert_eq!(swept.abandoned_uploads, 1);
    let events = "SELECT count(*) FROM event_log WHERE event = 'storage.abandoned'";
    let events: i64 = sqlx::query_scalar(events).fetch_one(&t.pool).await.unwrap();
    assert_eq!(events, 1);
    assert_eq!(t.s.sweep(later).await.unwrap().abandoned_uploads, 0);
    assert!(!whole(&t, &plan.file.id).await);

    // It can't be removed today: it is an open upload again, not half gone.
    let plan = t.s.start_upload(&ctx, start("s", 4)).await.unwrap();
    let odd = "UPDATE storage_object SET blob_key = '../outside' WHERE id = ?";
    let odd = sqlx::query(odd).bind(&plan.file.id);
    odd.execute(&t.pool).await.unwrap();
    let later = Arc::new(FixedClock(Utc::now() + Duration::hours(25)));
    assert!(t.s.sweep(later).await.is_err());
    let state = "SELECT state FROM storage_object WHERE id = ?";
    let state: String = sqlx::query_scalar(state)
        .bind(&plan.file.id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(state, "uploading");
}

/// Another sweep is at work on it just now: that one's is not given back, or a
/// person could finish it while its bytes go.
#[tokio::test]
async fn an_upload_another_sweep_holds_is_left_to_it() {
    let t = setup().await;
    let plan = t.s.start_upload(&human(), start("s", 4)).await.unwrap();
    let now = Utc::now() + Duration::hours(25);
    let held = "UPDATE storage_object SET state = 'deleted', deleted_at = ?";
    for (minutes, taken) in [(1, 0), (61, 1)] {
        sqlx::query(held)
            .bind(to_db(now - Duration::minutes(minutes)))
            .execute(&t.pool)
            .await
            .unwrap();
        let swept = t.s.sweep(Arc::new(FixedClock(now))).await.unwrap();
        assert_eq!(swept.abandoned_uploads, taken, "held for {minutes} minutes");
    }
    assert!(!whole(&t, &plan.file.id).await);
}

#[tokio::test]
async fn usage_is_metered_through_the_wallet() {
    let prices = PriceList {
        units: vec![UnitPrice {
            capability: "storage".into(),
            unit: "gb_uploaded".into(),
            rial_per_unit: 1_000_000_000,
        }],
        ..PriceList::default()
    };
    let t = setup_with(Limits::default(), Some(prices)).await;
    let ctx = human();
    // Free mode: recorded, never blocked.
    let f = upload(&t, &ctx, start("s", 1000), &[7; 1000]).await;
    let entries = wallet::ledger(&t.pool, None, 10).await.unwrap();
    let cap = entries.iter().find(|e| e.kind == "capture").unwrap();
    assert_eq!(cap.capability.as_deref(), Some("storage"));
    assert_eq!(cap.unit.as_deref(), Some("gb_uploaded"));
    assert_eq!(cap.provider.as_deref(), Some("local"));
    assert!((cap.quantity.unwrap() - 1e-6).abs() < 1e-12);
    let (_, token) =
        t.s.create_share(&ctx, &f.id, Scope::All, 1, None)
            .await
            .unwrap();
    t.s.redeem_share(&human(), &token).await.unwrap();
    let units: Vec<_> = wallet::ledger(&t.pool, None, 20)
        .await
        .unwrap()
        .into_iter()
        .filter(|e| e.kind == "capture")
        .filter_map(|e| e.unit)
        .collect();
    assert!(units.contains(&"gb_downloaded".to_owned()), "{units:?}");

    // Prepaid with too little credit: the upload is refused before any URL.
    wallet::topup(
        &WalletCtx::new(&t.pool, &Ctx::system(Actor::system())),
        10,
        "t1",
    )
    .await
    .unwrap();
    let e =
        t.s.start_upload(&ctx, start("s", 1_000_000))
            .await
            .unwrap_err();
    assert!(matches!(e, StorageError::InsufficientFunds), "{e:?}");
    let q = t.s.quota("s", Utc::now()).await.unwrap();
    assert_eq!(q.reserved_bytes, 0);
}

#[tokio::test]
async fn small_files_are_processed_server_side_and_counted() {
    let t = setup_with(
        Limits {
            default_quota_bytes: 2000,
            max_small_bytes: 1500,
            ..Limits::default()
        },
        None,
    )
    .await;
    let ctx = human();
    let f =
        t.s.put_small(
            &ctx,
            "s",
            Kind::File,
            "note.txt",
            "text/plain",
            vec![1; 1000],
        )
        .await
        .unwrap();
    assert_eq!(f.size_bytes, Some(1000));
    assert!(matches!(
        t.s.put_small(&ctx, "s", Kind::File, "b", "text/plain", vec![1; 1600])
            .await,
        Err(StorageError::TooLarge { .. })
    ));
    assert!(matches!(
        t.s.put_small(&ctx, "s", Kind::File, "b", "text/plain", vec![1; 1100])
            .await,
        Err(StorageError::QuotaExceeded { .. })
    ));
    // An image that is not what it claims is refused.
    assert!(matches!(
        t.s.put_small(
            &ctx,
            "s",
            Kind::File,
            "x.png",
            "image/png",
            b"<html>".to_vec()
        )
        .await,
        Err(StorageError::Invalid(_))
    ));
    assert!(matches!(
        t.s.put_small(
            &ctx,
            "s",
            Kind::Media,
            "x.html",
            "text/html",
            b"<html>".to_vec()
        )
        .await,
        Err(StorageError::Invalid(_))
    ));
    let (_, bytes) = t.s.read(&f.id, Scope::All, 10_000).await.unwrap();
    assert_eq!(bytes.len(), 1000);
}

#[tokio::test]
async fn media_gets_webp_variants_and_files_do_not() {
    let t = setup().await;
    let ctx = human();
    let img = image::RgbImage::from_pixel(700, 300, image::Rgb([10, 120, 200]));
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let m =
        t.s.put_small(
            &ctx,
            storage::SITE_SUBJECT,
            Kind::Media,
            "hero.png",
            "image/png",
            png.clone(),
        )
        .await
        .unwrap();
    let mut names: Vec<_> = t.s.variants(&m.id).await.unwrap();
    names.sort();
    assert_eq!(
        names,
        vec![
            ("full.webp".to_owned(), 700),
            ("w320.webp".into(), 320),
            ("w640.webp".into(), 640)
        ]
    );
    let u = t.s.media_url(&m.id, 400, Utc::now()).await.unwrap();
    let g = t.disk.verify_get(&query(&u.url), Utc::now()).unwrap();
    assert_eq!(g.key.as_str(), format!("v/{}/w640.webp", m.id));
    assert_eq!(g.disposition, storage::Disposition::Inline);

    // A private file is never reachable as media, even if it is an image.
    let mut req = start("s", png.len() as u64);
    req.content_type = "image/png".into();
    let f = upload(&t, &ctx, req, &png).await;
    assert!(matches!(
        t.s.media_url(&f.id, 400, Utc::now()).await,
        Err(StorageError::NotFound)
    ));
    // Deleting media removes its variants too.
    t.s.delete(&ctx, &m.id, Scope::All).await.unwrap();
    let vkey = BlobKey::variant(&m.id, "w320.webp").unwrap();
    assert!(t.disk.head(&vkey).await.unwrap().is_none());
    // A multipart media upload that is not an image is refused at the start.
    let mut req = start("site", 10);
    req.kind = Kind::Media;
    req.content_type = "image/svg+xml".into();
    assert!(t.s.start_upload(&ctx, req).await.is_err());
}

#[tokio::test]
async fn active_content_is_never_served_as_itself() {
    let t = setup().await;
    let ctx = human();
    let mut req = start("s", 20);
    req.content_type = "text/html; charset=utf-8".into();
    req.filename = "x.html".into();
    let f = upload(&t, &ctx, req, b"<script>1</script>xx").await;
    assert_eq!(f.content_type, "text/html");
    let d = t.s.download(&f.id, Scope::All, Utc::now()).await.unwrap();
    let g = t.disk.verify_get(&query(&d.url), Utc::now()).unwrap();
    assert_eq!(g.content_type, "application/octet-stream");
    assert_eq!(g.disposition, storage::Disposition::Attachment);
}

#[tokio::test]
async fn bad_subjects_and_cross_subject_access_are_refused() {
    let t = setup().await;
    let ctx = human();
    for bad in ["", "a/b", "../x", "x y", &"a".repeat(129)] {
        assert!(
            t.s.start_upload(&ctx, start(bad, 10)).await.is_err(),
            "{bad:?}"
        );
    }
    let f = upload(&t, &ctx, start("alice", 3), b"abc").await;
    let other = Scope::Subject("bob");
    assert!(matches!(
        t.s.delete(&ctx, &f.id, other).await,
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        t.s.create_share(&ctx, &f.id, other, 1, None).await,
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        t.s.download(&f.id, other, Utc::now()).await,
        Err(StorageError::NotFound)
    ));
    assert_eq!(t.s.list(other, None, None, 50).await.unwrap().len(), 0);
    assert_eq!(
        t.s.list(Scope::Subject("alice"), None, None, 50)
            .await
            .unwrap()
            .len(),
        1
    );
}

/// Every file under the store's objects.
fn objects(t: &T) -> usize {
    fn count(dir: &std::path::Path) -> usize {
        let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
        entries
            .map(|e| match e.path() {
                p if p.is_dir() => count(&p),
                _ => 1,
            })
            .sum()
    }
    count(&t._dir.path().join("blobs/objects"))
}

/// Starts an upload of one picture and sends its part.
async fn picture_sent(t: &T, ctx: &Ctx) -> (String, Vec<CompletedPart>) {
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(image::RgbImage::new(700, 300))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let mut req = start("user-1", png.len() as u64);
    req.content_type = "image/png".into();
    let plan = t.s.start_upload(ctx, req).await.unwrap();
    let url = query(&plan.parts[0].url);
    let (k, u, n) = t.disk.verify_part(&url, Utc::now()).unwrap();
    let etag = t.disk.write_part(&k, &u, n, &png).await.unwrap();
    let part = CompletedPart {
        part_number: n,
        etag,
    };
    (plan.file.id, vec![part])
}

/// The disk store, and what another does in the middle of a finish: it runs to
/// its end at one call of the store, so the order is the same on any machine.
struct Meanwhile {
    disk: Arc<LocalDisk>,
    at: At,
    other: tokio::sync::Mutex<Option<Other>>,
    /// A size was written.
    sized: AtomicBool,
}

type Other = std::pin::Pin<Box<dyn Future<Output = ()> + Send>>;

#[derive(Clone, Copy, PartialEq)]
enum At {
    /// The parts are joined, and nothing is judged yet.
    Joined,
    /// One small size is written and in the table, the next one written.
    SecondSize,
}

impl Meanwhile {
    /// The service over `t`'s site, with `other` in the middle.
    fn of(t: &T, at: At, other: impl Future<Output = ()> + Send + 'static) -> Storage {
        let store = Meanwhile {
            disk: t.disk.clone(),
            at,
            other: tokio::sync::Mutex::new(Some(Box::pin(other))),
            sized: AtomicBool::new(false),
        };
        Storage::new(t.pool.clone(), Arc::new(store), Limits::default(), None)
    }

    async fn reached(&self, at: At) {
        if at == self.at
            && let Some(other) = self.other.lock().await.take()
        {
            other.await;
        }
    }
}

#[async_trait]
impl BlobStore for Meanwhile {
    fn id(&self) -> &'static str {
        self.disk.id()
    }
    fn direct(&self) -> bool {
        self.disk.direct()
    }
    async fn create_multipart(&self, key: &BlobKey, ct: &str) -> Result<String, BlobError> {
        self.disk.create_multipart(key, ct).await
    }
    fn presign_part(
        &self,
        key: &BlobKey,
        upload_id: &str,
        part_number: u32,
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<PresignedRequest, BlobError> {
        self.disk
            .presign_part(key, upload_id, part_number, now, ttl)
    }
    async fn complete_multipart(
        &self,
        key: &BlobKey,
        upload_id: &str,
        parts: &[CompletedPart],
    ) -> Result<ObjectMeta, BlobError> {
        let joined = self.disk.complete_multipart(key, upload_id, parts).await;
        self.reached(At::Joined).await;
        joined
    }
    async fn abort_multipart(&self, key: &BlobKey, upload_id: &str) -> Result<(), BlobError> {
        self.disk.abort_multipart(key, upload_id).await
    }
    async fn head(&self, key: &BlobKey) -> Result<Option<ObjectMeta>, BlobError> {
        self.disk.head(key).await
    }
    fn presign_get(
        &self,
        key: &BlobKey,
        filename: &str,
        content_type: &str,
        disposition: Disposition,
        now: DateTime<Utc>,
        ttl: Duration,
    ) -> Result<PresignedRequest, BlobError> {
        self.disk
            .presign_get(key, filename, content_type, disposition, now, ttl)
    }
    async fn put(&self, key: &BlobKey, bytes: Vec<u8>, ct: &str) -> Result<(), BlobError> {
        let first = !self.sized.swap(true, Ordering::SeqCst);
        self.disk.put(key, bytes, ct).await?;
        if !first {
            self.reached(At::SecondSize).await;
        }
        Ok(())
    }
    async fn get(&self, key: &BlobKey, max_bytes: u64) -> Result<Vec<u8>, BlobError> {
        self.disk.get(key, max_bytes).await
    }
    async fn delete(&self, key: &BlobKey) -> Result<(), BlobError> {
        self.disk.delete(key).await
    }
}

/// What the other finish writes: over an open upload only, as the service does.
async fn finished_by_another(pool: sqlx::SqlitePool, size: i64) {
    let ready = sqlx::query(
        "UPDATE storage_object SET state = 'ready', size_bytes = ?, upload_id = NULL
         WHERE state = 'uploading'",
    );
    let done = ready.bind(size).execute(&pool).await.unwrap();
    assert_eq!(done.rows_affected(), 1, "it came first");
}

/// Only an open upload becomes a file: one deleted while it is finished
/// stays deleted, with none of its bytes and no charge.
#[tokio::test]
async fn an_upload_deleted_while_it_is_finished_stays_deleted() {
    let t = setup().await;
    let ctx = human();
    let (id, parts) = picture_sent(&t, &ctx).await;
    let other = {
        let (s, ctx, id) = (t.s.clone(), human(), id.clone());
        async move { s.delete(&ctx, &id, Scope::All).await.unwrap() }
    };
    let s = Meanwhile::of(&t, At::SecondSize, other);

    let done = s.complete_upload(&ctx, &id, Scope::All, &parts).await;
    assert!(matches!(done, Err(StorageError::NotFound)));
    let state: String = sqlx::query_scalar("SELECT state FROM storage_object")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(state, "deleted");
    assert_eq!(objects(&t), 0);
    for (what, none) in [
        ("event_log WHERE event = 'storage.uploaded'", 0),
        ("storage_variant", 0),
        ("wallet_hold WHERE state != 'released'", 0),
    ] {
        let n: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {what}")))
                .fetch_one(&t.pool)
                .await
                .unwrap();
        assert_eq!(n, none, "{what}");
    }
}

/// A small picture whose arrival can't be written down leaves none of the
/// sizes made of it.
#[tokio::test]
async fn a_small_picture_that_is_taken_back_leaves_no_size_of_it() {
    let t = setup().await;
    sqlx::query(
        "CREATE TRIGGER no_upload BEFORE INSERT ON event_log
         WHEN NEW.event = 'storage.uploaded' BEGIN SELECT RAISE(ABORT, 'made up'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(image::RgbImage::new(700, 300))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let ctx = human();
    let put =
        t.s.put_small(&ctx, "s", Kind::Media, "a.png", "image/png", png);
    assert!(put.await.is_err());
    assert_eq!(objects(&t), 0);
    let sizes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM storage_variant")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(sizes, 0);
}

/// A second finish that is refused, for its size or its picture, leaves the
/// file the first one finished.
#[tokio::test]
async fn a_refused_second_finish_leaves_the_finished_file() {
    for (kind, declared) in [(Kind::Media, 100), (Kind::File, 10)] {
        let t = setup().await;
        let ctx = human();
        let mut req = start("user-1", declared);
        (req.kind, req.content_type) = (kind, "image/png".into());
        let plan = t.s.start_upload(&ctx, req).await.unwrap();
        let url = query(&plan.parts[0].url);
        let (k, u, n) = t.disk.verify_part(&url, Utc::now()).unwrap();
        let etag = t.disk.write_part(&k, &u, n, &[7; 100]).await.unwrap();
        let part = CompletedPart {
            part_number: n,
            etag,
        };
        let id = plan.file.id;
        let parts = [part];
        let other = finished_by_another(t.pool.clone(), 100);
        let s = Meanwhile::of(&t, At::Joined, other);

        let done = s.complete_upload(&ctx, &id, Scope::All, &parts).await;
        assert_eq!(done.unwrap().state, "ready");
        assert_eq!(objects(&t), 1);
        let rejected = "SELECT COUNT(*) FROM event_log WHERE event = 'storage.rejected'";
        let n: i64 = sqlx::query_scalar(rejected)
            .fetch_one(&t.pool)
            .await
            .unwrap();
        assert_eq!(n, 0);
    }
}

/// Finished by two at once: one file, one event, one charge, and both are
/// told of it.
#[tokio::test]
async fn an_upload_finished_twice_at_once_is_counted_once() {
    let t = setup().await;
    let ctx = human();
    let (id, parts) = picture_sent(&t, &ctx).await;
    let s = Meanwhile::of(&t, At::SecondSize, finished_by_another(t.pool.clone(), 5));

    let done = s.complete_upload(&ctx, &id, Scope::All, &parts).await;
    let f = done.unwrap();
    assert_eq!((f.state.as_str(), f.size_bytes), ("ready", Some(5)));
    assert!(objects(&t) > 1);
    let counted = "SELECT (SELECT COUNT(*) FROM event_log WHERE event = 'storage.uploaded')
                        + (SELECT COUNT(*) FROM wallet_hold WHERE state = 'captured')";
    let n: i64 = sqlx::query_scalar(counted)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

/// A process that dies while the bytes are being written leaves a row with
/// no upload id beside a whole object: aborting it takes both.
#[tokio::test]
async fn aborting_an_interrupted_small_upload_removes_its_bytes() {
    let t = setup().await;
    let ctx = human();
    let mut put =
        Box::pin(t.s.put_small(&ctx, "site", Kind::File, "a", "text/plain", b"abc".to_vec()));
    // Polled by hand until the object exists, then dropped.
    let (id, path) = loop {
        let done =
            std::future::poll_fn(|cx| std::task::Poll::Ready(put.as_mut().poll(cx).is_ready()))
                .await;
        assert!(!done, "finished before it could be interrupted");
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        let row: Option<(String, String)> =
            sqlx::query_as("SELECT id, blob_key FROM storage_object")
                .fetch_optional(&t.pool)
                .await
                .unwrap();
        if let Some((id, key)) = row {
            let path = t.disk.object_path(&BlobKey::parse(&key).unwrap());
            if path.exists() {
                break (id, path);
            }
        }
    };
    drop(put);
    t.s.delete(&ctx, &id, Scope::All).await.unwrap();
    assert!(!path.exists());
}

/// A file whose arrival can't be written down is taken back: no half-made row
/// holds the room it asked for until the sweep.
#[tokio::test]
async fn a_small_file_that_cannot_be_logged_is_taken_back() {
    let t = setup().await;
    sqlx::query(
        "CREATE TRIGGER no_upload BEFORE INSERT ON event_log
         WHEN NEW.event = 'storage.uploaded' BEGIN SELECT RAISE(ABORT, 'made up'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let ctx = human();
    let put =
        t.s.put_small(&ctx, "s", Kind::File, "a.txt", "text/plain", vec![1; 1000]);
    assert!(put.await.is_err());
    let states: Vec<String> = sqlx::query_scalar("SELECT state FROM storage_object")
        .fetch_all(&t.pool)
        .await
        .unwrap();
    assert_eq!(states, ["deleted"]);
    let quota = t.s.quota("s", ctx.clock.now()).await.unwrap();
    assert_eq!((quota.used_bytes, quota.reserved_bytes), (0, 0));
}
