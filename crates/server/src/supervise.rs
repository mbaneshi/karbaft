//! H0-5: background tasks that come back after a panic.
//!
//! A bare `tokio::spawn` that panics ends silently: queued notifications
//! stop while the site still looks healthy. [`supervise`] restarts a named
//! task after a growing delay and logs each panic at error level. A task
//! that returns is done and is not restarted.

use std::future::Future;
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

/// Runs `make()` as task `name`, restarting it after each panic.
pub fn supervise<F, Fut>(name: &'static str, make: F) -> JoinHandle<()>
where
    F: Fn() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + Send + 'static,
{
    supervise_with(name, Backoff::DEFAULT, make)
}

/// [`supervise`] with an explicit backoff (tests use short ones).
pub fn supervise_with<F, Fut>(name: &'static str, backoff: Backoff, make: F) -> JoinHandle<()>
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
        let handle = supervise_with("flaky", FAST, move || {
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
        supervise_with("once", FAST, move || {
            let r = r.clone();
            async move {
                r.fetch_add(1, Ordering::SeqCst);
            }
        })
        .await
        .unwrap();
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn the_wait_doubles_and_is_capped() {
        let starts = Arc::new(std::sync::Mutex::new(Vec::new()));
        let s = starts.clone();
        let t0 = Instant::now();
        let handle = supervise_with("always", FAST, move || {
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
