//! What may change something runs to its end, though the caller hangs up half
//! way: the web server drops a request's work with its connection, wherever it
//! stands. The one place that says so, for every route of the program.

use axum::Router;
use axum::extract::Request;
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;
use std::future::Future;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::RwLock;

/// Addresses that write although they are asked with a GET: the bank sends the
/// payer's browser back with one.
const WRITES_ON_GET: [&str; 1] = ["/pay/callback"];

/// Each open write holds it to read; who gets it to write knows that none is
/// open.
static OPEN: RwLock<()> = RwLock::const_new(());

fn only_reads(req: &Request) -> bool {
    matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS)
        && !WRITES_ON_GET.contains(&req.uri().path())
}

/// A read stops with its caller; anything else is a task of its own.
pub async fn run(req: Request, next: Next) -> Response {
    if only_reads(&req) {
        return next.run(req).await;
    }
    // Before the task: a stop finds it open though it has not begun.
    let open = OPEN.read().await;
    let work = async move {
        let _open = open;
        next.run(req).await
    };
    match tokio::spawn(work).await {
        Ok(res) => res,
        Err(e) => match e.try_into_panic() {
            Ok(panic) => std::panic::resume_unwind(panic),
            // The program is stopping: there is nobody left to answer.
            Err(_) => std::future::pending().await,
        },
    }
}

/// Serves until `stop`, and then waits up to `wait` for the writes still open.
/// The server itself waits for its connections only, and a caller who hung up
/// has none.
pub async fn serve(
    listener: tokio::net::TcpListener,
    app: Router,
    wait: Duration,
    stop: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let app = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(stop)
        .await?;
    if tokio::time::timeout(wait, OPEN.write()).await.is_err() {
        tracing::warn!(?wait, "stopping with a write still open");
    }
    Ok(())
}
