//! Every secret already given out is stored as the sha256 hex of its text,
//! and is still accepted: a fixed text in, a fixed stored form. All made up.

use chrono::Utc;
use karb_core::auth::{create_user, redeem_setup_link, session_user};
use karb_core::ids::UuidV7;
use karb_core::{db, end_user};

#[tokio::test]
async fn a_session_a_setup_link_and_a_code_stored_today_are_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let user = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    for sql in [
        "INSERT INTO sessions (token_hash, user_id, created_at, expires_at) VALUES
         ('5e8adad61b60fbc69eff347b37fcb6985d6fea20bb2f502d27f395916c24fc99', ?, '2026-01-01T00:00:00.000Z', '2999-01-01T00:00:00.000Z')",
        "INSERT INTO setup_link (token_hash, user_id, expires_at) VALUES
         ('a7f006da4983583536b361bc46d876a4aec53d29b1eb2637b530ec3fabd087ef', ?, '2999-01-01T00:00:00.000Z')",
    ] {
        sqlx::query(sql)
            .bind(&user.sub)
            .execute(&pool)
            .await
            .unwrap();
    }
    sqlx::query(
        "INSERT INTO end_user_code (phone, code_hash, sent_at, expires_at, attempts) VALUES
         ('09121234567', 'a4d8de563193c547cdeb7bcef7d29a6916ccfe90952818ebe7ec0b0e266df1ae',
          '2026-01-01T00:00:00.000Z', '2999-01-01T00:00:00.000Z', 0)",
    )
    .execute(&pool)
    .await
    .unwrap();

    let who = session_user(&pool, "made-up-session-token").await.unwrap();
    assert_eq!(who.unwrap().username, "owner");
    end_user::verify_code(&pool, "09121234567", "481516", Utc::now(), &UuidV7)
        .await
        .unwrap();
    // Last: it ends the person's sessions.
    let name = redeem_setup_link(&pool, "made-up-setup-token", "pw-654321-new")
        .await
        .unwrap();
    assert_eq!(name, "owner");
}
