# RFC: credentials, matching and relay for foreign messaging channels

Status: **accepted by the founder, 2026-12-22**, including the proposed amendment to ADR 0029 in section 10 (to be copied into the ADR by its own docs change). The founder's answers are recorded in section 8; the question on the founder's own Iranian-lane brand sites is answered in section 9, with a proposed amendment to ADR 0029 in section 10 that the founder still has to accept. Docs only. Author: the `sup` session. Starts issue #803 ("Telegram first, then the Meta family, with an RFC before any credential").
Builds on: ADR 0029 (the foreign lane), ADR 0019 (provider accounts), ADR 0023 (integration taxonomy), `2026-12-21-foreign-adapter-contracts.md` (messenger v2, inbound intake, relay), `2026-12-22-host-agent-outbound-mode.md`.

**No credential is created, requested, stored or typed anywhere until the founder accepts this RFC.** This document changes no code.

## 1. Intent

A foreign-lane site should receive a customer's chat message as an enquiry in its dashboard, and send an approved reply back, over Telegram first and the Meta family (WhatsApp, Instagram, Messenger) after. The adapters are the easy half. This RFC settles the half that is hard to undo: whose accounts, where the secrets live, who can read them, how a site is matched to its channel account, and whether a relay is needed.

## 2. What exists today (read from the repository)

- **Messenger contract:** `send(chat_id, text) -> message id` and `updates(offset) -> updates`. The sender polls. One adapter exists (an Iranian messenger); its calls are the same shape as Telegram's bot interface (`sendMessage`, `getUpdates` with an offset).
- **Who polls:** for the Iranian messenger, one shared hub in Iran polls on behalf of all sites. A foreign messenger cannot be polled from there.
- **Owner alerts:** the owner is linked to one chat with a short-lived code, and alerts go out through that messenger and by SMS. Both are Iranian-only today.
- **Secrets at rest:** a provider key is a file or config value, mode 0600, root-owned, handed to the service as a systemd credential. Rotation is a file edit and a restart.
- **Accepted contracts (not built):** messenger v2 (push events, templates, opt-in record), one inbound intake per site, a relay only for providers with a single callback address per application, a lane flag per provider.
- **Outbound mode:** the foreign host calls the control room; nothing listens on the host for it.

## 3. Decisions

Each has a recommendation. The founder answers; nothing is built before.

### 3.1 Whose accounts

| Channel | Options | Recommendation |
|---|---|---|
| Telegram | A. one bot per site, owned by the operator. B. one shared bot for all sites. C. the client creates its own bot | **A.** A bot is free and quick; one per site keeps customers' chats, tokens and rate limits apart. The operator hands the bot to the client on request (the chat network's bot manager offers an ownership transfer; to verify before relying on it). A shared bot would put every client's customers behind one token. |
| Meta family | A. the operator's business account for all clients. B. each client's own business account, the operator added as a partner | **B.** Meta verifies the legal entity that runs the number and the app, and a WhatsApp number belongs to the business. Using one account for many clients risks all of them on one ban. The verification takes weeks and is the founder's step. |

This follows the contracts spec ("each client holds its own provider accounts") for Meta and the issue's default ("the operator, per site") for Telegram.

### 3.2 Where the secret lives, and who can read it

The contracts spec says credentials sit in the site's database, encrypted, shown once. Today every provider secret is a root-only file read through systemd. These differ.

- **Option 1 (recommended for the first slice):** the existing mechanism: one file per secret under the site's config folder, mode 0600, root-owned, loaded as a systemd credential. No core change, the same pattern as every provider today.
- **Option 2:** the spec's encrypted store in the database. Needs a site key, a rotation path and a core change with the founder's label.

Recommendation: Option 1 now, Option 2 later as its own change. The founder confirms, because it departs from the spec's wording.

Who may read a secret: root and the site's own service. **Not** the host agent's user, **not** the control room, **not** any Claude session. Values are typed by a person into the root-only file on the host (from standard input, never as a command argument, never in chat, a ticket or the repository). The event log records that a connection changed, never the value. A secret is never in an export or a backup that leaves the host unencrypted.

### 3.3 Rotation and revocation

- **Rotate:** write the new value to a new file, restart the one site, check the channel, revoke the old value at the provider. Done through one narrow, audited operation, not a shell.
- **Revoke:** remove the file, restart the site, revoke at the provider. A leaked bot token is revoked in seconds through the chat app's bot owner.
- **Who:** the operator, with the founder's go on a live host, as for any production step.

### 3.4 Telegram: poll or receive (superseded by the founder's answer, section 8)

| | How | Trade-off |
|---|---|---|
| **Poll (recommended)** | The site's own process asks for updates over HTTPS, outbound only | Fits the contract as built. Nothing listens on the host. Latency is the poll interval. |
| Receive | Telegram posts to a public address on the host | Needs a public path, a secret in the address and the inbound intake first. Adds an open door for no gain at this volume. |

Each site polls for its own bot, on the foreign host (a foreign network is the point). The poll loop is server code, not kernel code. Meta has no polling, so the Meta family is receive-only and needs the intake.

### 3.5 Matching a site to its channel account

- **Telegram:** the bot token belongs to one site, so the match is the token. Nothing to route.
- **Meta family:** one application has one callback address, so a small **relay** on the foreign host receives every event, checks the signature, reads the business-account id in the event, looks it up in a routing table (account id to site) and forwards the verified event to that site's intake over loopback.
  - The relay holds the application's secret and the routing table. It holds no client credentials and stores no message bodies.
  - The routing table lives **on the host**, edited by the operator through the same narrow operation as secrets, with an audit entry. The control room does not hold it (ADR 0029 point 5).
  - Packaging (a separate small service, supervised by systemd, loopback only) is decided in the Meta RFC, after provider choice and cost are known.

### 3.6 Lane guard

A provider declares its lane in code. Enabling a foreign provider on an Iranian site is refused when the configuration is checked, and one test per adapter holds it (ADR 0029). The Iranian lane never loads this code path.

### 3.7 Customer messages

A customer's message is personal data. It gets a retention rule, an audit entry on export, and redaction before any text goes to a model. Text from a customer is untrusted: it is never an instruction to an agent. Chat networks keep their own copy of a conversation outside our control, and the site's privacy text must say so before the channel is switched on.

## 4. What the first slices are

| Slice | What | Core change |
|---|---|---|
| T0 | Owner alerts and chat linking made channel-neutral (today they are tied to the Iranian messenger) | yes, label |
| T1 | Telegram adapter, lane guard test, per-site token file, poll loop on the foreign host, against a sandbox bot | no |
| T2 | A message to the first site's bot becomes an enquiry; a reply written in the dashboard goes back after a person approves it | no |
| F2 | Inbound intake (already in the contracts spec) | yes, label |
| M0 | Meta RFC: provider choice, cost, business verification, relay packaging | docs |
| M1 | Relay and the Meta adapters | no |

T1 does not wait for F2. T0 can run beside T1, since the first alerts can be read in the dashboard.

**Revised after the founder's answers (section 8):** Telegram is received by webhook, so the inbound intake (F2) comes first and T1 follows it.

| Order | Slice | Core change |
|---|---|---|
| 1 | F2: inbound intake (signature or secret-token check, replay window, de-duplication, size limits, fast acknowledgement) | yes, label |
| 2 | T0: channel-neutral owner alerts and chat linking | yes, label |
| 3 | T1: Telegram adapter on webhook plus send, lane guard test, per-site token file | no |
| 4 | T2: a message becomes an enquiry; an approved reply goes back | no |
| 5 | M0, M1: the Meta RFC, then the relay and the Meta adapters | docs, then no |

Webhook details for the builder, to verify against the provider's current documentation: one webhook per bot, a public HTTPS address with a secret path and the provider's secret-token header, and the webhook hostname must pass the edge's allow rules (the host currently only accepts the CDN's addresses).

## 5. Threats this design must hold against

A leaked bot token; a forged or replayed update; a stranger or a bot flooding the channel; the bot added to a group the owner did not intend; a message that tries to instruct an agent; the cost of a channel left open. Mitigations are in 3.2 to 3.7 and in the intake's signature, replay and size checks. This RFC records the target baseline only.

## 6. Non-goals

No credential before acceptance. No change to Iranian-lane behaviour or to Iranian providers. No new page scripts. No client-specific provider baked into the kernel.

## 7. Questions for the founder (answered, see section 8)

1. Telegram: one bot per site, owned by the operator (3.1 A)?
2. Meta: each client's own business account (3.1 B), and will you start the business verification now, since it has lead time?
3. Secrets: the existing root-only file mechanism first, the encrypted store later (3.2)?
4. Telegram by polling from the site's own process (3.4)?
5. Which site is first? The default is the first foreign-lane client's site.
6. May owner-alert generalisation (T0) be a core change with your label, or should Telegram alerts wait?

## 8. The founder's answers (2026-12-22)

1. **Telegram bot:** one bot per site, owned by the operator, handed to the client on request.
2. **Meta:** each client's own business account, the operator as partner. The business verification should start now.
3. **Secrets:** the existing root-only file mechanism first; the encrypted store later as its own change.
4. **Receiving:** not polling. Event-driven in both directions: webhooks to receive, the site's interface and adapters to send. This replaces the polling recommendation in 3.4.
5. **First users:** the founder's own sites first (karbaft, aiautobiz, houshkar), acting on the founder's behalf, sending and receiving; then the first foreign client's site.
6. **Owner alerts (T0):** a core change; the founder applies the label himself.

## 9. The founder's own Iranian-lane brand sites (answered 2026-12-22)

The aiautobiz brand is in the foreign lane; karbaft.ir and houshkar.ir are Iranian-lane sites, and ADR 0029 says an Iranian site never loads or calls a foreign provider and that neither lane's critical path depends on the other. The founder chose: **a channel hub on the foreign host, plus a short amendment to ADR 0029.**

## 10. The hub on the foreign host, and the proposed ADR 0029 amendment

**The hub** is a small service on the foreign host, beside the sites. It owns the brand bots and Meta applications of the founder's own brands, receives their webhooks through the inbound intake, and sends through the same adapters.

**The bridge to an Iranian brand site** runs only through the control room, one event at a time:
- Inbound: the hub hands the verified event to the control room (an outbound call from the foreign host, as the agent already makes); the Iranian site fetches it from the control room. The Iranian site never opens a connection to the foreign host or to a foreign provider.
- Outbound: the Iranian site asks the control room to queue a send; the hub collects it on its next check-in as a signed command. A send command is a write verb, which the outbound agent does not carry today; it needs its own design and the founder's go.
- The bridge is best-effort with a time-to-live. If the foreign host or the control room is down, no Iranian page, form or login is affected. Events in transit are not kept past their time-to-live, and customer messages are not stored in the control room after delivery.

**Proposed amendment to ADR 0029** (to be accepted by the founder, then copied into the ADR):

> A foreign-lane host may run a channel hub for the operator's own Iranian-lane brand sites. An Iranian-lane site never calls a foreign provider. It exchanges events with the hub only through the control room, as a non-critical, best-effort bridge with a time-to-live. The bridge may fail without affecting any Iranian site's pages, forms or logins. Events are not kept past their time-to-live.

**Consequences:** a new write verb for the agent (own design); a small inbox in the control room for brand-site events; the hub's own slice after Telegram works for aiautobiz. Iranian customers' data rules and Bale stay as they are.
