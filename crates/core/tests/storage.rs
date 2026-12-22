//! #90: the storage capability over the local-disk adapter: quotas,
//! multipart uploads, share links, expiry, the server-side small-file path
//! and wallet metering.

use chrono::{Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::{Clock, FixedClock};
use karb_core::ctx::Ctx;
use karb_core::storage::local::LocalDisk;
use karb_core::storage::{
    BlobKey, BlobStore, CompletedPart, Kind, Limits, Scope, StartUpload, Storage, StorageError,
};
use karb_core::wallet::{self, PriceList, UnitPrice, WalletCtx};
use karb_core::{db, storage};
use std::collections::HashMap;
use std::sync::Arc;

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
    let (_, url) = t.s.redeem_share(&token, &clock).await.unwrap();
    let grant = t.disk.verify_get(&query(&url.url), Utc::now()).unwrap();
    assert_eq!(grant.content_type, "application/pdf");
    assert_eq!(grant.disposition, storage::Disposition::Attachment);
    t.s.redeem_share(&token, &clock).await.unwrap();
    assert!(matches!(
        t.s.redeem_share(&token, &clock).await,
        Err(StorageError::LinkGone)
    ));
    // Time-limited.
    let (_, token2) =
        t.s.create_share(&ctx, &f.id, Scope::All, 1, None)
            .await
            .unwrap();
    let later = FixedClock(Utc::now() + Duration::hours(2));
    assert!(matches!(
        t.s.redeem_share(&token2, &later).await,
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
            t.s.redeem_share(bad, &clock).await,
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
        t.s.redeem_share(&token4, &clock).await,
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
            s.redeem_share(&token, &FixedClock(Utc::now()))
                .await
                .is_ok()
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
        t.s.redeem_share(&token, later.as_ref()).await,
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
    t.s.redeem_share(&token, &FixedClock(Utc::now()))
        .await
        .unwrap();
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

// ---- Published files beyond pictures ----

fn mp4_box(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    b.extend_from_slice(kind);
    b.extend_from_slice(body);
    b
}

fn media_start(name: &str, content_type: &str, size: usize) -> StartUpload {
    StartUpload {
        subject_id: storage::SITE_SUBJECT.into(),
        kind: Kind::Media,
        filename: name.into(),
        content_type: content_type.into(),
        size_bytes: size as u64,
        expires_in_hours: None,
    }
}

#[tokio::test]
async fn a_published_file_has_its_own_door_and_a_private_one_never_does() {
    let t = setup().await;
    let ctx = human();
    let pdf = b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n".to_vec();
    let clip = [
        mp4_box(b"ftyp", b"isom\0\0\0\0"),
        mp4_box(b"moov", &mp4_box(b"mvhd", &[0; 20])),
        mp4_box(b"mdat", &[7; 64]),
    ]
    .concat();

    // A document, in one call: served as a download, as itself.
    let doc =
        t.s.put_small(
            &ctx,
            storage::SITE_SUBJECT,
            Kind::Media,
            "فهرست.pdf",
            "application/pdf",
            pdf.clone(),
        )
        .await
        .unwrap();
    let u = t.s.file_url(&doc.id, Utc::now()).await.unwrap();
    let g = t.disk.verify_get(&query(&u.url), Utc::now()).unwrap();
    assert_eq!(g.key.as_str(), format!("o/{}", doc.id));
    assert_eq!(g.content_type, "application/pdf");
    assert_eq!(g.disposition, storage::Disposition::Attachment);
    assert_eq!(
        t.s.file_facts(&doc.id).await.unwrap(),
        ("application/pdf".to_owned(), pdf.len() as u64)
    );
    // It has no picture sizes, so the pictures' door does not know it.
    assert!(t.s.variants(&doc.id).await.unwrap().is_empty());
    assert!(matches!(
        t.s.media_url(&doc.id, 400, Utc::now()).await,
        Err(StorageError::NotFound)
    ));

    // A video, through the browser's upload: played in place.
    let film = upload(
        &t,
        &ctx,
        media_start("a.mp4", "video/mp4", clip.len()),
        &clip,
    )
    .await;
    let u = t.s.file_url(&film.id, Utc::now()).await.unwrap();
    let g = t.disk.verify_get(&query(&u.url), Utc::now()).unwrap();
    assert_eq!(g.content_type, "video/mp4");
    assert_eq!(g.disposition, storage::Disposition::Inline);

    // A private file of the same type is not found at the door, whoever asks.
    let mut req = start("s", pdf.len() as u64);
    req.content_type = "application/pdf".into();
    let private = upload(&t, &ctx, req, &pdf).await;
    assert!(matches!(
        t.s.file_url(&private.id, Utc::now()).await,
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        t.s.file_facts(&private.id).await,
        Err(StorageError::NotFound)
    ));
    // A picture keeps its own door; a deleted or unknown file has none.
    let img = image::RgbImage::from_pixel(8, 8, image::Rgb([1, 2, 3]));
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let pic =
        t.s.put_small(
            &ctx,
            storage::SITE_SUBJECT,
            Kind::Media,
            "p.png",
            "image/png",
            png,
        )
        .await
        .unwrap();
    for id in [pic.id.as_str(), "no-such-file"] {
        assert!(matches!(
            t.s.file_url(id, Utc::now()).await,
            Err(StorageError::NotFound)
        ));
    }
    t.s.delete(&ctx, &doc.id, Scope::All).await.unwrap();
    assert!(matches!(
        t.s.file_url(&doc.id, Utc::now()).await,
        Err(StorageError::NotFound)
    ));
}

#[tokio::test]
async fn a_file_that_is_not_what_it_says_is_never_published() {
    let t = setup().await;
    let ctx = human();
    let page = b"<!doctype html><script>alert(1)</script>".to_vec();
    let drawing = br#"<svg xmlns="http://www.w3.org/2000/svg"><script>1</script></svg>"#.to_vec();

    // Types that are never public are refused before a byte is sent.
    for ct in [
        "text/html",
        "image/svg+xml",
        "application/zip",
        "video/quicktime",
    ] {
        assert!(
            t.s.start_upload(&ctx, media_start("x", ct, 10))
                .await
                .is_err(),
            "{ct} at start"
        );
        let small =
            t.s.put_small(
                &ctx,
                storage::SITE_SUBJECT,
                Kind::Media,
                "x",
                ct,
                page.clone(),
            )
            .await;
        assert!(matches!(small, Err(StorageError::Invalid(_))), "{ct}");
    }

    // A page or a drawing sent under a public type is refused by its bytes,
    // in one call and at the end of a browser upload, and nothing is kept.
    for ct in storage::content::FILE_TYPES {
        for (i, bytes) in [&page, &drawing].into_iter().enumerate() {
            let small =
                t.s.put_small(
                    &ctx,
                    storage::SITE_SUBJECT,
                    Kind::Media,
                    "x",
                    ct,
                    bytes.clone(),
                )
                .await;
            assert!(matches!(small, Err(StorageError::Invalid(_))), "{ct} {i}");

            let plan =
                t.s.start_upload(&ctx, media_start("x", ct, bytes.len()))
                    .await
                    .unwrap();
            let (k, u, n) = t
                .disk
                .verify_part(&query(&plan.parts[0].url), Utc::now())
                .unwrap();
            let etag = t.disk.write_part(&k, &u, n, bytes).await.unwrap();
            let done =
                t.s.complete_upload(
                    &ctx,
                    &plan.file.id,
                    Scope::All,
                    &[CompletedPart {
                        part_number: n,
                        etag,
                    }],
                )
                .await;
            assert!(matches!(done, Err(StorageError::Invalid(_))), "{ct} {i}");
            assert!(matches!(
                t.s.file_url(&plan.file.id, Utc::now()).await,
                Err(StorageError::NotFound)
            ));
            let key = BlobKey::object(&plan.file.id).unwrap();
            assert!(t.disk.head(&key).await.unwrap().is_none(), "{ct} {i}");
        }
    }

    // A video that says where it was recorded is refused with a plain line.
    let place = mp4_box(
        b"moov",
        &mp4_box(
            b"udta",
            &mp4_box(b"\xA9xyz", b"\0\x12\x15\xC7+35.6892+051.3890/"),
        ),
    );
    let clip = [mp4_box(b"ftyp", b"isom\0\0\0\0"), place].concat();
    let refused =
        t.s.put_small(
            &ctx,
            storage::SITE_SUBJECT,
            Kind::Media,
            "a.mp4",
            "video/mp4",
            clip,
        )
        .await;
    match refused {
        Err(StorageError::Invalid(why)) => assert!(why.contains("place it was recorded"), "{why}"),
        other => panic!("a located video was accepted: {:?}", other.map(|f| f.id)),
    }
}

#[tokio::test]
async fn a_published_file_counts_against_the_quota_like_a_picture() {
    let limits = Limits {
        default_quota_bytes: 100,
        ..Limits::default()
    };
    let t = setup_with(limits, None).await;
    let ctx = human();
    let mut pdf = b"%PDF-1.7\n".to_vec();
    pdf.resize(80, b' ');
    t.s.put_small(
        &ctx,
        storage::SITE_SUBJECT,
        Kind::Media,
        "a.pdf",
        "application/pdf",
        pdf.clone(),
    )
    .await
    .unwrap();
    let second =
        t.s.put_small(
            &ctx,
            storage::SITE_SUBJECT,
            Kind::Media,
            "b.pdf",
            "application/pdf",
            pdf,
        )
        .await;
    assert!(matches!(second, Err(StorageError::QuotaExceeded { .. })));
}
