//! What may change something runs to its end, though the caller hangs up half
//! way: the web server drops a request's work with its connection, wherever it
//! stands. The one place that says so, for every route of the program.

use axum::extract::Request;
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;

/// Addresses that write although they are asked with a GET: the bank sends the
/// payer's browser back with one.
const WRITES_ON_GET: [&str; 1] = ["/pay/callback"];

fn only_reads(req: &Request) -> bool {
    matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS)
        && !WRITES_ON_GET.contains(&req.uri().path())
}

/// A read stops with its caller; anything else is a task of its own.
pub async fn run(req: Request, next: Next) -> Response {
    if only_reads(&req) {
        return next.run(req).await;
    }
    match tokio::spawn(next.run(req)).await {
        Ok(res) => res,
        Err(e) => match e.try_into_panic() {
            Ok(panic) => std::panic::resume_unwind(panic),
            // The program is stopping: there is nobody left to answer.
            Err(_) => std::future::pending().await,
        },
    }
}
