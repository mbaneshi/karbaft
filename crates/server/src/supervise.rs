//! H0-5: background tasks that come back after a panic.
//!
//! A bare `tokio::spawn` that panics ends silently: queued notifications
//! stop while the site still looks healthy. [`supervise`] restarts a named
//! task after a growing delay and logs each panic at error level. A task
//! that returns is done and is not restarted.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::JoinHandle;
use tokio::time::Instant;

/// How long to wait before restarting a panicked task.
#[derive(Debug, Clone, Copy)]
pub struct Backoff {
    /// The first wait; it doubles after each panic.
    pub first: Duration,
    /// The longest wait.
    pub max: Duration,
    /// A run at least this long counts as healthy and resets the wait.
    pub healthy_after: Duration,
}

impl Backoff {
    pub const DEFAULT: Backoff = Backoff {
        first: Duration::from_secs(1),
        max: Duration::from_secs(60),
        healthy_after: Duration::from_secs(60),
    };
}

/// Panics this many times within [`CRASH_LOOP_WINDOW`] is a crash loop.
pub const CRASH_LOOP_PANICS: usize = 3;
pub const CRASH_LOOP_WINDOW: Duration = Duration::from_secs(10 * 60);

/// Recent panics per supervised task, for `/readyz` (#58), and the names
/// of the tasks started on it. In memory only: one board per running site.
#[derive(Debug, Default)]
pub struct TaskBoard {
    panics: Mutex<HashMap<&'static str, Vec<std::time::Instant>>>,
    started: Mutex<Vec<&'static str>>,
}

impl TaskBoard {
    /// Records that task `name` was started on this board.
    pub fn record_started(&self, name: &'static str) {
        let mut started = self.started.lock().expect("task board lock");
        if !started.contains(&name) {
            started.push(name);
        }
    }

    /// Whether a task named `name` was started on this board.
    pub fn is_started(&self, name: &str) -> bool {
        self.started
            .lock()
            .expect("task board lock")
            .contains(&name)
    }

    /// Records a panic of task `name` now.
    pub fn record_panic(&self, name: &'static str) {
        let now = std::time::Instant::now();
        let mut panics = self.panics.lock().expect("task board lock");
        let list = panics.entry(name).or_default();
        list.retain(|t| now.duration_since(*t) < CRASH_LOOP_WINDOW);
        list.push(now);
    }

    /// Whether `name` panicked [`CRASH_LOOP_PANICS`] times or more within
    /// the last [`CRASH_LOOP_WINDOW`].
    pub fn crash_looping(&self, name: &str) -> bool {
        let now = std::time::Instant::now();
        self.panics
            .lock()
            .expect("task board lock")
            .get(name)
            .is_some_and(|list| {
                list.iter()
                    .filter(|t| now.duration_since(**t) < CRASH_LOOP_WINDOW)
                    .count()
                    >= CRASH_LOOP_PANICS
            })
    }
}

/// Runs `make()` as task `name`, restarting it after each panic.
pub fn supervise<F, Fut>(name: &'static str, make: F) -> JoinHandle<()>
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    supervise_with(name, Backoff::DEFAULT, None, make)
}

/// [`supervise`] that also records each panic on `board`.
pub fn supervise_on<F, Fut>(board: &Arc<TaskBoard>, name: &'static str, make: F) -> JoinHandle<()>
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    board.record_started(name);
    supervise_with(name, Backoff::DEFAULT, Some(board.clone()), make)
}

/// [`supervise`] with an explicit backoff (tests use short ones) and an
/// optional board to record panics on.
pub fn supervise_with<F, Fut>(
    name: &'static str,
    backoff: Backoff,
    board: Option<Arc<TaskBoard>>,
    make: F,
) -> JoinHandle<()>
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    tokio::spawn(async move {
        let mut wait = backoff.first;
        loop {
            let started = Instant::now();
            match tokio::spawn(make()).await {
                Ok(()) => {
                    tracing::info!(task = name, "background task ended");
                    return;
                }
                Err(e) if e.is_panic() => {
                    if let Some(board) = &board {
                        board.record_panic(name);
                    }
                    if started.elapsed() >= backoff.healthy_after {
                        wait = backoff.first;
                    }
                    tracing::error!(
                        task = name,
                        restart_in_ms = wait.as_millis() as u64,
                        "background task panicked; restarting"
                    );
                    tokio::time::sleep(wait).await;
                    wait = (wait * 2).min(backoff.max);
                }
                // Cancelled: the runtime is shutting down.
                Err(_) => return,
            }
        }
    })
}

/// Looking at scheduled jobs and stopping one.
pub(crate) fn register_job_commands(
    commands: &mut karb_core::command::Commands,
    pool: &sqlx::SqlitePool,
) {
    commands.register(karb_core::jobs::Pause::new(pool.clone()));
    commands.register(karb_core::jobs::List::new(pool.clone()));
    commands.register(karb_core::jobs::Stop::new(pool.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const FAST: Backoff = Backoff {
        first: Duration::from_millis(10),
        max: Duration::from_millis(40),
        healthy_after: Duration::from_secs(60),
    };

    #[tokio::test]
    async fn a_panicking_task_is_restarted_until_it_finishes() {
        let runs = Arc::new(AtomicUsize::new(0));
        let r = runs.clone();
        let handle = supervise_with("flaky", FAST, None, move || {
            let r = r.clone();
            async move {
                if r.fetch_add(1, Ordering::SeqCst) < 3 {
                    panic!("forced");
                }
            }
        });
        tokio::time::timeout(Duration::from_secs(5), handle)
            .await
            .expect("supervisor finishes")
            .unwrap();
        assert_eq!(runs.load(Ordering::SeqCst), 4);
    }

    #[tokio::test]
    async fn a_task_that_returns_is_not_restarted() {
        let runs = Arc::new(AtomicUsize::new(0));
        let r = runs.clone();
        supervise_with("once", FAST, None, move || {
            let r = r.clone();
            async move {
                r.fetch_add(1, Ordering::SeqCst);
            }
        })
        .await
        .unwrap();
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn panics_are_recorded_and_three_make_a_crash_loop() {
        let board = Arc::new(TaskBoard::default());
        let runs = Arc::new(AtomicUsize::new(0));
        let r = runs.clone();
        supervise_with("flaky", FAST, Some(board.clone()), move || {
            let r = r.clone();
            async move {
                if r.fetch_add(1, Ordering::SeqCst) < 2 {
                    panic!("forced");
                }
            }
        })
        .await
        .unwrap();
        assert!(!board.crash_looping("flaky"), "two panics are not a loop");
        board.record_panic("flaky");
        assert!(board.crash_looping("flaky"));
        assert!(!board.crash_looping("other"));
    }

    #[tokio::test(start_paused = true)]
    async fn the_wait_doubles_and_is_capped() {
        let starts = Arc::new(std::sync::Mutex::new(Vec::new()));
        let s = starts.clone();
        let t0 = Instant::now();
        let handle = supervise_with("always", FAST, None, move || {
            let s = s.clone();
            async move {
                let mut s = s.lock().unwrap();
                s.push(t0.elapsed());
                if s.len() < 6 {
                    drop(s);
                    panic!("forced");
                }
            }
        });
        handle.await.unwrap();
        let starts = starts.lock().unwrap();
        let gaps: Vec<u128> = starts
            .windows(2)
            .map(|w| (w[1] - w[0]).as_millis())
            .collect();
        assert_eq!(gaps, [10, 20, 40, 40, 40]);
    }
}
