# Karbaft on Android: a separate phone app — design

**Status: draft for the founder's approval. Nothing is built.** Recorded 2026-12-17 (second version: the first treated the app as a dashboard client; this one is written after reading the roadmap, the open issues and the holds). Choices marked *(my call)* are open to correction.

**Boxes:** a new client outside the three boxes (own repo, own release cycle), plus engine changes (see *Server changes*). **Folds together:** #337 (companion app: SMS gateway, notification capture), #342 (owner app, release on Cafe Bazaar and Myket) and the phone side of #344 / #380 / #381 (personal assistant). It does not replace them; it is the design they share. **Builds on:** ADR 0006, 0007, 0014, 0015, 0016, 0019, 0025; #318 (smsgate), #356 (SMS reliability), phone-code sign-in (#192).

## Why a separate app, in the founder's words

The founder asked for an Android app for three reasons: **to show off** what Karbaft does well (AI, SMS, payment), **to help marketing**, and **to give individuals an assistant**. "Not urgent, just thinking."

A web dashboard in a wrapper would serve none of those well. A phone has things a browser and a Bale chat cannot give: its own SIM, a notification the owner actually feels, the camera, the contacts, the microphone. So the app is **its own product with its own identity, talking to Karbaft only through the `/v1` API**. That matches how the control room already treats sites (API only), and it lets the app ship on the stores' schedule, not the engine's.

## Where it sits in the plan (what is going on now)

- **Order of work (FD-42):** stabilise → industry packs → automated provisioning (founder's demos first) → AI. The visitor-to-customer lanes (FD-43) are in flight. Founder priorities of 2026-12-14 (#345): P1 SMS live and payment; P2 phone sign-in, SMS log, "nobody is alerted" warning; P3 customer portal. **"Later" on that list:** the Bazaar/Myket app #342 and the companion app #337.
- **Holds:** #380, #381, #377, #378 and #198 wait until the founder settles UI, AI and rebranding. The brand question (Karbaft vs Houshkar for individuals) is therefore **open**, and it decides the app's name, icon and store listing.
- **Roadmap rule:** a capability leaves `parked` only when a real consumer names it, and "automate only what proved repetitive by hand".

**So this spec is design only.** It does not move the app ahead of #345. It exists so that when the slot opens, the answer is ready and consistent.

## The one real consumer today

The founder's phone is already **production infrastructure**: smsgate runs the "SMS Gateway for Android" app on it with its own SIM. It has already hurt twice:

- On 2026-12-14 the first real demo's setup-link SMS failed. The phone was asleep, and Android allows only **one VPN at a time** while the phone also ran Tailscale (#356).
- An earlier deployment of the same app **failed unnoticed for weeks** (#318).

An in-house app fixes the cause, not the symptom: the phone **dials out** to the site (no WireGuard or Tailscale on the phone), sends a heartbeat, and the site knows within a minute when it goes quiet. That is the evidence-backed first slice, and it is dogfooding: the founder's own phone is the first user.

## Goals, non-goals, anti-goals

**Goals**

1. **Gateway:** the phone sends the business's SMS (codes, setup links, reminders, alerts) from its own SIM, with a heartbeat the server watches. Replaces the third-party app.
2. **Owner companion:** alerts the owner feels, one list of approvals (approve, edit, reject in a tap), quick reply, site status.
3. **Show-off:** pair a phone to a demo site by QR, and it buzzes in the prospect's hand when a lead arrives. A built-in demo mode needs no real site.
4. **Personal assistant shell:** an individual is a "business of one" (#344): the same account, sign-in, SMS and prepaid wallet. The app's shell can host that assistant when the hold lifts, without a rewrite.
5. Works on a weak or cut connection; no Google services needed.

**Non-goals (v1)**

- No iOS. iOS cannot read SMS or other apps' notifications, nor send SMS in the background (#337), and the Iranian App Store route is undecided (#342); an installable web app is the likely iOS answer.
- No per-business white-label builds (#337 says later).
- No replacement of the dashboard: settings, analytics and modules stay on the web.
- No scraping of any platform. Capture only reads what arrives on the owner's own device (#337, `integrations.csv`).

**Anti-goals** (a failure even if it works)

- Business logic in the app. The server decides; the app sends typed Commands (ADR 0006).
- A gateway that goes silent without anyone knowing.
- Capturing customer messages without per-source opt-in, a visible on/off and a log (customer data is personal data).
- Depending on Google Play or Google push to function.

## Capabilities, in order

| # | Capability | Android-only? | Evidence / source |
|---|---|---|---|
| 1 | SMS gateway with dial-out + heartbeat | yes | #318, #355, #356 (real failures) |
| 2 | Owner alerts and quick reply | no, but best native | #342, owner-alerts spec |
| 3 | One approvals list (approve, edit, reject) | no | ADR 0025, #382 |
| 4 | QR pairing and demo mode | no | #340 (demos), founder's marketing aim |
| 5 | Voice to command in Persian | no | #359 (AvalAI multimodal) |
| 6 | Opt-in capture: bank SMS to wallet and invoices, customer SMS and notifications to inbox | yes | #337, #338, #324 |
| 7 | Camera: receipts and invoices | no | #334 |
| 8 | Contacts import to CRM | no | #331 |
| 9 | Personal assistant (chat, Today, memory) | no | #344, #380 (on hold) |

Items 1 to 4 are the first release. 5 to 8 each need their own small design; 9 waits for the hold.

## Architecture

**Thin client over `/v1`.** Every action is a typed Command; the server's Policy decides. The app holds no rules of its own.

**Dial-out transport** *(my call, to be settled in the RFC #337 asks for)*: the app keeps one authenticated outbound connection to the site (a long-lived request or WebSocket, with periodic fallback sync). The server queues SMS jobs in the existing **outbox**; the app pulls them, sends, and reports delivery. This needs no inbound path to the phone, so it works behind mobile NAT and needs no VPN. A `phone` SMS provider kind joins the failover order beside smsgate and Kavenegar, and both smsgate and the new kind keep the existing safeguards (daily cap, cooldown, silent-gateway alarm).

**Pairing and tokens.** A dashboard page shows a QR; the phone scans it to pair as a **device** of one user on one instance. Bearer token per device, stored hashed on the server, revocable from the dashboard, kept in Android Keystore on the phone. Pairing is per instance (ADR 0014), which fits the "business of one" model: a person's own instance is just another instance.

**Offline and sync.** Room (local SQLite) holds the working set. The server stays authoritative (ADR 0015). Queued writes carry client-made UUIDv7 ids (ADR 0001), so retries are idempotent and an effect happens once. No CRDTs (deferred by ADR 0015).

**Approvals.** One list of engine approvals and changesets, served by one server endpoint (#382 names "one approval list" as a gap; the app must not invent its own merge). Approving runs the command **as the approving person** (ADR 0025). Kill switches (`pause_agents`, `hold_outbox`) refuse approving with `approval.held`, which the app explains. Approvals expire (`approval_ttl_hours`), and an already-applied effect counts as approved.

**Contract-driven.** Kotlin models are generated from the API schema (ADR 0007) so the Rust struct stays the source of truth. *Open: the server may not emit a machine-readable schema yet (a first search found none).*

**Localization is display only** (principle 5): stored UTC, integer rial, cleaned Persian; Jalali dates, toman and Persian digits only in the UI layer. Design tokens (Rangnameh, ADR 0021) export to a Material 3 theme; RTL and Vazirmatn are the defaults, vendored, no foreign CDN.

**Technology** *(my call)*: Kotlin, Jetpack Compose, Room, WorkManager plus a foreground service for the gateway, OkHttp. License to be decided (kernel is AGPL-3.0, API and themes Apache-2.0; store terms may constrain it).

## Notifications

Delivery order *(my call)*: the owner's linked **Bale chat** (official bot); the app's own dial-out connection while it is alive; **SMS** for critical events; optional Google push, never required. The app must not promise instant push. Battery-friendly design is a requirement, not polish.

## Permissions and privacy

| Permission | Enables | Rule |
|---|---|---|
| Send SMS | gateway | per-device, visible daily cap, heartbeat |
| Notification listener | capture | opt-in per source, on/off visible, log of what was captured |
| Read SMS (bank) | payments to wallet and invoices | opt-in, redaction before any AI call |
| Camera, microphone, contacts | items 5, 7, 8 | asked at the moment of use |

Captured customer data follows the repo rules: retention, audit on export, redaction before AI. Stores may restrict SMS permissions (Google does for Play; **Cafe Bazaar and Myket policies are unverified**). A signed APK from the karbaft server is the fallback distribution, with its own update and trust cost.

## Server changes (each is `core-change` or its own issue)

1. **Bearer-token auth for devices** (today only the `karb_session` cookie).
2. **Device pairing** (QR) and a devices page in the dashboard, with revoke.
3. **`phone` SMS provider kind**, outbox pull/ack endpoints, and heartbeat with "last seen" in `karb status` and the dashboard (extends #356).
4. **A unified approvals read endpoint** (#382).
5. **A change feed** (`GET /v1/events?since=…`) from the event log (ADR 0005, 0015).
6. Schema export for client generation, if missing.

All additive under `/v1` (ADR 0007).

## Approaches considered

| | What | Verdict |
|---|---|---|
| **A. One native Android app, gateway first** *(recommended)* | Own repo. Release 1 is gateway + alerts + approvals + QR demo. Assistant shell later. | Solves a real, repeated failure first; every later capability reuses the same pairing, token and sync. |
| B. Installable web app (PWA) | Make the dashboard installable. | Cheap probe for the owner's loop and the likely iOS route, but cannot send SMS, listen to notifications or run a heartbeat. Not a substitute for the gateway. |
| C. Two apps: operator gateway and personal assistant | Split by audience. | Cleaner brand story, double the work. Decide after the brand decision; one codebase can still ship two flavours. |
| D. Keep using the third-party SMS app, add alerts via Bale only | No new app. | Cheapest, but leaves the single-VPN and silent-phone failures, and gives no show-off or assistant path. |

**Recommendation:** A, with B as an optional early probe for iOS. The founder has not chosen.

## Milestones

| M | What | Gate |
|---|---|---|
| M0 | RFC: transport, pairing, store vs direct APK, minimum first slice (the RFC #337 already asks for) | founder's approval; brand decision known |
| M1 | Gateway (dial-out, heartbeat, silent alarm) + owner alerts, on the founder's own phone | #345 P1 and P2 done |
| M2 | Approvals, quick reply, QR pairing, demo mode | M1 stable for two weeks |
| M3 | Voice, camera, contacts, one at a time | each has its own mini-design |
| M4 | Opt-in capture (bank SMS, notifications) | privacy review |
| M5 | Personal assistant shell | #380 hold lifted |

## What is left to the builder

Screens and navigation, sync batch sizes, voice provider (AvalAI first, local fallback per FD-21), crash reporting that works without foreign services, release signing and in-app update.

## Risks and unknowns

- **Founder time.** The visitor-to-customer path is the current focus; this app is "Later" in #345. The spec must not draw work away from it.
- **Store policy.** Bazaar and Myket rules for SMS permissions and for apps that send SMS are unverified; verify before promising a date.
- **Brand.** Name, icon and store page wait on the Karbaft/Houshkar decision.
- **One more thing to run.** A gateway the business depends on is production infrastructure: heartbeat, alarm and a spare phone (#356) are required from day one.
- **No schema export** may mean hand-written clients at first.

## Acceptance (first release, when approved)

- [ ] The founder's phone sends a site's SMS from its own SIM, with no VPN on the phone.
- [ ] Turning the phone's network off raises the "SMS failing since…" alarm within five minutes, on a channel that is not SMS, and it clears on recovery.
- [ ] A new lead reaches the owner on the phone within a minute.
- [ ] An engine approval appears in the app, is approved in one tap, and runs under the approver's context with `cause = engine:<run_id>:<step_no>`, exactly once even after a retry.
- [ ] A prospect's phone, paired to a demo site by QR, buzzes when the founder submits a lead.
