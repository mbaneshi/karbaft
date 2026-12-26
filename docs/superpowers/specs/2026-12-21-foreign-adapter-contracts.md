# Spec: foreign adapter contracts (money in any currency, inbound events, chat and card providers for the foreign lane)

**Status:** accepted by the founder on 2026-12-22 (answers in section 7). Nothing here is built. **Decision owner:** the founder. **Related:** ADR 0029 (foreign lane), `2026-12-20-foreign-host-as-second-arvanbox.md` (slice G5 "first foreign adapter(s) behind the contracts"), `2026-12-20-edge-contract-and-security-baseline.md` (inbound requests), `2026-12-17-foreign-lane-on-ger-rfc.md`, ADR 0024 (core changes need the founder's label).

> **Changed since (2026-12-27):** parts are in `dev`: money in any currency and payments version 2 (#748), the inbound event intake (#1376), and the ifthenpay and Stripe adapters with their config blocks (#1387; nothing switched on).

## 1. Intent

The founder's words (2026-12-21): the foreign host should be infrastructure for any business, with aiautobiz as the storefront, and the dashboard should wire chat, messaging and card payment for the founder's own sites and for clients, the way it does in Iran.

ADR 0029 says foreign providers sit "behind the same adapter contracts". Reading the contracts today, that sentence does not hold yet, and slice G5 would fail on its first provider:

- The payment contract is built for a redirect-and-verify gateway that deals in rial only.
- The messenger contract can send text and poll for updates. Foreign chat and business-messaging networks push events to a public address, carry templates, media and consent windows, and some allow only one callback address per application.
- There is no shared place where a signed event from a provider is received, checked, de-duplicated and handed to the right site.

This spec states the contracts a foreign adapter needs, so G5 is a plug-in and not a core rewrite.

## 2. Goals, non-goals, anti-goals

**Goals**
- One money type with a currency, used by payments, wallet and orders, so a foreign gateway is possible and Iran behaviour does not change.
- One inbound-event intake: signature check, replay protection, de-duplication, size and rate limits, then a job on the right site.
- A messenger contract that covers push events, templates, media and consent, with the Iran adapter still passing the same tests.
- Per-site provider credentials, and a test that an `iran` site can never enable a foreign adapter.
- A route for providers that allow a single callback address per application (a relay that fans events out to sites).

**Non-goals**
- Choosing the first client's card gateway, or any provider account. Providers are named per client, when a contract demands them (ADR 0029 point 3).
- The aiautobiz storefront site and how clients are billed (its own spec, slice F7 below).
- Changing any Iran adapter's behaviour.

**Anti-goals**
- A foreign provider reachable from an `iran` site, even by misconfiguration.
- A client's customers' data in the control room beyond status (ADR 0029 point 5).
- Provider secrets in the repository, in logs or in a backup shared across lanes.

## 3. Scope and starting point

- The payment contract takes an amount in rial, sends the payer to a gateway page, and checks the result when the payer returns (request, verify, inquire). The stored payment intent keeps the amount in rial.
- The messenger contract has `send(chat_id, text)` and `updates(offset)`: the sender polls. Bale is the only adapter.
- Inbound requests from providers have no common path.
- The control room has no host agent on the foreign host yet (G1), so provider setup is a configuration step done on the site, not a job.

## 4. Approaches

| | What | Trade-off |
|---|---|---|
| **A. Generalise in place** (recommended) | Add a currency-aware money type and new methods to the existing contracts. Iran adapters are adapted once and keep their tests. | One set of tests, one mental model. A core change in two places (payments, messenger), each needs the founder's label. |
| B. Parallel foreign contracts | New `ForeignPayment` and `ForeignMessenger` traits next to the Iran ones. | No core risk now, but two payment models in one kernel, two order flows, and every later feature (refunds, reports) is done twice. |
| C. Everything through a relay service | The host runs one relay that talks to every provider and gives sites a plain internal API. | Fewest provider details inside sites, but a new always-on service holding every client's secrets: a bigger blast radius than per-site credentials. |

Recommendation: **A**, with the relay of C **only for providers that give one callback address per application** (the Meta family). Per-site credentials and per-site intake for everything else.

## 5. Design

**Money.** A `Money { minor_units: i64, currency }` type (ISO 4217, minor units from the currency table). Rial stays a currency. Existing columns keep working: a migration adds `currency` with the default `IRR`, and Iran code paths read the same numbers. No float anywhere.

**Payments v2.** The contract keeps `request`, `verify` and `inquire`, and gains:
- `amount: Money` in place of `amount_rial`;
- a hosted-checkout shape (the provider returns a session address; the payer returns later or never);
- `refund(reference, amount)` with an idempotency key;
- `parse_event(headers, body) -> PaymentEvent`, used by the inbound intake, because for a card gateway the webhook, not the payer's return, is the source of truth for "paid".
The state machine (pending, paid, failed, refunded, partially refunded) is shared. A provider that cannot refund returns a typed "unsupported", never a silent success.

**Inbound intake.** One route family per site, `/hooks/<provider>/<site-secret-path>`, owned by core:
- the provider adapter supplies `verify(headers, raw_body) -> Verified`; the body is read once, raw, before any parsing, within a size cap;
- a replay window (provider timestamp) and a de-duplication table keyed by provider event id;
- per-route rate limit and a fast acknowledgement: the event is stored, a job does the work;
- unknown, unsigned or stale events get a plain refusal and a counter, never a stack trace;
- the client-address and header rules are the edge contract's (#663), not redefined here.

**Messenger v2.** `send` becomes `send(to, Message)` with `Message { text, template?, media?, reply_to? }`. New:
- `parse_event(headers, body) -> Vec<Inbound>` for pushed events, while `updates(offset)` stays for polling providers;
- `window(chat) -> Option<Expiry>` for networks that only allow free-form replies inside a consent window, and `requires_template(chat)`;
- an opt-in record per chat (who, when, how), written by core and checked before any outbound message that needs it.

**Credentials.** Per site and per provider, in the site's own database, encrypted with the site key, shown once, rotatable, and never in logs. A provider declares its `lane` in code (`iran`, `foreign`). Enabling a provider whose lane differs from the site's is refused at configuration time, and a test pins it for every adapter.

**Relay (only where needed).** A Meta-family application has one callback address. A small relay on the foreign host receives it, checks the signature, finds the site by the business-account id in the event, and forwards the verified event to that site's intake over the loopback. The relay holds the app secret and a routing table (account id to site), no client credentials and no message bodies at rest.

**Consent and tags.** Unchanged from ADR 0029 point 4. Adapters do not add page scripts.

**Observability.** Per provider and site: events received, verified, refused, duplicates, job latency, last success. Status only goes to the control room.

## 6. Slices (each one issue, one draft PR, the founder's go before anything touches a host)

| Slice | What | Acceptance | Core change? |
|---|---|---|---|
| F0 | This spec accepted; decisions in section 7 answered | Founder's answers recorded | no |
| F1 | `Money` and payments v2 with the Iran gateways adapted | All existing payment tests pass unchanged; new tests for currency and refund-unsupported | yes (label) |
| F2 | Inbound intake: verifier trait, replay window, de-duplication, limits | A fake provider drives signed, replayed, oversized and unsigned cases | yes (label) |
| F3 | Messenger v2 with Bale adapted; opt-in record | Bale tests unchanged; window and template cases covered by a fake | yes (label) |
| F4 | Telegram adapter (first foreign chat adapter), lane guard test | An `iran` site cannot enable it; a sandbox bot round-trips | no |
| F5 | One card-gateway adapter, in its test mode only, chosen by the first client's contract | Order to paid and refunded in test mode; webhook is the source of truth | no |
| F6 | Relay and the Meta-family adapters (WhatsApp, Instagram), after their own short RFC on provider choice and cost | Events for two sites routed to the right one | no |
| F7 | aiautobiz storefront site and client billing | Its own spec | later |

F4 and F5 need F2 (and F1, F3 respectively); F1, F2 and F3 can proceed in parallel and each needs the founder's own `core-change` label.

## 7. Decisions for the founder

Answered by the founder on 2026-12-22, all as recommended:

1. **Approach.** Generalise the contracts in place; Iran adapters are adapted once and keep their tests.
2. **First adapter.** Telegram first, then the card gateway, then the Meta family (WhatsApp, Instagram).
3. **Relay.** Accepted, only for providers that give one callback address per application. Everything else uses per-site intake and per-site credentials.
4. **Currencies.** Version 1 supports AED, USD and EUR (and keeps IRR for the Iran lane).

Consequence for the slices: F1 (`Money` and payments v2) starts with the currency table AED, USD, EUR and IRR. F1 to F3 are core changes and each still waits for the founder's own `core-change` label; F4 (Telegram) follows F2 and F3.

## 8. Risks

- Changing the payment and messenger contracts touches the Iran lane's critical path. Mitigation: F1 and F3 change no Iran behaviour and ship only with their existing tests green.
- A single bug in the intake affects every provider. Mitigation: one implementation, a fake-provider test matrix, and the edge contract's limits in front.
- Provider terms and account ownership vary by client and market. Mitigation: each client holds its own provider accounts, and no adapter is added before that client's contract names it.
- Template and consent rules of business-messaging networks change. Mitigation: they live in the adapter, behind the `window` and `requires_template` answers.

## 9. Left to the builder

The `Money` currency table and rounding rules; the exact route and secret-path format; the retry schedule for jobs fed by the intake; how the relay is packaged and supervised on the host; the shape of the opt-in record's storage.
