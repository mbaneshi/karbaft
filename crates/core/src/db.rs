//! The site's SQLite database: one file per site, WAL mode, migrations embedded.

use crate::command_error::CommandError;
use anyhow::Context;
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Sqlite, SqlitePool, Transaction};
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard};

pub const DB_FILE: &str = "karb.db";

/// The migrations this binary carries.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

/// `(applied, carried)`: successful migrations in the database and the
/// number this binary carries (H0-12).
pub async fn migration_status(pool: &SqlitePool) -> anyhow::Result<(i64, i64)> {
    let applied: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
            .fetch_one(pool)
            .await?;
    Ok((applied, MIGRATOR.iter().count() as i64))
}

/// The newest successful migration: its number and when it ran (SQLite's
/// `CURRENT_TIMESTAMP` text, UTC).
///
/// In the kernel because outside it someone would know the shape of the
/// database's version table and give a wrong answer when it changes.
pub async fn last_migration(pool: &SqlitePool) -> sqlx::Result<Option<(i64, String)>> {
    sqlx::query_as(
        "SELECT version, installed_on FROM _sqlx_migrations \
         WHERE success = 1 ORDER BY version DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await
}

/// Opens an existing site database read-only: no migrations, no create.
/// For inspection commands (`karb status`, #58).
pub async fn open_read_only(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    let file = data_dir.join(DB_FILE);
    anyhow::ensure!(file.exists(), "no database at {}", file.display());
    let options = SqliteConnectOptions::new()
        .filename(file)
        .read_only(true)
        .busy_timeout(Duration::from_secs(2))
        .pragma("temp_store", "MEMORY");
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .context("opening database read-only")
}

pub async fn open(data_dir: &Path) -> anyhow::Result<SqlitePool> {
    std::fs::create_dir_all(data_dir)
        .with_context(|| format!("creating data dir {}", data_dir.display()))?;
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join(DB_FILE))
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5))
        .foreign_keys(true)
        // the scratch image has no /tmp
        .pragma("temp_store", "MEMORY")
        // H0-4: deleted content is overwritten with zeros, so a purged
        // person's values do not linger in free pages (best effort, O3).
        .pragma("secure_delete", "ON");
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .context("opening database")?;
    MIGRATOR.run(&pool).await.context("running migrations")?;
    Ok(pool)
}

// The write queue (#608). SQLite lets one writer in at a time, and its own wait
// for the lock has no order (it retries with sleeps), so under a burst a few
// writers waited the whole `busy_timeout` and failed with "locked". Writers
// that go through `begin_write` first take a turn here, first come first
// served, and only then a pool connection and the lock. Measured on the
// booking path (`crates/modules/appointments/tests/load_608.rs`): no more
// "locked" at 8 writers, p99 15 to 33 ms instead of 3 to 450 ms, about the
// same number of writes.

/// How long a writer waits for its turn before it is told `server.busy`.
pub const TURN_WAIT: Duration = Duration::from_secs(5);
/// A turn held longer than this is logged with the holder's task.
const LONG_TURN: Duration = Duration::from_secs(1);

struct Queue {
    turn: Arc<TurnLock<()>>,
    state: Mutex<QueueState>,
}

struct QueueState {
    holder: Option<tokio::task::Id>,
    wait: Duration,
    strict: bool,
}

static QUEUES: OnceLock<Mutex<HashMap<PathBuf, Arc<Queue>>>> = OnceLock::new();

/// The queue of the database file behind `pool`. A `sqlite::memory:` pool has
/// a generated name of its own (`file:sqlx-in-memory-<n>`, shared by its
/// connections), so it gets a queue of its own like any file. None only for
/// options built by hand with the plain `:memory:` name, where every
/// connection is a separate database and there is nothing to queue.
fn queue_of(pool: &SqlitePool) -> Option<Arc<Queue>> {
    let options = pool.connect_options();
    let file = options.get_filename();
    if file.as_os_str().is_empty() || file == Path::new(":memory:") {
        return None;
    }
    let key = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let mut map = QUEUES.get_or_init(Default::default).lock().expect("queues");
    let queue = map.entry(key).or_insert_with(|| {
        Arc::new(Queue {
            turn: Arc::new(TurnLock::new(())),
            state: Mutex::new(QueueState {
                holder: None,
                wait: TURN_WAIT,
                strict: false,
            }),
        })
    });
    Some(queue.clone())
}

/// For tests and tools: how long a writer waits for its turn on this
/// database, and whether a write begun by the task that already holds the
/// turn panics (`strict`, the test sites) or is only logged and left to the
/// wait limit (the running program).
pub fn tune_write_queue(pool: &SqlitePool, wait: Duration, strict: bool) {
    if let Some(queue) = queue_of(pool) {
        let mut state = queue.state.lock().expect("queue state");
        state.wait = wait;
        state.strict = strict;
    }
}

/// A turn at the write lock. Given back when dropped.
struct Turn {
    queue: Arc<Queue>,
    since: Instant,
    _guard: OwnedMutexGuard<()>,
}

impl Drop for Turn {
    fn drop(&mut self) {
        let held = self.since.elapsed();
        let mut state = self.queue.state.lock().expect("queue state");
        if held > LONG_TURN {
            tracing::warn!(
                held_ms = held.as_millis() as u64,
                task = ?state.holder,
                "a write held the database turn for more than a second"
            );
        }
        state.holder = None;
    }
}

impl Queue {
    async fn take(self: &Arc<Self>) -> Result<Turn, CommandError> {
        let me = tokio::task::try_id();
        let (wait, strict, holder) = {
            let state = self.state.lock().expect("queue state");
            (state.wait, state.strict, state.holder)
        };
        // The same task asking while it holds the turn waits for itself. An
        // id is None in a test's main future and equal for two writes joined
        // in one task, so this is a hint, not proof: tests stop on it, the
        // program logs it and lets the wait limit decide.
        if me.is_some() && me == holder {
            if strict {
                panic!(
                    "a write began in task {me:?}, which already holds the write turn: a nested write waits for itself"
                );
            }
            tracing::warn!(task = ?me, "a write began in the task that already holds the write turn");
        }
        match tokio::time::timeout(wait, self.turn.clone().lock_owned()).await {
            Ok(guard) => {
                self.state.lock().expect("queue state").holder = me;
                Ok(Turn {
                    queue: self.clone(),
                    since: Instant::now(),
                    _guard: guard,
                })
            }
            Err(_) => {
                // Read again: after the wait it may be another task.
                let holder_now = self.state.lock().expect("queue state").holder;
                tracing::warn!(
                    holder = ?holder_now,
                    waited_ms = wait.as_millis() as u64,
                    "no turn at the database write lock in time: answering busy"
                );
                Err(CommandError::Busy)
            }
        }
    }
}

/// A write transaction (`BEGIN IMMEDIATE`) that holds its turn in the write
/// queue until it commits or drops. `&mut *tx` is its connection, as with the
/// `Transaction` it wraps.
pub struct WriteTx {
    tx: Transaction<'static, Sqlite>,
    /// None for a memory database. Dropped with the transaction: a rolled
    /// back transaction frees SQLite's lock when its connection is next used,
    /// so after a drop (not a commit) the next writer may still wait briefly
    /// on SQLite itself.
    turn: Option<Turn>,
}

impl WriteTx {
    pub async fn commit(self) -> Result<(), sqlx::Error> {
        let WriteTx { tx, turn } = self;
        let out = tx.commit().await;
        drop(turn); // after the lock is released
        out
    }

    pub async fn rollback(self) -> Result<(), sqlx::Error> {
        let WriteTx { tx, turn } = self;
        let out = tx.rollback().await;
        drop(turn);
        out
    }
}

impl Deref for WriteTx {
    type Target = SqliteConnection;
    fn deref(&self) -> &Self::Target {
        &self.tx
    }
}

impl DerefMut for WriteTx {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tx
    }
}

/// [`begin_write`] for code whose errors are `sqlx::Error` (most of the places
/// that begin a write: they already map that error). A wait over the limit
/// is `sqlx::Error::PoolTimedOut`, the same kind of "timed out waiting" the
/// pool itself reports; the command layer's own writes get
/// [`CommandError::Busy`] from [`begin_write`].
pub async fn begin_write_in(pool: &SqlitePool) -> Result<WriteTx, sqlx::Error> {
    let turn = match queue_of(pool) {
        Some(queue) => Some(queue.take().await.map_err(|_| sqlx::Error::PoolTimedOut)?),
        None => None,
    };
    let tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    Ok(WriteTx { tx, turn })
}

/// Begins a write: the turn first (no pool connection is held while waiting,
/// so readers keep theirs), then a connection and `BEGIN IMMEDIATE`. Waits
/// at most the queue's wait limit for the turn and then answers
/// [`CommandError::Busy`]. The worst case for a caller is that wait plus
/// SQLite's own `busy_timeout` against a writer outside this program
/// (`karb-ctl`, a backup).
pub async fn begin_write(pool: &SqlitePool) -> Result<WriteTx, CommandError> {
    let turn = match queue_of(pool) {
        Some(queue) => Some(queue.take().await?),
        None => None,
    };
    let tx = pool
        .begin_with("BEGIN IMMEDIATE")
        .await
        .map_err(anyhow::Error::from)?;
    Ok(WriteTx { tx, turn })
}
