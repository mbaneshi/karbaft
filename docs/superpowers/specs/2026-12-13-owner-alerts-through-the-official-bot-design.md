# Owner alerts through the official Bale bot. Short design

**Status: draft for the founder's approval. Nothing is built.**
**Boxes:** 1 (engine: owner alerts, a bot route) and the hub. **Kernel change:** yes (`notify::owner` and one outbox channel), so the build PR needs the `core-change` label. **Builds on:** `docs/superpowers/specs/2026-12-09-bale-hub-and-ai-observability-design.md` (FD-30: one shared bot, a thin hub, sites reached only through their API).

## Intent

When a visitor leaves a request on a site (a lead, a purchase request), the owner must hear about it at once. Today the alert reaches the owner only on a site with its **own** Bale bot, or by SMS. karbaft.ir and every site on the shared official bot have neither, so the alert sits unsent; the dashboard's notifications page says "soon".

The owner has already connected their Bale chat to the site (Account → «اتصال به گفتگو») to talk to the assistant. The same chat should carry the site's alerts.

## Goals, non-goals, anti-goals

- **Goals.** An owner whose chat is linked gets each alert in that Bale chat within a minute, with no setup beyond the link they already made. An alert is sent at most once. A site whose hub is down loses nothing: alerts wait and go out when it is back. SMS (when set up) keeps working alongside.
- **Non-goals.** Alerts to staff other than the owner; alerts to customers; rich messages or buttons; Telegram.
- **Anti-goals.** The hub reading a site's database. A site opening a connection to the hub (sites stay reachable only through their API, and the hub stays a client). Any phone number or message text in an alert (the alert carries the requester's name and, for a purchase, the product, as today).

## Approaches

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| A | The site pushes each alert to the hub | Fast. The hub must open a listening port and sites must hold a hub credential: a new inbound surface on the hub. | Rejected |
| B | **The hub collects alerts from each site** over the link it already holds | The hub already calls each site over loopback with a per-link token; one more read and one acknowledge. Delay is the poll interval (20 s). | **Proposed** |
| C | Each site gets its own bot | Works today. A bot per customer to create and keep; against FD-30. | Rejected |

## Design (B)

1. **Site, engine.** `notify::owner` gains a third channel: when the site has no own-bot chat id, it queues the alert on channel `chat` addressed to the owner account, but only if that account has a live chat link. The outbox worker never sends `chat` rows itself; they wait to be collected.
2. **Site, routes** (Bearer bot token, as `/v1/bot/chat`):
   - `GET /v1/bot/notices`: up to 20 pending `chat` alerts for the link's user, oldest first, as `{id, text}`.
   - `POST /v1/bot/notices/{id}/sent`: marks one sent. Idempotent, and only for that user's own rows.
   - A token whose user is not the addressee sees nothing. A revoked or expired link gets 401, as today.
3. **Hub.** Every 20 s, for each active link, fetch notices, send each with `sendMessage` to that Bale user's private chat, then mark it sent. If Bale refuses a message, leave it pending and retry on the next round; after 24 h it is marked failed and shows in the dashboard's failed messages («پیام‌های ناموفق»), like any outbox failure. If a link is answered with 401, mark it revoked and stop (the user is asked for a new code, as today).
4. **Dashboard.** The notifications page says alerts come to the chat linked in Account, and shows whether that link is live. The SMS field stays, already fixed separately.
5. **Order with other channels.** One alert queues on every channel that is set up (own-bot chat, `chat`, SMS), exactly as `owner()` does now for two.

## Security and privacy

- The hub learns only alert text, which it would see anyway if the owner forwarded it. It already holds the per-link tokens.
- Alert text rules are unchanged: a name and a product name, never a phone number or a message.
- Collection is scoped to the token's own user and to `chat` rows; a site never lists another user's alerts.
- The new routes join the bot routes' rate limit.

## Acceptance

1. A lead on a site with a linked owner chat reaches that Bale chat within a minute, once, through the shared bot (end-to-end test with the hub's fake Bale and fake site).
2. With the hub stopped for an hour, alerts wait; on restart each is sent once.
3. A link for a non-owner user collects nothing.
4. A revoked link: the hub stops, and the alert stays queued until the owner links again.
5. A Bale refusal for 24 h leaves the alert in the dashboard's failed messages.
6. No phone number or message text in any `chat` row (asserted).

## Decisions for the founder

1. Approve approach B (a kernel change, then the `core-change` label on its PR).
2. Accept a delay of up to about 20 seconds per alert.
