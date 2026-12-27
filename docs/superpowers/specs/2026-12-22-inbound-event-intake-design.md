# Inbound event intake (slice F2 of the foreign adapter contracts)

Status: **accepted by the founder, 2026-12-22**, with the four defaults in section 9. Docs only. Author: the `dubaisup` session. A kernel change once built: the core part needs the founder's own `core-change` label.
Builds on: `2026-12-21-foreign-adapter-contracts.md` (section "Inbound intake"), `2026-12-22-foreign-channels-credentials-and-relay-rfc.md` (accepted: webhooks in both directions, per-site secrets in root-only files), `2026-12-20-edge-contract-and-security-baseline.md` (the client-address resolver and limits), ADR 0029, ADR 0023. Issue #803.

> **Changed since (2026-12-27):** built and merged into `dev` in #1376 (`crates/core/src/inbound.rs`, `crates/server/src/inbound_work.rs`). The `core-change` label no longer exists (FD-63).

## 1. Intent

A provider pushes an event to a site: a customer's chat message, later a payment confirmation. The site must accept it only if it is genuine, only once, and quickly, and must do the work afterwards. One implementation serves every provider, so a bug is fixed once and each provider adapter stays small. The first consumers are Telegram (a secret token) and, after its own RFC, the Meta family (a signature and a handshake).

## 2. What exists today (read from the repository)

- **Public write path:** `POST /f/{slug}/{block_id}` in `crates/server/src/forms.rs`: a body cap (16 KiB), an in-memory per-key sliding-window `RateLimiter` that fails closed when full, a client-address key, and a rule that visitor input is never logged.
- **Edge contract (accepted):** one client-address resolver that trusts only configured proxies, default size and time limits per route.
- **Run-once jobs:** a command written on the caller's own transaction, so the job exists exactly when the change commits. A claim leases the row; a cut-short run is taken again, so a command run this way must be safe to run twice. Retries after 30 s, 2 min, 10 min and 1 h.
- **Capability contracts:** a trait in the core, a fake provider, and a shared contract suite that every adapter passes.
- **Retention sweep:** daily, deletes entity rows and some tables past their days.
- **Not present:** any route a provider can call, any verifier, any de-duplication of provider events.

## 3. Design

### 3.1 The route

`POST /hooks/{provider}/{secret}` on every site that enables the provider, and the same path with `GET` for providers that need a handshake challenge. `{secret}` is a random segment of at least 128 bits, one per site and provider, read from the site's own secret file (RFC section 3.2). A wrong or missing secret answers 404, identical to an unknown route, and is counted.

### 3.2 The order of checks

Cheapest first, every failure closed:

1. The provider is enabled for this site and its lane matches the site's lane (an Iranian-lane site answers 404 for every foreign provider; one test per adapter).
2. The path secret matches (constant-time comparison; during a rotation two secrets are accepted).
3. Method and content type are the provider's expected ones.
4. The body size is under the cap **before** it is read: default 64 KiB, a provider may raise it to at most 1 MiB; a declared length over the cap and a streamed body over the cap are both refused with 413.
5. The per-route and per-address rate limits (the existing limiter, keyed by the edge contract's client address). The signature is the authority, not the address; no address allow-list lives in the app.
6. The raw body is read once into bytes, before any parsing.
7. The provider's `verify(headers, raw_body)` returns a verified event (provider event id, timestamp if any, kind) or a refusal.
8. The replay window: where the provider sends a timestamp, an event older than 5 minutes (or newer than 1 minute ahead) is refused. Where it does not (Telegram), de-duplication alone guards against replay.
9. De-duplication: an insert into the event table keyed by (provider, event id). A duplicate is acknowledged with 200 and does no work.
10. In one transaction: store the event and write a run-once job for it. Then acknowledge with 200 in well under a second.

An unsigned, stale, wrongly signed, oversized or unknown request gets a plain refusal with the same short body for each reason, a counter, and no stack trace. If the store fails, the route answers 5xx so the provider retries.

### 3.3 The provider contract (in the core, no vendor names)

```
trait InboundProvider {
    fn id(&self) -> &str;
    fn lane(&self) -> Lane;                       // iran or foreign; refused at configuration time on a mismatch
    fn verify(&self, headers: &Headers, raw: &[u8], secrets: &SecretSet) -> Result<Verified, Refusal>;
    fn handshake(&self, query: &Query, secrets: &SecretSet) -> Option<Reply>;   // e.g. a challenge echo
    fn parse(&self, raw: &[u8]) -> Result<Vec<Inbound>, ParseError>;            // after verification only
}
```

A fake provider drives the contract suite. Adapters live in `crates/providers/`; the kernel names no provider (ADR 0023).

### 3.4 Storage and retention

A table `inbound_event`: id, provider, event id, received time, status (`new`, `done`, `failed`), the raw body, and the job key. Unique on (provider, account, event id): the account names which of the site's accounts at the provider the event is for (a bot, a page, a linked device), so a replaced or second account never shares ids with the first. An event id names one delivery; a provider that batches events in one request gives one id for the request, and a provider that reports a payment puts the status into the id. A `failed` event may still be recorded as `done` by a later retry; a `done` one never changes. The id, the account and the body have length limits, and the table refuses anything over them.

- The raw body is personal data and is hidden in the data browser. Erasing a person from the site does not reach these bodies: they expire by themselves, 7 days after receipt (long enough for retries), and the row is kept 30 days so the de-duplication key outlives the replay window and the retry horizon. Both numbers are settings with these defaults.
- Customer messages inside bodies follow the RFC section 3.7: audit on export, redaction before any model call, untrusted as instructions.
- The retention sweep gains this table; the deletion event carries no payload.

### 3.5 The work

The job `inbound.process` takes the event id, reads the stored body, parses it and runs the provider-independent handler for its kind. It must be safe to run twice (the job system may re-run it). After the attempts are used the event is marked `failed`, a counter rises, and the dashboard shows it. Heavy or slow work never delays the acknowledgement.

### 3.6 Secrets

Per site and provider, in root-only files loaded as systemd credentials, as for every provider secret today. A list of two is accepted during rotation. Never in logs, events, exports or backups that leave the host unencrypted.

### 3.7 Observability

Per provider and site: events received, verified, refused (by reason), duplicates, processed, failed, last success, job latency. The control room receives status counters only, never bodies.

### 3.8 The edge

The foreign host's edge currently accepts only the CDN's addresses, so a webhook hostname must sit behind the CDN, and the CDN's bot or firewall rules must let the provider through. Both are checked at install, not assumed. The app trusts no forwarded header except through the edge contract's resolver.

## 4. Provider specifics (adapters, later slices; verify against each provider's current documentation)

- **Telegram:** the path secret plus the secret-token header, compared in constant time; no timestamp, so the update id is the de-duplication key. One webhook per bot.
- **Meta family:** a verification handshake on `GET` (a verify token and a challenge echoed back); on `POST` an HMAC over the raw body with the application's secret in a signature header; a timestamp per entry; the business-account id is used by the relay to find the site. Its own RFC covers cost and packaging.

## 5. Tests

A matrix against the fake provider: valid; bad signature; missing header; wrong path secret; replayed; stale timestamp; duplicate id; oversized by header and by stream; wrong method or type; disabled provider; lane mismatch; handshake pass and fail; a slow job does not delay the acknowledgement; a store failure answers 5xx; the body never appears in captured logs; the rate limit trips; two secrets accepted during rotation. The existing form and login limit tests stay unchanged.

## 6. Where it lives, and slices

| Slice | What | Core change |
|---|---|---|
| F2a | The `InboundProvider` trait and types, the `inbound_event` table (a migration named by timestamp with its checksum under `frozen/`), the fake provider and the contract suite, and the kernel line claim | yes, label |
| F2b | The route, the limits, the check order and the observability, in the server crate | no |
| F2c | The processing job, the retention rules and the dashboard failure view | no (retention for the new table touches the core's sweep: part of F2a) |

F2a is one core PR and carries the founder's label; its line count is measured on the branch and claimed in `crates/core/line-budget/`. F2b and F2c are server work. Nothing here adds a provider; Telegram (T1) follows F2b.

## 7. Non-goals

No provider adapter, no outbound sending, no dashboard beyond a failure list and counters, no change to Iranian-lane routes or limits, no address allow-list in the app.

## 8. Risks

- **A bug in the shared route affects every provider.** One implementation, the full fake-provider matrix, and the edge contract's limits in front.
- **A provider retries hard after an outage.** The de-duplication key and the fast acknowledgement make a retry storm cheap; the rate limit bounds a flood.
- **Raw bodies are personal data kept for retries.** A short erase time and the existing sweep.
- **A webhook address leaks.** The signature or token is still required; the path secret is rotatable.

## 9. Decisions (the founder accepted the defaults, 2026-12-22)

1. Body cap 64 KiB, up to 1 MiB per provider; replay window 5 minutes.
2. Raw bodies kept 7 days and the de-duplication row 30 days, both as settings.
3. The route on every foreign-lane site, and also on the channel hub for the founder's own brand sites.
4. F2a as one core PR that the founder labels himself; F2b and F2c as separate server PRs.
