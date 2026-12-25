//! The CRM payment permission and an existing site: every stored role that
//! may change opportunities gets it, once, and no other role does.

use karb_core::db;
use sqlx::SqlitePool;
use sqlx::sqlite::SqliteConnectOptions;

/// The migration before the one that hands the permission out.
const BEFORE: i64 = 20_261_222_214_500;

#[tokio::test]
async fn roles_that_change_opportunities_keep_recording_payments() {
    let dir = tempfile::tempdir().unwrap();
    let options = SqliteConnectOptions::new()
        .filename(dir.path().join(db::DB_FILE))
        .create_if_missing(true)
        .foreign_keys(true);
    let old = SqlitePool::connect_with(options).await.unwrap();
    db::MIGRATOR.run_to(BEFORE, &old).await.unwrap();
    let roles = [
        (
            "sales",
            r#"["crm_opportunity:read","crm_opportunity:write"]"#,
        ),
        ("crm_all", r#"["crm_opportunity:*"]"#),
        ("viewer", r#"["crm_opportunity:read"]"#),
        ("content", r#"["page:write"]"#),
    ];
    for (name, perms) in roles {
        sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?1, ?1, ?2)")
            .bind(name)
            .bind(perms)
            .execute(&old)
            .await
            .unwrap();
    }
    old.close().await;

    let pool = db::open(dir.path()).await.unwrap();
    let holders: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM roles, json_each(roles.perms)
         WHERE value = 'crm_payment:write' ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(holders, ["crm_all", "sales"]);
    // The owner's role holds everything already.
    let owner: String = sqlx::query_scalar("SELECT perms FROM roles WHERE name = 'admin'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(owner, r#"["*:*"]"#);
}
