use ground_core::auth::{
    ActorKind, AuthError, PasswordGate, User, create_user, login, logout, revoke_other_sessions,
    session_user, set_password,
};
use ground_core::db;
use std::time::Duration;

async fn pool() -> (tempfile::TempDir, sqlx::SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

#[tokio::test]
async fn login_roundtrip() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let token = login(&pool, "admin", "pw-123456").await.unwrap();
    let u = session_user(&pool, &token).await.unwrap().unwrap();
    assert_eq!(u.username, "admin");
    assert!(u.can("settings:write"));
}

#[tokio::test]
async fn wrong_password_is_invalid_credentials() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let r = login(&pool, "admin", "nope").await;
    assert!(matches!(r, Err(AuthError::InvalidCredentials)));
}

#[tokio::test]
async fn unknown_user_is_invalid_credentials() {
    let (_d, pool) = pool().await;
    let r = login(&pool, "ghost", "whatever").await;
    assert!(matches!(r, Err(AuthError::InvalidCredentials)));
}

#[tokio::test]
async fn logout_invalidates_session() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let token = login(&pool, "admin", "pw-123456").await.unwrap();
    logout(&pool, &token).await.unwrap();
    assert!(session_user(&pool, &token).await.unwrap().is_none());
}

#[tokio::test]
async fn expired_session_is_none() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let token = login(&pool, "admin", "pw-123456").await.unwrap();
    sqlx::query("UPDATE sessions SET expires_at = '2000-01-01T00:00:00.000Z'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(session_user(&pool, &token).await.unwrap().is_none());
}

#[tokio::test]
async fn token_is_stored_hashed() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let token = login(&pool, "admin", "pw-123456").await.unwrap();
    let stored: String = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_ne!(stored, token);
    assert_eq!(stored.len(), 64);
}

#[tokio::test]
async fn unknown_role_is_error() {
    let (_d, pool) = pool().await;
    assert!(create_user(&pool, "x", "pw-123456", "nope").await.is_err());
}

#[test]
fn perm_matching() {
    let u = User {
        sub: "1".into(),
        username: "u".into(),
        perms: vec!["settings:*".into()],
        kind: ActorKind::Human,
    };
    assert!(u.can("settings:write"));
    assert!(!u.can("posts:write"));
    let all = User {
        perms: vec!["*:*".into()],
        ..u
    };
    assert!(all.can("posts:write"));
}

#[tokio::test]
async fn login_is_bounded() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let gate = PasswordGate::new(1, Duration::from_millis(50));
    let held = gate.semaphore().acquire_owned().await.unwrap();
    let r = gate.login(&pool, "admin", "pw-123456").await;
    assert!(matches!(r, Err(AuthError::Busy)), "got {r:?}");
    let r = gate.create_user(&pool, "x", "pw-123456", "admin").await;
    assert!(matches!(r, Err(AuthError::Busy)), "got {r:?}");

    drop(held);
    assert!(gate.login(&pool, "admin", "pw-123456").await.is_ok());
}

// H0-10: password change, session revocation, CLI reset.

#[tokio::test]
async fn changing_the_password_keeps_this_session_and_ends_the_others() {
    let (_d, pool) = pool().await;
    let user = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let here = login(&pool, "admin", "pw-123456").await.unwrap();
    let phone = login(&pool, "admin", "pw-123456").await.unwrap();
    let laptop = login(&pool, "admin", "pw-123456").await.unwrap();
    let gate = PasswordGate::new(1, Duration::from_secs(5));

    let revoked = gate
        .change_password(&pool, &user.sub, "pw-123456", "new-pass-2026", &here)
        .await
        .unwrap();
    assert_eq!(revoked, 2);
    assert!(session_user(&pool, &here).await.unwrap().is_some());
    for gone in [&phone, &laptop] {
        assert!(session_user(&pool, gone).await.unwrap().is_none());
    }
    assert!(matches!(
        login(&pool, "admin", "pw-123456").await,
        Err(AuthError::InvalidCredentials)
    ));
    assert!(login(&pool, "admin", "new-pass-2026").await.is_ok());
}

#[tokio::test]
async fn a_wrong_current_password_or_a_weak_new_one_changes_nothing() {
    let (_d, pool) = pool().await;
    let user = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let here = login(&pool, "admin", "pw-123456").await.unwrap();
    let other = login(&pool, "admin", "pw-123456").await.unwrap();
    let gate = PasswordGate::new(1, Duration::from_secs(5));

    let wrong = gate
        .change_password(&pool, &user.sub, "nope-nope", "new-pass-2026", &here)
        .await;
    assert!(matches!(wrong, Err(AuthError::WrongPassword)), "{wrong:?}");
    for (new, why) in [("short", "too short"), ("pw-123456", "unchanged")] {
        let weak = gate
            .change_password(&pool, &user.sub, "pw-123456", new, &here)
            .await;
        assert!(
            matches!(weak, Err(AuthError::WeakPassword(_))),
            "{why}: {weak:?}"
        );
    }
    assert!(login(&pool, "admin", "pw-123456").await.is_ok());
    assert!(session_user(&pool, &other).await.unwrap().is_some());
}

#[tokio::test]
async fn revoking_other_sessions_keeps_only_this_one() {
    let (_d, pool) = pool().await;
    let user = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let here = login(&pool, "admin", "pw-123456").await.unwrap();
    let other = login(&pool, "admin", "pw-123456").await.unwrap();
    let n = revoke_other_sessions(&pool, &user.sub, &here)
        .await
        .unwrap();
    assert_eq!(n, 1);
    assert!(session_user(&pool, &here).await.unwrap().is_some());
    assert!(session_user(&pool, &other).await.unwrap().is_none());
}

#[tokio::test]
async fn a_cli_reset_ends_every_session() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let a = login(&pool, "admin", "pw-123456").await.unwrap();
    assert_eq!(
        set_password(&pool, "admin", "reset-pass-1").await.unwrap(),
        1
    );
    assert!(session_user(&pool, &a).await.unwrap().is_none());
    assert!(login(&pool, "admin", "reset-pass-1").await.is_ok());
    assert!(set_password(&pool, "ghost", "reset-pass-1").await.is_err());
    assert!(set_password(&pool, "admin", "short").await.is_err());
}
