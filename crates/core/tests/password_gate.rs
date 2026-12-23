//! Password checks run at most two at a time; the rest wait their turn.

use karb_core::auth::{
    self, AuthError, PASSWORD_SLOTS, PasswordGate, create_user, issue_setup_link, session_user,
};
use karb_core::{db, ids};
use sqlx::SqlitePool;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::{JoinHandle, JoinSet};

const LONG: Duration = Duration::from_secs(60);
const SHORT: Duration = Duration::from_millis(50);

/// A site with one user; returns the user's id and generated password.
async fn site() -> (tempfile::TempDir, SqlitePool, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let secret = ids::new_id();
    let user = create_user(&pool, "admin", &secret, "admin").await.unwrap();
    (dir, pool, user.sub, secret)
}

fn sign_in(
    gate: &PasswordGate,
    pool: &SqlitePool,
    name: &str,
    secret: &str,
) -> JoinHandle<Result<String, AuthError>> {
    let (gate, pool) = (gate.clone(), pool.clone());
    let (name, secret) = (name.to_owned(), secret.to_owned());
    tokio::spawn(async move { gate.login(&pool, &name, &secret).await })
}

#[tokio::test(flavor = "multi_thread")]
async fn ten_at_once_all_get_an_answer_and_two_run_at_most() {
    let (_d, pool, _, secret) = site().await;
    assert_eq!(PASSWORD_SLOTS, 2);
    // Asking for more slots does not give more.
    let gate = PasswordGate::new(10, LONG);
    assert_eq!(gate.semaphore().available_permits(), 2);
    let mut all = JoinSet::new();
    for i in 0..10 {
        let (gate, pool) = (gate.clone(), pool.clone());
        // One right password among nine wrong ones.
        let tried = if i == 7 {
            secret.clone()
        } else {
            ids::new_id()
        };
        all.spawn(async move { (i, gate.login(&pool, "admin", &tried).await) });
    }
    let done = all.join_all().await;
    assert_eq!(done.len(), 10);
    for (i, r) in done {
        match r {
            Ok(token) if i == 7 => {
                assert!(session_user(&pool, &token).await.unwrap().is_some())
            }
            Err(AuthError::InvalidCredentials) if i != 7 => {}
            other => panic!("request {i}: {:?}", other.map(|_| "signed in")),
        }
    }
    assert_eq!(gate.peak(), 2);
}

#[tokio::test]
async fn waiting_too_long_is_busy_on_every_path() {
    let (_d, pool, user, secret) = site().await;
    let link = issue_setup_link(&pool, &user, LONG).await.unwrap();
    let gate = PasswordGate::new(2, SHORT);
    let held = gate.semaphore().acquire_many_owned(2).await.unwrap();
    let next = ids::new_id();

    let login = gate.login(&pool, "admin", &secret).await;
    assert!(matches!(login, Err(AuthError::Busy)));
    let check = gate.check_password(&pool, &user, &secret).await;
    assert!(matches!(check, Err(AuthError::Busy)));
    let change = gate
        .change_password(&pool, &user, &secret, &next, "kept")
        .await;
    assert!(matches!(change, Err(AuthError::Busy)));
    let add = gate.create_user(&pool, "second", &next, "admin").await;
    assert!(matches!(add, Err(AuthError::Busy)));
    let setup = gate
        .redeem_setup_link_and_sign_in(&pool, &link, &next)
        .await;
    assert!(matches!(setup, Err(AuthError::Busy)));

    // Nothing was written, and the link still works.
    drop(held);
    assert!(gate.login(&pool, "admin", &secret).await.is_ok());
    let (name, token) = gate
        .redeem_setup_link_and_sign_in(&pool, &link, &next)
        .await
        .unwrap();
    assert_eq!(name, "admin");
    assert!(session_user(&pool, &token).await.unwrap().is_some());
    assert!(gate.login(&pool, "admin", &next).await.is_ok());
}

#[tokio::test]
async fn an_unknown_account_behaves_like_a_known_one() {
    let (_d, pool, _, _) = site().await;
    let gate = PasswordGate::new(1, SHORT);
    let held = gate.semaphore().acquire_owned().await.unwrap();
    for name in ["admin", "nobody"] {
        let r = gate.login(&pool, name, &ids::new_id()).await;
        assert!(matches!(r, Err(AuthError::Busy)), "{name}");
    }
    let r = gate
        .check_password(&pool, "no-such-id", &ids::new_id())
        .await;
    assert!(matches!(r, Err(AuthError::Busy)));
    drop(held);
    for name in ["admin", "nobody"] {
        let r = gate.login(&pool, name, &ids::new_id()).await;
        assert!(matches!(r, Err(AuthError::InvalidCredentials)), "{name}");
    }
    let r = gate
        .check_password(&pool, "no-such-id", &ids::new_id())
        .await;
    assert!(!r.unwrap());
}

#[tokio::test]
async fn waiters_are_served_in_arrival_order() {
    let (_d, pool, _, _) = site().await;
    let gate = PasswordGate::new(1, LONG);
    let held = gate.semaphore().acquire_owned().await.unwrap();
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut waiting = Vec::new();
    for i in 0..4 {
        let (gate, pool, order) = (gate.clone(), pool.clone(), order.clone());
        waiting.push(tokio::spawn(async move {
            let _ = gate.login(&pool, "admin", &ids::new_id()).await;
            order.lock().unwrap().push(i);
        }));
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    drop(held);
    for w in waiting {
        w.await.unwrap();
    }
    assert_eq!(*order.lock().unwrap(), [0, 1, 2, 3]);
}

#[tokio::test]
async fn a_request_that_gives_up_leaves_the_queue() {
    let (_d, pool, _, secret) = site().await;
    let gate = PasswordGate::new(1, LONG);
    let held = gate.semaphore().acquire_owned().await.unwrap();
    let gone = sign_in(&gate, &pool, "admin", &secret);
    tokio::time::sleep(Duration::from_millis(100)).await;
    gone.abort();
    assert!(gone.await.unwrap_err().is_cancelled());
    drop(held);
    assert_eq!(gate.semaphore().available_permits(), 1);
    assert!(gate.login(&pool, "admin", &secret).await.is_ok());
}

#[tokio::test]
async fn a_cancelled_request_keeps_its_slot_until_the_hash_ends() {
    let (_d, pool, _, secret) = site().await;
    let gate = PasswordGate::new(1, LONG);
    let slots = gate.semaphore();
    let running = sign_in(&gate, &pool, "admin", &secret);
    // `peak` rises on the blocking thread, as the hash starts.
    while gate.peak() == 0 {
        tokio::task::yield_now().await;
    }
    running.abort();
    assert!(running.await.unwrap_err().is_cancelled());
    assert_eq!(slots.available_permits(), 0, "the hash is still running");
    let _turn = tokio::time::timeout(LONG, slots.acquire())
        .await
        .expect("the slot comes back")
        .unwrap();
}

fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("tests") && !path.ends_with("target") {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Product code shares one set of slots: a private gate would sit beside it.
#[test]
fn only_tests_make_a_private_gate() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(".."),
        &mut files,
    );
    assert!(files.len() > 50);
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("PasswordGate::new("), "{}", file.display());
    }
    assert!(Arc::ptr_eq(
        &auth::PasswordGate::standard().semaphore(),
        &auth::PasswordGate::standard().semaphore()
    ));
}
