//! The call of a signed notice (module mcp).
//!
//! **Guarantees.** A notice goes over `https` on port 443 only, to a public
//! address that is not this site's: the name is looked up at every delivery,
//! every address it gives must pass, the connection is made to those
//! addresses and no other, no redirect is followed, and lookup and call
//! together end within ten seconds. Nothing is sent for a person who may no
//! longer manage addresses. The body is the event's name and ids, signed with
//! the address's secret.
//!
//! `X-Karb-Signature: sha256=<hex>` is the HMAC-SHA256, under the secret, of
//! `<X-Karb-Timestamp>.<body>`.

use crate::app::AppState;
use crate::supervise::supervise_on;
use async_trait::async_trait;
use futures_util::future::join_all;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::auth::{self, Actor, ActorKind};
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
                // The old relay block.
                || (a == 192 && b == 88 && c == 99)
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
                && !(first == 0x3fff && v6.segments()[1] & 0xf000 == 0)
        }
    }
}

/// Whether `ip` is one of this machine's own addresses: the system would
/// send to it from that same address. Nothing is sent to find out.
async fn on_this_machine(ip: IpAddr) -> bool {
    let any: IpAddr = match ip {
        IpAddr::V4(_) => std::net::Ipv4Addr::UNSPECIFIED.into(),
        IpAddr::V6(_) => std::net::Ipv6Addr::UNSPECIFIED.into(),
    };
    let Ok(socket) = tokio::net::UdpSocket::bind((any, 0)).await else {
        return false;
    };
    socket.connect((ip, 443)).await.is_ok()
        && socket.local_addr().is_ok_and(|local| local.ip() == ip)
}

/// A host name as compared with the site's own: `www.` makes no other site.
fn name(host: &str) -> String {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    host.strip_prefix("www.").unwrap_or(&host).to_owned()
}

/// The real call.
pub struct Https {
    /// The site's own host name, never called.
    pub own: String,
}

impl Https {
    /// The host of an `https` address and the addresses it leads to, when all
    /// of them may be called.
    async fn target(&self, url: &str) -> Option<(String, Vec<SocketAddr>)> {
        let url = url::Url::parse(url).ok()?;
        if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        if url.port_or_known_default()? != 443 {
            return None;
        }
        let host = url.host_str()?.to_owned();
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        if name(bare) == name(&self.own) {
            return None;
        }
        let found: Vec<SocketAddr> = tokio::net::lookup_host((bare, 443)).await.ok()?.collect();
        if found.is_empty() {
            return None;
        }
        // The site's own name is not looked up: behind a shared front, another
        // customer's receiver has the same addresses.
        for a in &found {
            if !is_public(a.ip()) || on_this_machine(a.ip()).await {
                return None;
            }
        }
        Some((host, found))
    }

    async fn call(&self, notice: &Notice) -> bool {
        let Some((host, addrs)) = self.target(&notice.url).await else {
            return false;
        };
        let client = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(&host, &addrs)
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

#[async_trait]
impl Sender for Https {
    async fn send(&self, notice: &Notice) -> bool {
        tokio::time::timeout(Duration::from_secs(10), self.call(notice))
            .await
            .unwrap_or(false)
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

/// Whether the person who added an address may still manage one, as an
/// access key's person is checked.
async fn still_may(state: &AppState, user_id: &str) -> Result<bool, CommandError> {
    let user = auth::user_by_id(&state.pool, user_id)
        .await
        .map_err(CommandError::Other)?;
    Ok(user.is_some_and(|u| u.kind == ActorKind::Human && u.can("mcp:manage")))
}

/// One pass: at most one due delivery per address and four addresses, called
/// at once, so a slow address holds back its own and no other's. Whether there was any.
pub async fn deliver_once(state: &AppState, sender: &dyn Sender) -> Result<bool, CommandError> {
    if !state.modules.is_enabled("mcp") {
        return Ok(false);
    }
    // Looked at first, so an idle site writes nothing.
    let due: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM mcp_delivery d JOIN mcp_notice n ON n.id = d.notice_id \
         AND n.removed_at IS NULL AND n.off IS NULL \
         WHERE d.state = 'queued' AND d.next_at <= ? LIMIT 1",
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
    let mut calls = Vec::new();
    for next in out["due"].as_array().into_iter().flatten() {
        let Some(id) = next["id"].as_str() else {
            continue;
        };
        let may = still_may(state, next["user_id"].as_str().unwrap_or_default()).await?;
        let notice = may
            .then(|| signed(next, state.clock.now().timestamp()))
            .flatten();
        calls.push(async move {
            let taken = match &notice {
                Some(notice) => sender.send(notice).await,
                None => false,
            };
            (id, taken, !may)
        });
    }
    let any = !calls.is_empty();
    for (id, taken, no_access) in join_all(calls).await {
        state
            .commands
            .run(
                &ctx,
                "mcp.notice.finish",
                json!({"id": id, "taken": taken, "no_access": no_access}),
            )
            .await?;
    }
    Ok(any)
}

pub(crate) fn spawn(state: &AppState) {
    let state_ = state.clone();
    let own = state
        .config
        .base_url
        .host_str()
        .unwrap_or_default()
        .to_owned();
    supervise_on(&state.tasks, "notice-delivery", move || {
        let state = state_.clone();
        let sender = Https { own: own.clone() };
        async move {
            loop {
                match deliver_once(&state, &sender).await {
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
            "192.88.99.1",
            "3fff::1",
        ] {
            assert!(!is_public(inside.parse().unwrap()), "{inside}");
        }
        for outside in ["1.1.1.1", "185.51.200.2", "2606:4700:4700::1111"] {
            assert!(is_public(outside.parse().unwrap()), "{outside}");
        }
    }

    #[tokio::test]
    async fn a_name_that_leads_inside_or_plain_http_is_not_called() {
        let site = Https {
            own: "site.example".to_owned(),
        };
        for url in [
            "http://example.com/hook",
            "https://localhost/hook",
            "https://127.0.0.1/hook",
            "https://[::1]/hook",
            "https://user:pw@1.1.1.1/hook",
            "https://1.1.1.1:8443/hook",
            "https://Site.Example./hook",
            "https://www.site.example/hook",
        ] {
            assert!(site.target(url).await.is_none(), "{url}");
        }
        assert!(site.target("https://1.1.1.1:443/hook").await.is_some());
    }
}
