//! A stop waits for a write whose caller has hung up: no connection is left to
//! wait for, only the work.

use axum::Router;
use axum::routing::{get, post};
use karb_server::to_the_end;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::io::AsyncWriteExt;
use tokio::sync::{Notify, oneshot};

/// Asks `method /slow`, hangs up once the work has begun, stops the server,
/// and says whether the work was done when the stop returned, and how long it
/// took.
async fn stopped(method: &str, work: Duration, wait: Duration) -> (bool, Duration) {
    let (began, done) = (Arc::new(Notify::new()), Arc::new(AtomicBool::new(false)));
    let slow = {
        let (began, done) = (began.clone(), done.clone());
        move || async move {
            began.notify_one();
            tokio::time::sleep(work).await;
            done.store(true, Ordering::SeqCst);
        }
    };
    let app = Router::new()
        .route("/slow", get(slow.clone()).merge(post(slow)))
        .layer(axum::middleware::from_fn(to_the_end::run));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let to = listener.local_addr().unwrap();
    let (stop, stopping) = oneshot::channel::<()>();
    let server = tokio::spawn(to_the_end::serve(listener, app, wait, async {
        stopping.await.ok();
    }));
    let mut caller = tokio::net::TcpStream::connect(to).await.unwrap();
    let ask = format!("{method} /slow HTTP/1.1\r\nhost: x\r\ncontent-length: 0\r\n\r\n");
    caller.write_all(ask.as_bytes()).await.unwrap();
    began.notified().await;
    drop(caller);
    // The server has to notice it.
    tokio::time::sleep(Duration::from_millis(100)).await;
    let from = Instant::now();
    stop.send(()).unwrap();
    server.await.unwrap().unwrap();
    (done.load(Ordering::SeqCst), from.elapsed())
}

/// One test, one after the other: what is open is counted for the program.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_waits_for_an_open_write_and_not_for_ever() {
    let (short, long) = (Duration::from_millis(700), Duration::from_secs(20));
    // A read whose caller has gone is gone too: nothing to wait for.
    let (done, took) = stopped("GET", long, long).await;
    assert!(!done && took < Duration::from_secs(5), "{took:?}");

    let (done, took) = stopped("POST", short, long).await;
    assert!(done, "the stop cut a write off");
    assert!(took < Duration::from_secs(5), "waited on: {took:?}");

    let (done, took) = stopped("POST", long, Duration::from_millis(300)).await;
    assert!(!done && took < Duration::from_secs(5), "{took:?}");
}
