//! #608: a first-come-first-served queue in front of SQLite's write lock.
//! SQLite's own wait for the lock has no order, so under a burst a few writers
//! waited the whole `busy_timeout` and failed with "locked". `db::begin_write`
//! takes a turn (FIFO, per database file) before it takes a pool connection and
//! asks for the lock; the turn is given back when the transaction ends.

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

async fn site() -> (tempfile::TempDir, SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn writers_are_served_in_the_order_they_arrived() {
    let (_d, pool) = site().await;
    let first = db::begin_write(&pool).await.unwrap();
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut tasks = Vec::new();
    for i in 0..6usize {
        let (pool, order) = (pool.clone(), order.clone());
        tasks.push(tokio::spawn(async move {
            let tx = db::begin_write(&pool).await.unwrap();
            order.lock().unwrap().push(i);
            tx.commit().await.unwrap();
        }));
        // Arrival order is fixed by the pause, not by the scheduler.
        tokio::time::sleep(ms(40)).await;
    }
    first.commit().await.unwrap();
    for t in tasks {
        t.await.unwrap();
    }
    assert_eq!(*order.lock().unwrap(), vec![0, 1, 2, 3, 4, 5]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_waiting_writer_holds_no_pool_connection() {
    // The pool holds 8 connections. Twenty writers wait behind one: if each
    // took a connection first (as `begin_with` does), readers would stop.
    let (_d, pool) = site().await;
    let first = db::begin_write(&pool).await.unwrap();
    let mut waiters = Vec::new();
    for _ in 0..20 {
        let pool = pool.clone();
        waiters.push(tokio::spawn(async move {
            db::begin_write(&pool)
                .await
                .unwrap()
                .commit()
                .await
                .unwrap();
        }));
    }
    tokio::time::sleep(ms(150)).await;
    let read = tokio::time::timeout(Duration::from_secs(2), async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&pool)
            .await
    })
    .await
    .expect("a reader got a connection while twenty writers waited");
    read.unwrap();
    first.commit().await.unwrap();
    for w in waiters {
        w.await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_turn_is_given_back_on_commit_and_on_drop() {
    let (_d, pool) = site().await;
    let a = db::begin_write(&pool).await.unwrap();
    a.commit().await.unwrap();
    let b = db::begin_write(&pool).await.unwrap();
    drop(b); // rolled back
    let started = Instant::now();
    db::begin_write(&pool)
        .await
        .unwrap()
        .commit()
        .await
        .unwrap();
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_wait_has_a_limit_and_ends_in_busy() {
    let (_d, pool) = site().await;
    db::tune_write_queue(&pool, ms(200), false);
    let holder = db::begin_write(&pool).await.unwrap();
    let p = pool.clone();
    let started = Instant::now();
    let err = tokio::spawn(async move { db::begin_write(&p).await.err() })
        .await
        .unwrap()
        .expect("the second writer is refused");
    assert!(matches!(err, CommandError::Busy), "{err:?}");
    assert_eq!(err.code(), "server.busy");
    assert!(started.elapsed() < Duration::from_secs(2));
    // The holder was not disturbed.
    holder.commit().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_write_in_the_same_task_is_found() {
    // Strict (tests): a panic naming the fault, at once.
    let (_d, pool) = site().await;
    db::tune_write_queue(&pool, Duration::from_secs(30), true);
    let p = pool.clone();
    let started = Instant::now();
    let joined = tokio::spawn(async move {
        let _outer = db::begin_write(&p).await.unwrap();
        let _inner = db::begin_write(&p).await;
    })
    .await;
    assert!(joined.unwrap_err().is_panic());
    assert!(started.elapsed() < Duration::from_secs(5), "found at once");

    // Not strict (the running program): it waits for itself, and the wait
    // limit ends it with Busy instead of 5 s of "locked".
    let (_d2, pool) = site().await;
    db::tune_write_queue(&pool, ms(200), false);
    let p = pool.clone();
    let inner = tokio::spawn(async move {
        let _outer = db::begin_write(&p).await.unwrap();
        db::begin_write(&p).await.err()
    })
    .await
    .unwrap();
    assert!(matches!(inner, Some(CommandError::Busy)), "{inner:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_writes_joined_in_one_task_just_take_turns_when_not_strict() {
    // `join!` runs both in one task, so they share a task id without one
    // holding the other. The running program only logs a repeated id and lets
    // the wait decide: the second waits for the first and both succeed.
    let (_d, pool) = site().await;
    db::tune_write_queue(&pool, Duration::from_secs(10), false);
    let p = pool.clone();
    tokio::spawn(async move {
        let one = async {
            let tx = db::begin_write(&p).await.unwrap();
            tokio::time::sleep(ms(50)).await;
            tx.commit().await.unwrap();
        };
        let two = async {
            tokio::time::sleep(ms(10)).await;
            db::begin_write(&p).await.unwrap().commit().await.unwrap();
        };
        tokio::join!(one, two);
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_task_that_holds_a_connection_and_waits_for_a_turn_is_ended_by_the_limit() {
    // The reverse case: Y holds the pool's only spare connection and asks for
    // a turn; X holds the turn and now needs a connection. Nobody can move
    // until the wait limit ends Y's wait; then X gets Y's connection back.
    let dir = tempfile::tempdir().unwrap();
    drop(db::open(dir.path()).await.unwrap());
    let options = SqliteConnectOptions::new().filename(dir.path().join(db::DB_FILE));
    let pool = SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(options)
        .await
        .unwrap();
    db::tune_write_queue(&pool, ms(300), false);
    let x = db::begin_write(&pool).await.unwrap(); // the turn and one connection
    let y_pool = pool.clone();
    let y = tokio::spawn(async move {
        let _spare = y_pool.acquire().await.unwrap(); // the other connection
        db::begin_write(&y_pool).await.err()
    });
    tokio::time::sleep(ms(100)).await;
    let started = Instant::now();
    let got = tokio::time::timeout(Duration::from_secs(5), pool.acquire())
        .await
        .expect("X was freed by Y's wait limit");
    got.unwrap();
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(matches!(y.await.unwrap(), Some(CommandError::Busy)));
    x.commit().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_database_file_has_its_own_queue() {
    let (_a, pool_a) = site().await;
    let (_b, pool_b) = site().await;
    let _held = db::begin_write(&pool_a).await.unwrap();
    let started = Instant::now();
    db::begin_write(&pool_b)
        .await
        .unwrap()
        .commit()
        .await
        .unwrap();
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_memory_database_has_a_queue_of_its_own() {
    // `sqlite::memory:` gets a generated name per pool: two such pools are two
    // databases (no wait for each other), and one pool's writers queue.
    let one = SqlitePoolOptions::new()
        .max_connections(4)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let two = SqlitePoolOptions::new()
        .max_connections(4)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    db::tune_write_queue(&one, ms(200), false);
    let held = db::begin_write(&one).await.unwrap();
    // The other pool is not held up by it.
    tokio::time::timeout(Duration::from_secs(2), db::begin_write(&two))
        .await
        .expect("no queue shared between memory databases")
        .unwrap();
    // The same pool queues: a second writer is ended by the limit.
    let err = db::begin_write(&one).await.err();
    assert!(matches!(err, Some(CommandError::Busy)), "{err:?}");
    held.commit().await.unwrap();
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_generated_commands_write_through_the_queue() {
    let (_d, pool) = site().await;
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let def = Arc::new(EntityDef::of::<Note>("test"));
    let store = EntityStore::new(pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store.clone()) {
        commands.register_erased(c);
    }
    let admin = Ctx::system(admin);
    db::tune_write_queue(&pool, ms(200), false);

    // Someone holds the turn: a command that writes is refused with Busy
    // after the limit, not left to SQLite's 5 s.
    let holder = db::begin_write(&pool).await.unwrap();
    let err = commands
        .run(&admin, "note.create", json!({"data": {"title": "a"}}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Busy), "{err:?}");
    holder.commit().await.unwrap();

    commands
        .run(&admin, "note.create", json!({"data": {"title": "a"}}))
        .await
        .unwrap();
}
