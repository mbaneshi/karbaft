//! A request's body has a time limit, at one place for every route.
//!
//! Only the time the server waits for the sender is counted, and the allowance
//! grows with what has arrived, so it fits a small form and a large upload
//! alike. Past it the answer is 408 and the connection is closed.

use crate::app::AppState;
use crate::problem::Problem;
use axum::{
    body::{Body, Bytes, HttpBody},
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use http_body::{Frame, SizeHint};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::time::{Instant, Sleep, sleep_until};

/// How long a body may take to arrive.
#[derive(Debug, Clone, Copy)]
pub struct BodyTime {
    /// No byte for this long ends it.
    pub idle: Duration,
    /// Allowed to every body, whatever its size.
    pub start: Duration,
    /// Beyond `start`, a body gets one second for this many bytes received.
    pub bytes_per_second: u32,
}

impl Default for BodyTime {
    /// A mobile line may go silent for some seconds and come back: 30. A form
    /// of 64 KiB has 38 seconds in all. At 8 KiB/s, far under a poor line, an
    /// upload of 10 MiB has 22 minutes.
    fn default() -> Self {
        BodyTime {
            idle: Duration::from_secs(30),
            start: Duration::from_secs(30),
            bytes_per_second: 8 * 1024,
        }
    }
}

struct Timed {
    inner: Body,
    rule: BodyTime,
    /// The time spent waiting for the sender, the server's own left out.
    waited: Duration,
    received: u64,
    wait: Option<(Instant, Pin<Box<Sleep>>)>,
    late: Arc<AtomicBool>,
}

impl HttpBody for Timed {
    type Data = Bytes;
    type Error = axum::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, axum::Error>>> {
        let this = &mut *self;
        if let Poll::Ready(frame) = Pin::new(&mut this.inner).poll_frame(cx) {
            if let Some((since, _)) = this.wait.take() {
                this.waited += since.elapsed();
            }
            if let Some(Ok(data)) = frame.as_ref().map(|f| f.as_ref().map(Frame::data_ref)) {
                this.received += data.map_or(0, Bytes::len) as u64;
            }
            return Poll::Ready(frame);
        }
        let rule = this.rule;
        let (_, wait) = this.wait.get_or_insert_with(|| {
            let earned = this.received as f64 / f64::from(rule.bytes_per_second.max(1));
            let left = (rule.start + Duration::from_secs_f64(earned)).saturating_sub(this.waited);
            let now = Instant::now();
            (now, Box::pin(sleep_until(now + left.min(rule.idle))))
        });
        if wait.as_mut().poll(cx).is_pending() {
            return Poll::Pending;
        }
        this.late.store(true, Ordering::Relaxed);
        Poll::Ready(Some(Err(axum::Error::new("the body took too long"))))
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

/// The layer. Whatever the route made of the unread body, the caller is told
/// 408.
pub async fn limit(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if req.body().is_end_stream() {
        return next.run(req).await;
    }
    let rule = *state.body_time.read().expect("not poisoned");
    let late = Arc::new(AtomicBool::new(false));
    let flag = late.clone();
    let req = req.map(|inner| {
        Body::new(Timed {
            inner,
            rule,
            waited: Duration::ZERO,
            received: 0,
            wait: None,
            late: flag,
        })
    });
    let res = next.run(req).await;
    if !late.load(Ordering::Relaxed) {
        return res;
    }
    let why = "the request took too long to arrive; try again on a better connection";
    let mut res =
        Problem::new(StatusCode::REQUEST_TIMEOUT, "request.body_timeout", why).into_response();
    res.headers_mut()
        .insert(header::CONNECTION, HeaderValue::from_static("close"));
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::poll_fn;

    /// The next piece, or whether it was too late.
    async fn next(body: &mut Timed) -> Option<bool> {
        let frame = poll_fn(|cx| Pin::new(&mut *body).poll_frame(cx)).await;
        frame.map(|f| f.is_ok())
    }

    /// A route that writes between two reads for longer than the whole
    /// allowance does not cut a sender who is there.
    #[tokio::test(start_paused = true)]
    async fn the_server_s_own_time_is_not_the_sender_s() {
        let pieces = futures_util::stream::unfold(0, |n| async move {
            tokio::time::sleep(Duration::from_secs(1)).await;
            (n < 3).then(|| (Ok::<_, std::io::Error>(Bytes::from_static(b"x")), n + 1))
        });
        let mut body = Timed {
            inner: Body::from_stream(pieces),
            rule: BodyTime {
                idle: Duration::from_secs(5),
                start: Duration::from_secs(5),
                bytes_per_second: 1024,
            },
            waited: Duration::ZERO,
            received: 0,
            wait: None,
            late: Arc::default(),
        };
        for _ in 0..3 {
            assert_eq!(next(&mut body).await, Some(true));
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
        assert_eq!(next(&mut body).await, None);
    }
}
