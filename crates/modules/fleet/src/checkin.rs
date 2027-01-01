//! `POST /v1/fleet/checkin`: the control room's side of the agent's outbound
//! mode. A host that calls out sends its status, signed with its own key;
//! the reply carries the commands waiting for it, signed by the control room.
//!
//! Every failure to authenticate or parse is the same bare `401` with an
//! empty body: a caller learns nothing about which step refused it. The log
//! carries the kind of refusal and never a header value, a key or a body.
//!
//! Order, each step cheaper than the next, and nothing remembered for a
//! request that fails: body cap, signed headers, timestamp window, a
//! registered key, the signature, the nonce, the per-key rate, then the
//! body (JSON, shape, protocol, and that it names the host the key is
//! registered for).

use crate::settings::ControlRoomSettings;
use crate::store::KeepReport;
use crate::{Room, store};
use karb_core::sdk::Command as _;
use karb_core::sdk::{Address, Answer, Method, Refuse, Request, Takes, Who, async_trait, to_db};
use karb_fleet_proto::{
    CHECKIN_PATH, CLOCK_SKEW_SECS, CheckIn, CheckInReply, Command, MAX_CHECKIN_BODY, MAX_COMMANDS,
    PROTOCOL, PublicKey, SignedCommand, SignedHeaders, new_nonce, verify_checkin,
};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

/// What signs a command with the control room's key. The key stays with the
/// server: the module is handed this and nothing else.
pub trait Signer: Send + Sync {
    /// `None` when the key cannot be read.
    fn sign(&self, command: Command) -> Option<SignedCommand>;
}

/// A program that holds no key: nothing is signed.
pub struct NoSigner;

impl Signer for NoSigner {
    fn sign(&self, _: Command) -> Option<SignedCommand> {
        None
    }
}

/// The only verbs this endpoint will ever queue for now: reads.
/// TODO(lifecycle verbs, spec slice "later"): persist the queue and allow
/// `provision`, `suspend` and `resume` once the founder gives the go.
pub const READ_VERBS: &[&str] = &["ping", "status", "capabilities"];
/// How long a queued command stays valid after it is handed out.
pub const COMMAND_TTL_SECS: i64 = 300;
/// Check-ins accepted per registered key per minute (an agent sends one
/// every 30 to 60 seconds).
pub const RATE_PER_MINUTE: u32 = 20;
/// Commands waiting for one host, at most.
pub const QUEUE_CAP: usize = 32;
const NONCE_TTL_SECS: i64 = 120;
const NONCE_CAP: usize = 10_000;

/// What the address remembers between requests. One per built program (it is
/// handed in with the [`Room`], not a global), so programs built in one process
/// do not share replay caches or queues.
#[derive(Default)]
pub struct Outbound {
    /// `key_id:nonce` of verified check-ins, to the request timestamp.
    nonces: Mutex<HashMap<String, i64>>,
    /// Per key id: the minute (unix seconds / 60) and the count in it.
    rate: Mutex<HashMap<String, (i64, u32)>>,
    /// Commands waiting for each host: `(verb, body)`.
    queue: Mutex<HashMap<String, VecDeque<(String, String)>>>,
}

impl Outbound {
    pub fn new() -> Arc<Outbound> {
        Arc::new(Outbound::default())
    }

    /// Queues a read command for `host_id`. False for a verb that is not a
    /// read, a body that is not JSON, or a full queue.
    pub fn enqueue(&self, host_id: &str, verb: &str, body: &str) -> bool {
        if !READ_VERBS.contains(&verb) || serde_json::from_str::<serde_json::Value>(body).is_err() {
            return false;
        }
        let mut q = self.queue.lock().expect("outbound queue lock");
        let list = q.entry(host_id.to_owned()).or_default();
        if list.len() >= QUEUE_CAP {
            return false;
        }
        list.push_back((verb.to_owned(), body.to_owned()));
        true
    }

    fn drain(&self, host_id: &str) -> Vec<(String, String)> {
        let mut q = self.queue.lock().expect("outbound queue lock");
        let Some(list) = q.get_mut(host_id) else {
            return vec![];
        };
        let n = list.len().min(MAX_COMMANDS);
        list.drain(..n).collect()
    }

    /// True when the nonce is new (and now remembered).
    fn take_nonce(&self, key_id: &str, nonce: &str, ts: i64, now: i64) -> bool {
        let mut seen = self.nonces.lock().expect("outbound nonce lock");
        seen.retain(|_, t| now.saturating_sub(*t) <= NONCE_TTL_SECS);
        let k = format!("{key_id}:{nonce}");
        if seen.contains_key(&k) || seen.len() >= NONCE_CAP {
            return false;
        }
        seen.insert(k, ts);
        true
    }

    /// True while the key is under its per-minute budget.
    fn allow(&self, key_id: &str, now: i64) -> bool {
        let minute = now.div_euclid(60);
        let mut rate = self.rate.lock().expect("outbound rate lock");
        rate.retain(|_, (m, _)| *m >= minute - 1);
        let e = rate.entry(key_id.to_owned()).or_insert((minute, 0));
        if e.0 != minute {
            *e = (minute, 0);
        }
        e.1 += 1;
        e.1 <= RATE_PER_MINUTE
    }
}

/// The one refusal: the server answers it with an empty 401.
fn refuse(reason: &'static str) -> Refuse {
    // The kind only: no header, key, nonce or body.
    tracing::warn!(
        path = CHECKIN_PATH,
        outcome = "refused",
        reason,
        "fleet check-in"
    );
    Refuse::NotFound
}

/// `POST /v1/fleet/checkin`.
pub(crate) struct Checkin(pub(crate) Room);

#[async_trait]
impl Address for Checkin {
    fn path(&self) -> &'static str {
        CHECKIN_PATH
    }

    fn who(&self) -> Who {
        Who::Machine
    }

    fn method(&self) -> Method {
        Method::Post
    }

    fn takes(&self) -> Takes {
        Takes::Bytes(MAX_CHECKIN_BODY)
    }

    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let (room, ob) = (&self.0, &self.0.outbound);
        let body = req.bytes().map_err(|_| refuse("body"))?;
        let headers =
            SignedHeaders::from_lookup(|name| req.header(name)).map_err(|_| refuse("headers"))?;
        let now = req.now();
        let now_unix = now.timestamp();
        // The header is a number the sender chose; compare without overflow.
        if now_unix.abs_diff(headers.timestamp) > CLOCK_SKEW_SECS.unsigned_abs() {
            return Err(refuse("window"));
        }
        // The registered keys, read live so revoking takes effect at once.
        let mut read = req.read().await.map_err(|_| refuse("settings"))?;
        let settings: ControlRoomSettings =
            read.settings().await.map_err(|_| refuse("settings"))?;
        drop(read);
        let registered = settings
            .outbound_hosts
            .iter()
            .filter_map(|h| Some((h.id.clone(), PublicKey::from_base64(&h.public_key).ok()?)));
        let Some((host_id, key)) = { registered }.find(|(_, k)| k.key_id() == headers.key_id)
        else {
            return Err(refuse("key"));
        };
        if verify_checkin(&[key], body, &headers).is_err() {
            return Err(refuse("signature"));
        }
        // One id, one transport: a host id that is also in the polled list
        // would write the polled host's status row. Settings cannot see that
        // list, so the check lives here.
        if room.polled.contains(&host_id) {
            return Err(refuse("shared_id"));
        }
        // Only a verified request touches the caches: an attacker who knows a
        // key id cannot fill them, or spend the host's budget, with garbage.
        if !ob.take_nonce(&headers.key_id, &headers.nonce, headers.timestamp, now_unix) {
            return Err(refuse("replay"));
        }
        if !ob.allow(&headers.key_id, now_unix) {
            return Err(refuse("rate"));
        }
        let Ok(checkin) = serde_json::from_slice::<CheckIn>(body) else {
            return Err(refuse("json"));
        };
        if checkin.validate().is_err()
            || checkin.protocol != PROTOCOL
            || checkin.status.protocol != PROTOCOL
            || checkin.host_id != host_id
        {
            return Err(refuse("shape"));
        }
        // Same row the poller writes: `received_at` and `last_ok_at` are the
        // host's last-seen time. It is what `fleet.report.keep` does, so the
        // writes carry that name; no command runs and no event is made.
        let at = to_db(now);
        let stored = async {
            let values = store::seen(&at, &checkin.status)?;
            let tx = req.write(KeepReport::NAME).await?;
            store::put(tx, &host_id, &values).await
        };
        if let Err(e) = stored.await {
            return Err(Refuse::Failed(format!("check-in not stored: {e}")));
        }
        let tx = req.write(KeepReport::NAME).await;
        store::counted(tx, &host_id, &at, &checkin.status).await;
        tracing::debug!(host = %host_id, results = checkin.results.len(), "fleet check-in");
        let mut commands = Vec::new();
        for (verb, body) in ob.drain(&host_id) {
            let command = Command {
                id: new_nonce(),
                host_id: host_id.clone(),
                verb,
                body,
                issued_at: now_unix,
                expires_at: now_unix + COMMAND_TTL_SECS,
            };
            let Some(signed) = room.signer.sign(command) else {
                return Err(Refuse::Failed("fleet signing key unreadable".into()));
            };
            commands.push(signed);
        }
        let reply = CheckInReply {
            server_time: now_unix,
            commands,
        };
        let body = serde_json::to_value(reply).map_err(|e| Refuse::Failed(e.to_string()))?;
        Ok(Answer::Data { status: 200, body })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_budget_is_per_key_and_per_minute() {
        let ob = Outbound::default();
        let t = 1_765_400_000;
        for _ in 0..RATE_PER_MINUTE {
            assert!(ob.allow("k1", t));
        }
        assert!(!ob.allow("k1", t + 30), "same minute, over budget");
        assert!(ob.allow("k2", t), "another key has its own budget");
        assert!(ob.allow("k1", t + 60), "the next minute starts afresh");
    }

    #[test]
    fn a_nonce_is_remembered_for_two_minutes_and_per_key() {
        let ob = Outbound::default();
        let t = 1_765_400_000;
        let n = new_nonce();
        assert!(ob.take_nonce("k1", &n, t, t));
        assert!(!ob.take_nonce("k1", &n, t, t + 10), "replay");
        assert!(ob.take_nonce("k2", &n, t, t + 10), "same nonce, other key");
        assert!(
            ob.take_nonce("k1", &n, t, t + NONCE_TTL_SECS + 1),
            "forgotten after its life"
        );
    }

    #[test]
    fn only_reads_are_queued_and_in_order() {
        let ob = Outbound::default();
        assert!(ob.enqueue("h", "capabilities", "{}"));
        assert!(ob.enqueue("h", "ping", "{}"));
        for verb in ["provision", "suspend", "resume", "job", "rm", ""] {
            assert!(!ob.enqueue("h", verb, "{}"), "{verb}");
        }
        let got: Vec<String> = ob.drain("h").into_iter().map(|(v, _)| v).collect();
        assert_eq!(got, ["capabilities", "ping"]);
        assert!(ob.drain("h").is_empty());
    }

    #[test]
    fn a_reply_takes_at_most_the_protocol_maximum() {
        let ob = Outbound::default();
        for _ in 0..QUEUE_CAP {
            assert!(ob.enqueue("h", "ping", "{}"));
        }
        assert_eq!(ob.drain("h").len(), MAX_COMMANDS);
        assert_eq!(ob.drain("h").len(), MAX_COMMANDS);
        assert!(ob.drain("h").is_empty());
    }
}
