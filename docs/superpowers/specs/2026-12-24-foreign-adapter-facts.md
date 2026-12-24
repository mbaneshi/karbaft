# Spec: foreign provider adapters, the facts per provider (Stripe, ifthenpay, Telegram, Instagram, WhatsApp, OpenRouter)

**Status:** draft for review. Nothing here is built. **Decision owner:** the founder. **Related:** ADR 0029 (foreign lane), `2026-12-21-foreign-adapter-contracts.md` (the generic contracts: money type, payments v2, inbound intake), `2026-12-22-inbound-event-intake-design.md` (the intake that receives signed events), `2026-12-22-foreign-channels-credentials-and-relay-rfc.md` (credentials and relay).

## 1. Intent

The contracts spec says what a foreign adapter must look like. This spec says what each first provider actually does on the wire, as of 2026-12-24, taken from the providers' own documentation, so that each adapter is a small crate with no guessing. Each section ends with what we could **not** confirm; those lines are open questions to settle against a real test account before the adapter is called done, never assumptions to code around.

**Goals.** One section per provider: calls, credentials as configuration, how events are verified, limits that change behaviour, test plan. A build order.
**Non-goals.** Choosing a client's provider (ADR 0029 point 3: per client and per market). Changing any Iran-lane adapter. Core wiring of the config blocks (a separate, small core change after the current core hold).
**Anti-goals.** A secret in the repository, in a log or in an error text. A foreign adapter reachable from an `iran` site. A webhook that is trusted without its signature or key check.

## 2. Rules every adapter follows

- Plain HTTPS with `reqwest` (rustls), no vendor SDK. One crate per provider under `crates/providers/`, a `Debug` that hides the secret, errors that never quote a response body (it may echo personal data), a request timeout, and typed errors the existing contracts already define (`Unsupported`, `Unavailable`, `Auth`, `Rejected`).
- Credentials are configuration: a per-site config block that names a key file in the site's key folder (the existing `key_file = "..."` pattern), never an inline value. Test keys and live keys are different files.
- Inbound events go through the inbound intake (`/hooks/<provider>/<secret>`): the adapter supplies `verify` (signature or key check, account, event id, timestamp) and `parse`; the intake stores, de-duplicates and hands over a job. The handler must make its effect once per `(provider, account, event id)`.
- Tests run against a local fake server; no test touches the real service. Test keys in tests are made at run time.
- A provider that cannot do something answers `Unsupported`, never a silent success.

## 3. Payments

### 3.1 ifthenpay (first payment provider for the Portuguese market)
**What it is.** Portuguese payment service: MB WAY, Multibanco references, cards and Pay by Link, refunds.
**Credentials (config):** backoffice key (refunds), MB WAY key, Multibanco key (or entity and sub-entity), gateway key (`ITPG-` prefix). Keys come from a contract with the provider; there is no public sandbox, a test account is requested from support.
**Calls (confirmed from the documentation pages we could read):**
- MB WAY: start a request with the MB WAY key, an order id (max 15 characters), the amount, the phone as `351#912345678`; the response holds a request id that must be stored. The customer has 4 minutes to approve in the app. Status codes: `000` paid, `020` refused by the customer, `101` expired, `122` cancelled. A status read takes the key and the request id and is rate limited, so no tight polling.
- Multibanco: a dynamic reference request with the Multibanco key, an order id (max 25), the amount and an optional `expiryDays` (omitted: never expires); response: entity (5 digits), reference (9 digits), expiry date, request id.
- Pay by Link / hosted checkout: `POST https://api.ifthenpay.com/gateway/pinpay/<GATEWAY_KEY>` with an id (max 15), the amount, the language and the success, error and cancel return addresses; response: a pin code and a redirect address. A simple checkout address (`gateway.ifthenpay.com/?token=...`) needs no API call.
- Refund: `POST https://ifthenpay.com/api/endpoint/payments/refund` with the backoffice key, the request id and the amount; result code `1` done, `0` failed, `-1` insufficient funds. The help pages say MB WAY and cards; no API refund for Multibanco was found.
**Events.**
- Callback: GET to our address, success only, activated by asking the provider (address max 300 characters). Query parameters: `key` (the shared anti-phishing key, max 50 characters), `orderId`, `amount`, `requestId`, `payment_datetime` (and `entity`, `reference` for Multibanco). We answer HTTP 200. Retries: 13 attempts (first 8 every 5 minutes, then hourly).
- MB WAY also supports a per-request `notificationUrl` (POST JSON, once) with headers `X-Ifthenpay-Event-Id` and `X-Ifthenpay-Signature`: HMAC-SHA256 of `orderId + amount + requestId` (concatenated, no separators) keyed with the MB WAY key. The body has no order id or amount, so the handler looks the payment up by request id.
- The shared key in a query string is a weak check on its own: the intake route's secret path plus the key, constant-time compare, and a re-read of the payment status through the status call before a payment is marked paid.
**Mapping.** `request_money` (EUR) starts MB WAY, a Multibanco reference or a checkout address; `verify_money` and `inquire` use the status call; `refund` uses the refund call and answers `Unsupported` for a method without one; `parse_event` handles both callback forms.
**Not confirmed (settle with a test account):** the exact current v2 endpoint addresses and response schemas (the reference pages did not render for our reader; the provider ships a Postman collection that gives them), whether the callback verifies anything beyond the shared key, fees, company and bank prerequisites, rate limits, Multibanco refunds, whether the webhook tester simulates payments.

### 3.2 Stripe (optional per client; not first)
Hosted Checkout fits the payment contract v2 exactly: no card data reaches us. Whether a given client may use it is that client's own eligibility check with the provider; the adapter is generic and no site gets it unless its configuration lists it.
**Credentials (config):** secret key file (`sk_test_` or `sk_live_`, or a restricted `rk_live_`), webhook signing secret file (`whsec_`). Live keys stay refused unless the site explicitly allows live mode (as the existing storefront rule does).
**Calls.** `POST https://api.stripe.com/v1/checkout/sessions`, form-encoded, `Authorization: Bearer <key>`, with `mode=payment`, `line_items[0][price_data][currency|unit_amount|product_data][name]`, `line_items[0][quantity]`, `success_url`, optional `cancel_url`, `client_reference_id` (our order reference, max 200 characters), `expires_at` (30 minutes to 24 hours). `Idempotency-Key` header on every POST (max 255 characters; stored at least 24 hours; same key with different parameters is an error). Pin a `Stripe-Version` header and create the webhook endpoint with the same version. Read a session with `GET /v1/checkout/sessions/{id}`: `status` (`open`, `complete`, `expired`) and `payment_status` (`paid`, `unpaid`, `no_payment_required`); fulfil only on `paid`. Refund: `POST /v1/refunds` with `payment_intent`, optional `amount` (minor units; partial refunds repeatable up to the original amount).
**Portuguese methods.** MB WAY: EUR only, 0.50 to 5,000 EUR, business-to-consumer only, the customer approves within 4 minutes, result asynchronous, refundable for 1 year. Multibanco: EUR only, 0.50 to 99,999 EUR, a voucher valid 7 days, **not** redirected to `success_url` (the customer lands on a Stripe-hosted voucher page), refundable for 456 days. Both are asked for through Dashboard-enabled dynamic payment methods or the `allowed_payment_method_types[]` filter (`mb_way`, `multibanco`).
**Events.** Header `Stripe-Signature: t=<ts>,v1=<hex>[,v1=...]`. Verify: HMAC-SHA256 over `timestamp + "." + raw body` with the endpoint secret, constant-time compare against every `v1`, then a 300-second tolerance (never 0). Accept unknown entries. Events: `checkout.session.completed` (for Multibanco this means the voucher was issued, not paid), `checkout.session.async_payment_succeeded` (fulfil), `checkout.session.async_payment_failed`, and `refund.updated` / `refund.failed`. Event id `evt_...` is the de-duplication key; also de-duplicate on `data.object.id` plus `type`, because two events can describe one thing. Delivery order is not guaranteed. Live retries run up to 3 days; any non-2xx or a redirect counts as failure. Rate limit: 100 requests per second live, 25 in test, 25 per endpoint.
**Test.** Test cards (`4242...`), Multibanco outcomes by the entered email (`succeed_immediately@x`, `expire_immediately@x`, ...), MB WAY outcomes by phone number (`+351911111112` succeeds after about 30 seconds, `...113` to `...116` fail in different ways).
**Not confirmed:** `checkout.session.expired` and `charge.refunded` on a read page; tax behaviour for Portugal (`automatic_tax`); the order of events for MB WAY.

## 4. Messaging

### 4.1 Telegram (sending, beside the inbound adapter that exists)
A separate adapter; Telegram is **not** added to the generic sender list.
**Credentials (config):** bot token file; for inbound, the secret token (already in the inbound adapter).
**Calls.** `https://api.telegram.org/bot<token>/sendMessage` with `chat_id` and `text` (1 to 4096 characters); `sendDocument` (multipart upload up to 50 MB; a backup or report fits). Escape `parse_mode` input (MarkdownV2 reserves `_ * [ ] ( ) ~ ` > # + - = | { } . !`) or send plain text. Errors: `{ok:false, description, error_code, parameters:{retry_after}}`; honour `retry_after`.
**Limits.** About 1 message per second per chat, 20 per minute in a group, about 30 per second overall. Chat ids need `i64`.
**Webhook.** `setWebhook` with `url`, `secret_token` (1 to 256 characters of `A-Z a-z 0-9 _ -`, sent in `X-Telegram-Bot-Api-Secret-Token`), `allowed_updates`. Ports 443, 80, 88, 8443, TLS 1.2 or higher. Undelivered updates are kept at most 24 hours. `update_id` rises by one and is the order and de-duplication key.
**Not confirmed:** the rule that a bot may only write to people who started it (not stated outright on the official page), webhook retry count and timeout, the exact 429 mapping.

### 4.2 Instagram (sending, beside the inbound adapter)
**Credentials (config):** Instagram user access token file (long-lived, 60 days, refreshed with `GET graph.instagram.com/refresh_access_token?grant_type=ig_refresh_token`, token at least 24 hours old; an unrefreshed 60-day token is lost), app secret file (webhook signature), verify token (handshake).
**Calls.** `POST https://graph.instagram.com/<version>/<IG_ID or me>/messages`, `Authorization: Bearer`, body `{"recipient":{"id":"<IGSID>"},"message":{"text":"..."}}`; reply only after the person wrote first: 24-hour window (up to 7 days after a Click-to-Direct ad; a separate human-agent window exists); text up to 1000 bytes; images 8 MB, audio, video, PDF 25 MB. Permissions: `instagram_business_basic`, `instagram_business_manage_messages`.
**Events.** Handshake: GET with `hub.mode`, `hub.verify_token`, `hub.challenge`; answer 200 with the challenge. Signature: `X-Hub-Signature-256: sha256=<hmac>` over the raw body with the app secret. Retries for 36 hours, batches of up to 1,000 updates (not guaranteed), no history API. Payload: `entry[].id` is our account, `messaging[].message.mid` is the event id, `sender.id` is the person. Our own sent messages come back as echoes (`is_echo`): drop them.
**Access.** An app that serves only accounts the app owner manages uses standard access with no App Review; an app that serves other businesses needs App Review for each permission and business verification.
**Not confirmed:** rate limits, the human-agent parameter name, the permission matrix for the `messages` field, whether a test account gets live webhooks while the app is not live, the short-lived token lifetime, the newest Graph version.

### 4.3 WhatsApp (official Cloud API; the unofficial bridge stays limited to the founder's own number)
**Credentials (config):** system-user token file (permissions `business_management`, `whatsapp_business_management`, `whatsapp_business_messaging`), phone number id, app secret file.
**Calls.** `POST https://graph.facebook.com/<version>/<PHONE_NUMBER_ID>/messages` with `{"messaging_product":"whatsapp","to":"+<number>","type":"text","text":{"body":"..."}}`; 200 means accepted, not delivered (statuses come by webhook). Free text only inside the 24-hour window that each user message reopens; outside it, approved templates (marketing, utility, authentication) priced per delivered message by category and country. The recipient must have opted in.
**Events.** Same handshake and signature as Instagram; retries for 7 days. Payload: `entry[].changes[].value.metadata.phone_number_id` is the receiving number (the account), `messages[].id` (`wamid...`) the event id; `statuses[]` carry delivery and pricing.
**Policy.** WhatsApp states that unofficial clients and bulk automation outside the Business Platform violate its terms and can lead to a ban. The bridge is for the founder's own number only; a client's number always uses the Cloud API.
**Not confirmed:** current price rates, business verification steps, sandbox limits, whether a never-expiring token exists.

## 5. AI: OpenRouter
OpenRouter speaks the OpenAI chat-completions format at `https://openrouter.ai/api/v1/chat/completions` with `Authorization: Bearer`, so the existing `openai_compat` provider is expected to serve it by configuration alone: `api_base`, `model` (for example `vendor/model`), and a key file. To be verified with one real call; an adapter crate is written only if something does not fit.
**Per-request privacy:** `provider.zdr: true` and `provider.data_collection: "deny"` restrict routing to providers that do not keep or train on prompts; a site holding client data sets both. Fallback models through the `models` array; the response `model` field names the one used (and billed). Errors are `{error:{code,message}}` with the HTTP status equal to `code` (402 means no credit, 429 rate limit, 502 and 503 provider trouble); an error can also arrive inside a 200 stream. `GET /api/v1/key` shows a key's limit and usage; a spend limit per key is set when the key is created (creation by API needs a management key). Provider prices pass through; a 5.5% fee applies to card credit purchases (official FAQ).
**Not confirmed:** key expiry fields, whether an ordinary key is shown only once, the dashboard route for a limited key.

## 6. Approaches

| | What | Trade-off |
|---|---|---|
| **A. One crate per provider, config blocks wired in one small core change** (recommended) | New crates implement the existing contracts; one core change adds the config blocks. | Adapters can be built and tested now with no core edit; the wiring waits for the core hold. |
| B. Add each provider's config block with its own core change | Same crates, wiring per provider. | More core churn, more line-budget claims. |
| C. A relay service in front of all providers | Sites talk to one internal API. | A new always-on service holding every client's secrets; the contracts spec already limits this to providers with one callback address. |

## 7. Build order

1. ifthenpay payments (needs its Postman collection and a test account to close the unconfirmed list first).
2. Telegram sending.
3. Instagram sending, then official WhatsApp sending.
4. OpenRouter check by configuration; Stripe when a client's contract asks for it.
5. Core wiring of the config blocks (one PR), with its line-budget claim.

Each adapter: its own issue and draft PR, fake-server tests, a contract-suite run, and a short operator note for the keys it needs.

## 8. Open decisions for the founder

- Which provider's account comes first (ifthenpay needs a Portuguese company and a contract, so the operator there applies for it).
- Whether Stripe is written now (documented option) or only when a client asks.
- Whether the first sending adapter after payments is Telegram (founder's own alerts and backups) or Instagram.
