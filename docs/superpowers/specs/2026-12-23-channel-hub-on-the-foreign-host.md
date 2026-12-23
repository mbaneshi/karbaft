# Design: the channel hub on the foreign host

Status: accepted by the founder 2026-12-23 ("go with your recommendation"); the backup destination was chosen the same day. Decisions in section 8. Issue: #803.
Follows: the foreign channels RFC (`2026-12-22-foreign-channels-credentials-and-relay-rfc.md`, section 10), the inbound intake design, ADR 0029.

## 1. Intent

The founder runs his own Instagram, WhatsApp and Telegram accounts and wants Karbaft to receive from them and, later, send through them. Iranian servers cannot reach those providers, so the receiving end has to live on the foreign host. This document says what that service, the **hub**, is, where it runs, how it is installed and what it must never do.

Why now: the pieces it needs are written (the intake route and its job, the Telegram, Instagram and WhatsApp-bridge providers, the lane and `[[inbound]]` configuration, the owner's Telegram alert). What is missing is the place they run and the order they are put there.

## 2. Goals, non-goals, anti-goals

**Goals**
- One place on the foreign host that receives the founder's own channel events, verifies them, stores them briefly, and tells him.
- Installed the way every other site on a foreign host is installed (ADR 0029, point 1). No new platform.
- Independent of the client site on the same host: it does not force that site to upgrade its engine, and a hub failure does not touch it.
- A shape the Iranian brand sites can later be bridged to, without building the bridge now.

**Non-goals**
- Sending through the channels (a `[[messenger]]` entry and reply rules are a later, separate change).
- The bridge to the Iranian brand sites and the agent write verb it needs (its own design and the founder's go).
- Meta business verification, official WhatsApp Business API, card payments.

**Anti-goals** (a failure even if it technically works)
- A foreign provider reachable from an Iranian-lane site, or an Iranian site's page, form or login depending on the hub.
- A secret in chat, in the repository, in a log line or in a process argument.
- A client's data and the founder's own channel data in one database or one backup set.

## 3. What exists today

| Piece | State |
|---|---|
| Intake route, job, failure view | built, in review (F2a to F2c) |
| Telegram provider | built, in review |
| Lane and `[[inbound]]` configuration | built, in review |
| Instagram and WhatsApp-bridge providers | built, in review |
| Owner Telegram alert (`[alert.telegram]`) | built, in review |
| Outbound host agent (read verbs only) | live |
| Foreign host: template unit per site, root-only config, key files as credentials, a pinned engine binary per site | live, running the client's preview site on an older engine |

Nothing of the above runs on the foreign host yet, and the client's site on that host is on an engine that does not have the intake route.

## 4. Approaches

**A. A separate site instance named `hub`** (recommended). One more instance of the existing template unit: its own configuration, its own key files, its own SQLite database and state directory, its own pinned engine binary, lane `foreign`, loopback only. A reverse-proxy block passes `/hooks/*` and nothing else.
- Fits ADR 0029 point 1 and the isolation rule in point 5 (own database, own backup set).
- The hub runs a newer engine than the client's site; the client's site is not touched, and its theme does not need rebuilding.
- Cost: one more unit and one more database to back up.

**B. Add the hub role to an existing site's instance on the host** (the aiautobiz brand site, or the client's).
- No new unit, but it forces that site onto the new engine, mixes the founder's message events with that site's data, and a hub fault becomes a site fault. Rejected by the anti-goals.

**C. A small relay outside Karbaft** (a serverless function that forwards to a Karbaft site).
- Cheap to start and what the founder had before, but it keeps a second code path for verification, de-duplication and failure handling, and a service outside the host to keep alive. The intake route exists to avoid exactly this.

Recommendation: A.

## 5. Design

### 5.1 One instance, one purpose
The hub is a `karb@hub` instance. Lane `foreign`. Modules: the same set as any site (the binary is one), but nothing is configured on it except the inbound entries and the alert. It has one operator account for the dashboard's failure view (`GET /v1/inbound/status` and the failure list); no public sign-in is reachable, because the only public path is `/hooks/*`.

### 5.2 What is public
Only `/hooks/<provider>/<secret>`. The reverse proxy passes that prefix and answers a plain not-found to everything else, on a hostname used for nothing else. The hub binds to loopback. The hostname is not proxied by a CDN: the host's own certificate is obtained directly, and the visitor address is the TCP peer, as on the existing preview site. The route's own checks (known provider, secret in the address, content type, size, rate limits, the provider's signature or token, de-duplication) are the intake design's, unchanged.

### 5.3 Configuration and secrets
- `lane = "foreign"`; one `[[inbound]]` entry per provider; `[alert.telegram]` for the owner's chat.
- Every secret is a root-only file in the instance's key directory and is read as a systemd credential; the configuration names files, never values. Two secret files per entry are allowed for a rotation.
- Each address secret and verify token is generated on the host and never displayed. The two values only the provider can give (Instagram app secret and access token) are typed by the founder at a hidden prompt and travel over the connection's standard input.
- The Telegram bot used for the owner's alert is a fresh bot, not one whose token has ever been pasted anywhere.

### 5.4 Data and retention
The instance's database holds the inbound events (body 7 days, row 30 days, then swept), the event log and its own settings. It holds no customer or client data. The alert keeps no text; its proof of "announced" is an event-log row with provider and message id. The hub's backups are their own set and do not go to the Iranian sites' backup destination (ADR 0029, point 5); the destination is a second private chat, separate from the Iranian sites' (section 8).

### 5.5 Engine release and side-by-side
The hub needs an engine release that contains the intake route and job, the lane and inbound configuration, the three providers and the alert. The client's site stays on its current pinned binary until its own upgrade, which is a separate decision with its own theme rebuild. Pinning is per site, so two engine versions run side by side without any change to the existing instance.

### 5.6 The WhatsApp bridge (GOWA)
The founder's own number is linked as a companion device to a GOWA process. It is a second, separate unit: its own system user, its own state directory (the linked session lives there), bound to loopback with a basic-auth login, its webhook pointed at the hub on loopback with a generated secret. The bridge's default webhook secret is a well-known word; the hub refuses it, and the bridge is never started with it. This route is unofficial: it needs no business account and carries WhatsApp's own risk for automated accounts, so it is for the founder's own number, low volume, and answers only to people who wrote first.

### 5.7 Failure behaviour
| Failure | What happens |
|---|---|
| Hub down | Meta and Telegram retry their deliveries for a while; the bridge's retries are not relied on. Nothing else is affected. |
| Telegram down | The alert job retries (30 s, 2 min, 10 min, 1 h), then the event is marked failed and shows in the failure view. |
| A flood | Per-provider and per-address rate limits refuse it before anything is stored; the alert caps itself at 20 per 10 minutes. |
| The WhatsApp session is logged out | Messages stop arriving without an error. A silence check is a later addition (section 9). |
| A forged or replayed request | Refused (credential), or acknowledged and stored once (de-duplication). |

### 5.8 What is reserved for the bridge to the Iranian sites
The route stores each event and runs one handler per kind. The alert already uses the `message` kind, so the bridge will need a handler that calls several (the alert and the bridge). That small change belongs to the bridge's own design; nothing here blocks it.

## 6. Order of work (each host step needs the founder's explicit go, named one by one)

1. Merge the stack that carries the code (founder labels the core changes; the release agent merges).
2. Release an engine that contains it.
3. Put that binary beside the existing ones as the hub's pinned version; create the hub's configuration and key directory (empty).
4. Generate the secrets on the host; the founder types the two provider values.
5. Add the hostname's DNS record (direct, no CDN) and the reverse-proxy block; validate and reload.
6. Start the hub; check that an unauthenticated probe of every path other than `/hooks/*` is refused and the failure view works.
7. Telegram: a fresh bot, set its webhook once.
8. Instagram: set the callback and subscribe to messages in the provider's dashboard.
9. Install and start the WhatsApp bridge; link the number; send a test message from another account.
10. Backups for the hub, to the destination the founder chooses.

## 7. Risks
- **A compromised hub holds the founder's own bot and application secrets.** Root-only files, a loopback bind, a narrow public path and no client data bound the damage; rotation is by two secret files.
- **The unofficial WhatsApp route can be restricted by WhatsApp.** The founder accepts that for his own number; no client account uses it.
- **Provider rules change.** Header names, challenge handling, text limits and token lifetimes in the providers were taken from their documentation and must be re-checked before each go-live.
- **A long-lived Instagram access token expires and must be renewed** (the lifetime is to be confirmed in the provider's documentation); a renewal reminder or an expiry alert is a follow-up.
- **Messages from Iranian people may pass through the hub** once the bridge exists. Their handling and retention follow the Iranian customer-data rules, so the bridge's design must say how.

## 8. Decisions (2026-12-23)
1. **Approach A, a separate instance named `hub`.** Accepted.
2. **The hostname:** a subdomain of a non-`.ir` domain the founder owns, used for nothing else and not proxied by a CDN. Accepted; the name is kept in the private notes, not in this repository.
3. **The hub's backup destination:** a second private chat, separate from the one used for Iranian sites. Accepted by the founder 2026-12-23. The chat is created at go-live and its name stays in private notes.
4. **The WhatsApp bridge is unofficial and is used for the founder's own number only.** Accepted.
5. **A fresh Telegram bot for the alert**, created by the founder, its token entered at a hidden prompt. Accepted; the founder creates the bot when the hub is ready.

## 9. Left to the builder
The silence check for a logged-out WhatsApp session; the token-expiry reminder; the exact unit limits for the bridge process; whether the hub's operator account is created by `karb-ctl` or by a one-off command.
