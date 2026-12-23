//! Colleagues and an existing site: a database made by v0.18.23 upgrades
//! with its admin unchanged, and an older program does not open it after.

use karb_core::{auth, db};
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqliteConnectOptions;
use std::borrow::Cow;

/// The newest migration v0.18.23 carries.
const V0_18_23: i64 = 20_261_222_180_000;

#[tokio::test]
async fn an_existing_site_keeps_its_admin_and_an_older_program_refuses_it() {
    let dir = tempfile::tempdir().unwrap();
    let options = SqliteConnectOptions::new()
        .filename(dir.path().join(db::DB_FILE))
        .create_if_missing(true)
        .foreign_keys(true);
    let old = SqlitePool::connect_with(options).await.unwrap();
    db::MIGRATOR.run_to(V0_18_23, &old).await.unwrap();
    let password = format!("pw-{}", std::process::id()).repeat(2);
    let before = auth::create_user(&old, "boss", &password, "admin")
        .await
        .unwrap();
    old.close().await;

    let pool = db::open(dir.path()).await.unwrap();
    let after = auth::user_by_id(&pool, &before.sub)
        .await
        .unwrap()
        .expect("still on");
    assert_eq!(after.perms, before.perms);
    assert_eq!(after.perms, ["*:*"]);
    assert!(auth::login(&pool, "boss", &password).await.is_ok());

    let older = Migrator {
        migrations: Cow::Owned(
            db::MIGRATOR
                .iter()
                .filter(|m| m.version <= V0_18_23)
                .cloned()
                .collect(),
        ),
        ..Migrator::DEFAULT
    };
    assert!(older.run(&pool).await.is_err());
}
