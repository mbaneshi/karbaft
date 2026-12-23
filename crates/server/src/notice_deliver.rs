//! The call of a signed notice (module mcp).
//!
//! **Guarantees.** A notice goes over `https` only, to a public address: the
//! name is looked up at every delivery, every address it gives must be
//! public, the connection is made to those addresses and no other, and no
//! redirect is followed. The body is the event's name and ids, signed with
//! the address's secret.
//!
//! `X-Karb-Signature: sha256=<hex>` is the HMAC-SHA256, under the secret, of
//! `<X-Karb-Timestamp>.<body>`.

use crate::app::AppState;
use crate::supervise::supervise_on;
use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::auth::Actor;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use serde_json::{Value, json};
use sha2::Sha256;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

/// One signed call, ready to make.
#[derive(Debug, Clone)]
pub struct Notice {
    pub url: String,
    pub body: String,
    pub headers: Vec<(&'static str, String)>,
}

/// Makes the call and says whether the address took it.
#[async_trait]
pub trait Sender: Send + Sync {
    async fn send(&self, notice: &Notice) -> bool;
}

/// Whether `ip` is an address on the public internet.
pub fn is_public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => {
            let [a, b, c, _] = v4.octets();
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_documentation()
                || a == 0
                || a >= 240
                // Shared address space, benchmarking and protocol blocks.
                || (a == 100 && (b & 0xc0) == 64)
                || (a == 198 && (b & 0xfe) == 18)
                || (a == 192 && b == 0 && c == 0))
        }
        IpAddr::V6(v6) => {
            let first = v6.segments()[0];
            // Global unicast only, without the ranges that carry an IPv4
            // address inside them or are for documentation.
            (first & 0xe000) == 0x2000
                && first != 0x2002
                && !(first == 0x2001 && matches!(v6.segments()[1], 0 | 0x0db8))
        }
    }
}

/// The real call.
pub struct Https;

impl Https {
    /// The host of an `https` address and the public addresses it leads to.
    async fn target(url: &str) -> Option<(String, Vec<SocketAddr>)> {
        let url = url::Url::parse(url).ok()?;
        if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        let port = url.port_or_known_default()?;
        let host = url.host_str()?.to_owned();
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        let found: Vec<SocketAddr> = tokio::net::lookup_host((bare, port)).await.ok()?.collect();
        let all_public = !found.is_empty() && found.iter().all(|a| is_public(a.ip()));
        all_public.then_some((host, found))
    }
}

#[async_trait]
impl Sender for Https {
    async fn send(&self, notice: &Notice) -> bool {
        let Some((host, addrs)) = Https::target(&notice.url).await else {
            return false;
        };
        let client = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addrs)
            .timeout(Duration::from_secs(10))
            .build();
        let Ok(client) = client else {
            return false;
        };
        let mut request = client.post(&notice.url).body(notice.body.clone());
        for (name, value) in &notice.headers {
            request = request.header(*name, value);
        }
        // Only the status is read; the answer's body is not.
        request.send().await.is_ok_and(|r| r.status().is_success())
    }
}

fn signed(next: &Value, timestamp: i64) -> Option<Notice> {
    let body = json!({
        "delivery_id": next["id"],
        "event": next["event"],
        "id": next["record_id"],
        "at": next["at"],
    })
    .to_string();
    let mut mac =
        <Hmac<Sha256> as KeyInit>::new_from_slice(next["secret"].as_str()?.as_bytes()).ok()?;
    mac.update(format!("{timestamp}.{body}").as_bytes());
    let signature: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Some(Notice {
        url: next["url"].as_str()?.to_owned(),
        headers: vec![
            ("content-type", "application/json".to_owned()),
            ("x-karb-event", next["event"].as_str()?.to_owned()),
            ("x-karb-delivery", next["id"].as_str()?.to_owned()),
            ("x-karb-timestamp", timestamp.to_string()),
            ("x-karb-signature", format!("sha256={signature}")),
        ],
        body,
    })
}

/// Takes one due delivery and makes it; whether there was one.
pub async fn deliver_once(state: &AppState, sender: &dyn Sender) -> Result<bool, CommandError> {
    if !state.modules.is_enabled("mcp") {
        return Ok(false);
    }
    // Looked at first, so an idle site writes nothing.
    let due: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM mcp_delivery WHERE state = 'queued' AND next_at <= ? LIMIT 1",
    )
    .bind(karb_core::clock::to_db(state.clock.now()))
    .fetch_optional(&state.pool)
    .await
    .map_err(|e| CommandError::Other(e.into()))?;
    if due.is_none() {
        return Ok(false);
    }
    let ctx = Ctx {
        lang: None,
        actor: Actor::job(&["mcp:system"]),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let out = state
        .commands
        .run(&ctx, "mcp.notice.claim", json!({}))
        .await?;
    let next = &out["next"];
    let Some(id) = next["id"].as_str() else {
        return Ok(false);
    };
    let taken = match signed(next, state.clock.now().timestamp()) {
        Some(notice) => sender.send(&notice).await,
        None => false,
    };
    state
        .commands
        .run(&ctx, "mcp.notice.finish", json!({"id": id, "taken": taken}))
        .await?;
    Ok(true)
}

pub(crate) fn spawn(state: &AppState) {
    let state_ = state.clone();
    supervise_on(&state.tasks, "notice-delivery", move || {
        let state = state_.clone();
        async move {
            loop {
                match deliver_once(&state, &Https).await {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(e) => {
                        tracing::warn!(code = e.code(), "notice delivery failed; will retry");
                    }
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_addresses_are_called() {
        for inside in [
            "127.0.0.1",
            "10.0.0.5",
            "172.16.1.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "224.0.0.1",
            "198.18.0.1",
            "192.0.0.1",
            "::1",
            "::",
            "fe80::1",
            "fc00::1",
            "fd12::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "64:ff9b::7f00:1",
            "2002:7f00:1::1",
            "2001:db8::1",
            "ff02::1",
        ] {
            assert!(!is_public(inside.parse().unwrap()), "{inside}");
        }
        for outside in ["1.1.1.1", "185.51.200.2", "2606:4700:4700::1111"] {
            assert!(is_public(outside.parse().unwrap()), "{outside}");
        }
    }

    #[tokio::test]
    async fn a_name_that_leads_inside_or_plain_http_is_not_called() {
        for url in [
            "http://example.com/hook",
            "https://localhost/hook",
            "https://127.0.0.1/hook",
            "https://[::1]/hook",
            "https://user:pw@1.1.1.1/hook",
        ] {
            assert!(Https::target(url).await.is_none(), "{url}");
        }
    }
}
