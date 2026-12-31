use karb_core::auth::{
    ActorKind, AuthError, PasswordGate, User, create_user, login, logout, revoke_other_sessions,
    session_user, set_password,
};
use karb_core::db;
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

async fn user_events(pool: &sqlx::SqlitePool) -> Vec<(String, String, String, String)> {
    sqlx::query_as(
        "SELECT event, entity_id, actor_kind, coalesce(after, '') || '|' || coalesce(changed, '')
         FROM event_log WHERE entity_type = 'user' ORDER BY seq",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// K1: creating a user and changing a password are event-logged in the
/// same transaction, with no username or hash in the log (K6).
#[tokio::test]
async fn user_creation_and_password_changes_are_event_logged() {
    let (_d, pool) = pool().await;
    let u = create_user(&pool, "maryam", "pw-123456", "admin")
        .await
        .unwrap();
    let token = login(&pool, "maryam", "pw-123456").await.unwrap();
    PasswordGate::new(1, Duration::from_secs(5))
        .change_password(&pool, &u.sub, "pw-123456", "pw-654321x", &token)
        .await
        .unwrap();
    set_password(&pool, "maryam", "pw-reset-999").await.unwrap();
    let events = user_events(&pool).await;
    let names: Vec<&str> = events.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        names,
        [
            "user.created",
            "user.password_changed",
            "user.password_changed"
        ]
    );
    assert!(events.iter().all(|e| e.1 == u.sub));
    assert_eq!(events[0].2, "system");
    assert_eq!(events[1].2, "human");
    assert_eq!(events[0].3, r#"{"role":"admin"}|"#);
    let all: String = sqlx::query_scalar(
        "SELECT group_concat(coalesce(before,'') || coalesce(after,'')) FROM event_log",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!all.contains("maryam") && !all.contains("argon2"), "{all}");
    let v = karb_core::eventlog::verify(&pool).await.unwrap();
    assert_eq!((v.rows, v.first_bad_seq), (3, None));
}

/// A user whose event cannot be written is not created (one transaction).
#[tokio::test]
async fn a_failed_user_event_rolls_the_user_back() {
    let (_d, pool) = pool().await;
    sqlx::query(
        "CREATE TRIGGER fail_user_event BEFORE INSERT ON event_log
         WHEN NEW.entity_type = 'user' BEGIN SELECT RAISE(ABORT, 'injected'); END",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        create_user(&pool, "maryam", "pw-123456", "admin")
            .await
            .is_err()
    );
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let r: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_roles")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!((n, r), (0, 0));
}

#[tokio::test]
async fn a_site_checks_at_most_two_passwords_at_a_time() {
    let free = PasswordGate::standard().semaphore().available_permits();
    assert!((1..=2).contains(&free), "{free} at once, about 19 MiB each");
}

/// Half as many at once, so twice the wait of the four there were: a sign-in
/// that finds the slots taken for longer than two seconds is still answered.
#[tokio::test]
async fn a_third_check_waits_its_turn_and_is_answered() {
    let (_d, pool) = pool().await;
    create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let gate = PasswordGate::standard();
    let slots = gate.semaphore().available_permits() as u32;
    let held = gate.semaphore().acquire_many_owned(slots).await.unwrap();
    let release = async move {
        tokio::time::sleep(Duration::from_millis(2_500)).await;
        drop(held);
    };
    let (answer, ()) = tokio::join!(gate.login(&pool, "admin", "pw-123456"), release);
    assert!(answer.is_ok(), "{answer:?}");
}
