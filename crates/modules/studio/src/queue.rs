//! One place to draw in the process, in front of the in-process renderer.

use crate::{Brand, Composition, PageRenderer, RenderError, TakumiRenderer};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Why there is no picture.
#[derive(Debug)]
pub enum DrawError {
    /// The turn did not come in time, or the drawing took too long.
    Busy,
    Page(RenderError),
    Failed(Box<dyn std::error::Error + Send + Sync>),
}

/// How long a request waits for its turn to draw.
pub const DRAW_WAIT: Duration = Duration::from_secs(5);
/// How long a request waits for its own picture.
pub const DRAW_TIME: Duration = Duration::from_secs(20);

/// The queue in front of the renderer: one turn at a time, in arrival order.
pub struct DrawQueue {
    slot: Arc<Semaphore>,
    wait: Duration,
    time: Duration,
}

static QUEUE: LazyLock<DrawQueue> = LazyLock::new(|| DrawQueue::new(DRAW_WAIT, DRAW_TIME));

impl DrawQueue {
    fn new(wait: Duration, time: Duration) -> DrawQueue {
        DrawQueue {
            slot: Arc::new(Semaphore::new(1)),
            wait,
            time,
        }
    }

    /// The process's queue.
    pub fn shared() -> &'static DrawQueue {
        &QUEUE
    }

    /// The underlying semaphore, so tests can hold the turn.
    pub fn semaphore(&self) -> Arc<Semaphore> {
        self.slot.clone()
    }

    /// Runs `f` off the async threads once it is its turn, and hands the turn
    /// back with the result for work that must follow inside it. Giving up
    /// while waiting leaves the queue; the turn travels with `f`, so a caller
    /// that goes away does not free it while `f` still runs.
    async fn run<T, F>(&self, f: F) -> Result<(T, OwnedSemaphorePermit), DrawError>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        let turn = tokio::time::timeout(self.wait, self.semaphore().acquire_owned())
            .await
            .map_err(|_| DrawError::Busy)?
            .map_err(|e| DrawError::Failed(e.into()))?;
        let work = tokio::task::spawn_blocking(move || (f(), turn));
        tokio::time::timeout(self.time, work)
            .await
            .map_err(|_| DrawError::Busy)?
            .map_err(|e| DrawError::Failed(e.into()))
    }
}

/// One page as a PNG, and the turn it was drawn in.
pub async fn draw(
    composition: Arc<Composition>,
    page: u32,
    brand: Arc<Brand>,
) -> Result<(Vec<u8>, OwnedSemaphorePermit), DrawError> {
    let (png, turn) = DrawQueue::shared()
        .run(move || TakumiRenderer::shared().render_site_page(&composition, page, &brand))
        .await?;
    Ok((png.map_err(DrawError::Page)?, turn))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn queue(wait: Duration) -> Arc<DrawQueue> {
        Arc::new(DrawQueue::new(wait, Duration::from_secs(60)))
    }

    #[tokio::test]
    async fn a_caller_that_goes_away_keeps_the_turn_until_its_work_ends() {
        let q = queue(Duration::from_millis(50));
        let (started, has_started) = tokio::sync::oneshot::channel();
        let (finish, may_finish) = mpsc::channel::<()>();
        let caller = tokio::spawn({
            let q = q.clone();
            async move {
                q.run(move || {
                    started.send(()).ok();
                    may_finish.recv().ok();
                })
                .await
                .map(drop)
            }
        });
        has_started.await.unwrap();
        caller.abort();
        assert!(caller.await.unwrap_err().is_cancelled());
        // Still drawing: the next one is told to come back.
        let busy = q.run(|| ()).await.map(drop).unwrap_err();
        assert!(matches!(busy, DrawError::Busy), "{busy:?}");
        finish.send(()).unwrap();
        let turn = tokio::time::timeout(Duration::from_secs(10), q.semaphore().acquire_owned());
        assert!(turn.await.is_ok());
    }

    #[tokio::test]
    async fn waiting_callers_take_turns_in_order_and_one_that_leaves_is_skipped() {
        let q = queue(Duration::from_secs(60));
        let held = q.semaphore().acquire_owned().await.unwrap();
        let ran = Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut callers = Vec::new();
        for n in 0..4 {
            let (q, ran) = (q.clone(), ran.clone());
            callers.push(tokio::spawn(async move {
                q.run(move || ran.lock().unwrap().push(n)).await.map(drop)
            }));
            // Let it join the queue before the next one does.
            tokio::task::yield_now().await;
        }
        callers[1].abort();
        drop(held);
        for (n, c) in callers.into_iter().enumerate() {
            assert_eq!(c.await.is_ok(), n != 1);
        }
        assert_eq!(*ran.lock().unwrap(), [0, 2, 3]);
    }
}
