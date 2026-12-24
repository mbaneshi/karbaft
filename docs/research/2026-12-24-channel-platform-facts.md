# Messaging channel platform facts (checked 2026-12-24)

Research note for `docs/superpowers/specs/2026-12-24-channels-module-design.md`. Facts from the providers' own documentation, fetched 2026-12-24 by a research agent; anything not confirmed from a primary source is marked UNVERIFIED. Re-check before building each adapter.

## WhatsApp Business Platform (Cloud API)
- Businesses in Iran are not eligible, and WhatsApp users in Iran are not eligible to receive Business Platform messages. https://developers.facebook.com/documentation/business-messaging/whatsapp/support
- Receive by webhooks only (app in Live mode, payloads up to 3 MB, retries up to 7 days, mTLS supported). https://developers.facebook.com/docs/whatsapp/cloud-api/guides/set-up-webhooks
- Statuses sent, delivered, read, played, failed; keep the furthest status (late webhooks arrive).
- 24-hour customer service window; outside it only approved templates to opted-in users. Messaging limits 250 → 2,000 → 10,000 → 100,000 → unlimited unique users per 24 h. https://developers.facebook.com/docs/whatsapp/messaging-limits
- Per-message pricing since 2025-07-01; service messages charged beyond 1,000 free per number per month from 2026-10-01. https://developers.facebook.com/docs/whatsapp/pricing
- Verification handshake details (`hub.challenge`, `X-Hub-Signature-256`): UNVERIFIED on the fetched pages.

## Instagram Messaging (Instagram API with Instagram Login)
- Professional account; permissions `instagram_business_basic`, `instagram_business_manage_messages`; Advanced Access (app review) for accounts you do not own. https://developers.facebook.com/docs/instagram-platform/instagram-api-with-instagram-login/messaging-api
- User must message first; 24-hour window (7 days from Click-to-Direct ads; a 7-day human-agent window, tag name UNVERIFIED).
- Webhooks: messages, postbacks, seen, reactions, referrals, optins. Text up to 1,000 bytes. Rate limits UNVERIFIED.
- Iran-specific clause in Meta Platform Terms: not found; business verification for an Iranian entity likely impossible (UNVERIFIED).

## Telegram Bot API (version 10.5, 2026-11-22)
- `getUpdates` or `setWebhook`, not both. Webhook HTTPS on 443/80/88/8443, `X-Telegram-Bot-Api-Secret-Token`. Updates kept 24 h. https://core.telegram.org/bots/api , https://core.telegram.org/bots/faq
- Bots cannot start conversations. https://core.telegram.org/bots
- Limits: about 1 msg/s per chat, 20/min per group, about 30/s broadcast.
- Filtered in Iran: reach through the foreign host.

## Bale Bot API
- `https://tapi.bale.ai/bot<token>/METHOD`, "based on the Telegram Bot API with minor changes". https://docs.bale.ai/
- `getUpdates` or `setWebhook` (ports 443 or 88), `deleteWebhook`, `getWebhookInfo`; updates kept 24 h, last 2,000.
- Text, media, keyboards, edit/delete; invoices through the Bale wallet.
- Business API: paid per message, private chats only, only users who already started the bot. Safir bulk service: UNVERIFIED.
- A webhook secret header like Telegram's `secret_token`: UNVERIFIED for Bale (not shown in the docs; `docs/runbooks/bale-hub-live-probe.md` has empty setWebhook rows). Test on a throwaway bot.
- No delivery receipts documented. Reachable directly from Iran.

## SMS Gateway for Android (capcom6)
- Latest stable v1.80.3 (2026-12-22); the s22 runs v1.75.0. https://github.com/capcom6/android-sms-gateway/releases
- Local server: Basic Auth, `POST /message` with `textMessage` and `phoneNumbers`, Swagger at `/docs`. https://docs.sms-gate.app/getting-started/local-server/
- States Pending, Processed, Sent, Delivered (with `withDeliveryReport`), Failed; do not blindly retry a Processed message. https://docs.sms-gate.app/features/status-tracking/
- Webhooks `sms:received`, `sms:sent`, `sms:delivered`, `sms:failed` and others; register with `POST /webhooks {url, event}`; signed `X-Signature` = HMAC-SHA256(body + `X-Timestamp`), ±5 min; retries with backoff about 2 days. In local mode plain HTTP only to `127.0.0.1`; other addresses need HTTPS with a trusted certificate. https://docs.sms-gate.app/features/webhooks/

## Kavenegar
- `sms/send.json` (200 recipients), `localid` against duplicates, `sms/status.json` (500 ids; status kept 48 h; 10 delivered, 11 undelivered, 14 blocked by opt-out). https://kavenegar.com/rest.html
- Receive: `sms/receive.json` (100 unread per call), `sms/inboxpaged.json`; callback URLs per line exist but the payload format is UNVERIFIED.
- Blacklist API; numbers blocked through «لغو ۱۱» cannot be removed by API.

## Iranian rules for advertising SMS (secondary sources)
- Prior consent required (regulator decision 270-3); «لغو ۱۱» on service-number messages; operators apply cancellation within 72 h. https://www.zoomit.ir/tech-iran/472101-block-sms-ads-iran-regulator/ , https://www.entekhab.ir/fa/news/950199
- Night-time sending ban: UNVERIFIED. Operator blocking of personal SIMs used for bulk: UNVERIFIED as a written rule.
