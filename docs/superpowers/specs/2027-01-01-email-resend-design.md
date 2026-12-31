# E-mail through Resend, for a foreign-lane site (one page)

**Status:** proposal, nothing in core or server is written. **For:** session 5, then the founder's "yes" to the new names in section 7. **Lane:** foreign only (ADR 0029). **Today's state:** the foreign lane has no e-mail; the owner's setup link goes out by SMS only (`crates/server/src/fleet/jobs.rs`), so a site cannot be handed over without an SMS provider.

## 1. First user, and why it does not go through the outbox
The setup link is sent straight through the SMS capability and "never through the outbox, so the token is never written anywhere" (`jobs.rs` header). E-mail keeps that rule: one `EmailSender` (the same failover shape as `SmsSender`), one recipient, one text, sent in the same call that holds the token. So for this first use **the outbox does not learn "e-mail" at all.**

## 2. When the outbox does learn it (booking news, later)
`outbox.rs:37` lists channels with the capability each needs: add `("email", "email")` and one arm beside `168-173`. An outbox row has `channel`, `recipient`, `body` and no subject. Proposal (no schema change): the first line of `body` is the subject, then a blank line, then the text. Retries, back-off (30 s to 6 h, 6 attempts), the pause after silence and the "credentials rejected" wait all apply unchanged. Later work, not part of this step.

## 3. Where the owner's e-mail comes from
`SiteRequest` (module `fleet`) holds only `phone`, required. Add an optional `email` (a stored shape: a field a release adds must be read before it is written, `STORED_SHAPES.md`). The link goes by e-mail when the request has one and the site's lane is foreign, otherwise by SMS as today. The owner's consent ("agreed to the terms and to being contacted", already required to make the request) is the gate for both. **A person's "no":** this mail is the one they asked for (their own setup link), so no unsubscribe is needed; any later mail that is not asked for (booking news, anything to a visitor) waits for a stored per-person "no" that is checked before the send. That rule is not built here.

## 4. Shut in the Iran lane
Same pattern as the payment blocks (`config.rs`, "foreign payment blocks exist only on a foreign-lane site"): a `[resend]` block in the site config is refused at start unless `lane = "foreign"`, and no e-mail capability is registered otherwise. One test pins that an `iran` site with the block does not start, and that its `Capabilities` has no e-mail sender.
**Open point for the founder, not mine to settle:** ADR 0029 puts the control room in Iran, and `jobs.rs` runs in the control room. A control room that calls Resend breaks "no lane calls the other's service" and may not reach Resend at all. Three ways: (a) the foreign lane gets its own control room abroad; (b) the *site* on the foreign host sends the link itself (the token then never reaches the Iran side; costs one more step in the job runner and an ADR 0020 verb); (c) an ADR exception for this one call. My lean (a judgement): (b).

## 5. DNS (every write needs the founder's go; I hand the exact records, not the key)
- Send from a **subdomain** of the client's domain (Resend advises it, for reputation), for example `mail.<domain>`. A `from` on another domain is refused (403).
- In Resend's dashboard (Domains, then the domain's Records tab) Resend shows the records to copy exactly: DKIM and SPF as TXT, plus an MX or CNAME for the return path (default `send.`). Cloudflare: **proxy off** for any CNAME.
- Verification often takes 15 minutes, up to 72 hours. Then add DMARC (start with `p=none`, reports to a mailbox we read).
- Until verified, Resend only delivers test mail to the account's own address.

## 6. If Resend does not answer
| What happens | The adapter says | The link send |
|---|---|---|
| connect fails, 5xx, 429 rate limit | `Unavailable` | next provider if any, else `link_failed` for a person |
| timeout, broken answer, 409 "same message in flight" | `Unknown` (may have arrived) | not sent again by itself; the same `Idempotency-Key` makes the operator's retry safe for 24 h |
| 401, 403 restricted or suspended key | `Auth` | `link_failed`; one log line by kind: a site-wide fault |
| daily or monthly quota (429) | `Quota` | `link_failed`; resets at 00:00 UTC |
| 403 domain not verified, 400/422 bad field | `Rejected(name)` | `link_failed`; the name (never the text) goes to the log |
Nothing is retried on its own (as today); the operator presses the existing "send the link again" button (spec 2026-12-22, #355). If the request also has a phone and an SMS provider is set, the link may go there instead. No body, address, token or key is ever logged.

## 7. What exists, and what waits for the founder's "yes"
- **Written, on `local/email-resend`, not pushed, not compiled:** `crates/providers/resend` only: a library with its own `Resend::send` and `SendError`, no dependency on `karb-core`, plain `reqwest`; and `tests/stub.rs` against a fake server (answer kinds, headers, refusals before any request, no key/address/body in any error). The Mac is for releases, so a cloud session builds it, runs the tests and updates `Cargo.lock`. Shapes of Resend's error body are unconfirmed until a test account is read.
- **Core part, waits for the founder's yes to the names:** `EmailProvider`, `EmailSender`, `Capabilities::with_email`, the outbox channel `email`, the `[resend]` config block (its key from a key file, like every other provider; never in config text or chat). Kernel change: sv first, non-author reviewer.
- **Not now:** Brevo, sign-in codes, booking news.
