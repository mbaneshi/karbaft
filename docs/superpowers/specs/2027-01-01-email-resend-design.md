# E-mail through Resend, for a foreign-lane site

**Status:** the founder approved F's shape; `[resend]` and `--email` on `user create-owner` are built. **Lane:** foreign only (ADR 0029). **Today:** the foreign lane has no e-mail; the owner's setup link goes out by SMS only, so a site cannot be handed over without an SMS provider.

## 1. First user, and why it does not go through the outbox
The setup link is made on the site by `karb user create-owner --setup-link` and must be written nowhere. E-mail keeps that rule: one recipient, one text, sent in the same call that holds the token. So for this first use **the outbox does not learn "e-mail".**

## 2. The shape (F's): the site sends its own link
A foreign site is made by `karb-provision` on its own host. The link is made there by the site's own command, and that command gets one option, `--email <address>`. The site sends with its own Resend key. The control room is not in the path, so there is **no `SiteRequest.email`** (ADR 0029, point 5), **no ADR exception**, and no `EmailProvider` or `with_email` yet. The only core-side addition for this step is a config block `[resend]` (`key_file`, `from`), refused at start unless the lane is foreign (same pattern as the foreign payment blocks in `config.rs`), with one test that an `iran` site with the block does not start. The owner's consent is already required to make the request; this mail is the one they asked for, so it needs no unsubscribe.

## 3. When the outbox does learn it (booking news, later)
`outbox.rs:37` lists channels with the capability each needs: add `("email", "email")` and one arm beside `168-173`. A row has `channel`, `recipient`, `body`, no subject: the first line of `body` is the subject, then a blank line (no schema change). Retries and back-off apply unchanged. Anything sent to a person who did not ask for it waits for a stored per-person "no", checked before the send. Not built here.

## 4. DNS (every write needs the founder's go; the exact records are handed over, never the key)
- This mail is ours, so `from` is **our own sending domain** (ready). The client's own subdomain is for their own news, later.
- Resend shows the records to copy exactly (Domains, then the domain's Records tab): DKIM and SPF, plus an MX or CNAME for the return path. Cloudflare: **proxy off** for any CNAME. Verification often takes 15 minutes, up to 72 hours. Then DMARC, starting with `p=none`.
- Until verified, Resend only delivers test mail to the account's own address.

## 5. If Resend does not answer
| What happens | The adapter says | The link send |
|---|---|---|
| connect fails, 5xx, 429 rate limit | `Unavailable` | `link_failed` for a person |
| timeout, broken answer, 409 "same message in flight" | `Unknown` (may have arrived) | not sent again by itself; the same `Idempotency-Key` makes the operator's retry safe for 24 h |
| 401, 403 restricted or suspended key | `Auth` | `link_failed`; one log line by kind |
| daily or monthly quota (429) | `Quota` | `link_failed`; resets at 00:00 UTC |
| 403 domain not verified, 400/422 bad field | `Rejected(name)` | `link_failed`; the name (never the text) is logged |
Nothing is retried on its own; the operator presses the existing "send the link again" button (spec 2026-12-22, #355). No body, address, token or key is ever logged.

## 6. Keys
The key is read from a key file (a bare name in the site's key directory, or `$CREDENTIALS_DIRECTORY/keys_<name>` under systemd), never from config text, settings, the repo or chat. Free plan: 3,000 mails a month, 100 a day, 10 requests a second, 3 domains, 1 webhook endpoint, 30 days of logs: far above one setup link per site build.

## 7. E-mail features: ours and theirs
The port will be provider-agnostic (the SMS pattern: one required `send`, optional methods with safe defaults, a failover sender, one shared contract test per provider), so Brevo or another provider is a new crate that passes the same tests. The rule: **transport features come from the provider; features that carry meaning stay in our core**, so a provider can be swapped without migrating anything.

| Resend feature | Our shape | When |
|---|---|---|
| Basic send | `Resend::send` (written), then the `EmailProvider` trait | now |
| Attachments | optional `attachments` on `Mail`; files come from our `files` store by reference | next, when a use needs it |
| Scheduling | optional method; the default sends at once | later (booking reminders) |
| Templates | **not used**: we render text and HTML ourselves and send them finished | skipped on purpose |
| Audiences and contacts | **not used**: our CRM is the one list of people and holds each person's "no" | skipped |
| Double opt-in | our own flow on the CRM (a confirm link, consent stored by us); only marketing mail needs it | later |
| Domains (create, verify) | a helper in `karb-provision`: create and verify a sending domain, print the DNS records to add; DNS writes still need the founder's go | after the first send works |
| Inbound webhooks (replies, bounces, complaints) | the existing `inbound` intake with an adapter that checks Resend's signature and normalises the event; bounces and complaints also feed the suppression list; attachments go to `files` | after sending |

## 8. What exists, and what waits
- **On `claude/email-resend`:** `crates/providers/resend` only: a library with its own `Resend::send` and `SendError`, no dependency on `karb-core`, plain `reqwest` (no redirects, a bounded answer, an http(s) base), and `tests/stub.rs` against a fake server. A cloud session built it and mended `Cargo.lock`.
- **Built after the founder's yes:** the `[resend]` block (`key_file`, `from`, and optionally `api_base`, `timeout_secs`) and `user create-owner --setup-link --email <address>`. A sent link is not printed; one that could not be sent is printed, with the kind of the error. The `Idempotency-Key` is a digest of the token. For the release note: an older program does not start on a config that has `[resend]`.
- **Not yet:** `--email` on relink (`user setup-link` is not in `dev`); `EmailProvider`, `EmailSender`, `with_email` and the outbox channel, which come later with their own yes.
- **Not now:** Brevo, sign-in codes, booking news.
