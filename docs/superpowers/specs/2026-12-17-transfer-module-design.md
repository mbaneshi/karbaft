# Large file sharing as a KarBaft module (sample-customer-10.example)

**Date:** 2026-12-17 · **Status:** draft for the founder; **the founder's considerations are still to come (§8)**. Issue #447 (NC-31), epic #421.
**Builds on:** `2026-12-17-native-coverage-design.md` (NC-30 to NC-32), ADR 0026 (module pages), ADR 0027 (app mounts), `crates/core/src/storage/mod.rs` (header), `crates/core/src/plans.rs`, `docs/guides/new-karb.md`.

## 1. Intent
sample-customer-10.example is one of the founder's own products: an Iranian large-file sharing service. Under the rule "a site we cannot reproduce natively is our gap" it becomes a KarBaft module on the storage seam KarBaft already has, not a loosened member-file mount and not a separate service. Done means the product runs on KarBaft with its behaviour kept and its known holes (no abuse tools) closed.

## 2. The product today (read from the old product's source, outside this repository; nothing run live)
- **Small:** about 3,000 lines of Go, 12 routes, four tables plus `users` (`files`, `shares`, `subscriptions`, `downloads`), Redis only for OTP, sessions and rate limits. Bytes never touch the app server: the browser uploads parts straight to the bucket.
- **Plans** (one definition in Go and TS): basic 10 GiB stored, 20 GiB traffic, 5 GiB a file, 7 days, 65,000 toman; max 50 / 100 / 20 GiB, 14 days, 315,000; ultra 200 / 400 / 50 GiB, 30 days, 1,255,000. A period is 30 days, grace 3 days, each renewal a new row. Bought today by card to card and activated by hand; Zibal was never built.
- **Behaviours a rebuild must keep:** phone-code login; resumable multipart upload (part at least 64 MiB, under 10,000 parts, resume by listing the bucket, complete only when the bucket's own listing matches); plan gates at upload start (no plan, file too large, storage full, counting unfinished uploads); random share tokens with expiry from 1 hour to 30 days capped at the file's retention; download as a 302 to a one-hour presigned URL; traffic charged per link handed out, as the whole file size, reset each period; a periodic sweep (expired files, lapsed plans after grace, uploads stuck over 24 hours, never touching owners who never had a plan).
- **Missing today although the legal pages promise it:** a report process, disabling a file or user, and any upload or download rate limit.
- **Facts not supplied:** users, files and bucket size, the legal retention period for access logs, which plans are really sold.

## 3. What KarBaft already has (verified on `dev`)
| Need | Exists | Missing |
|---|---|---|
| Multipart upload, presigned GET and PUT, head, delete | `storage/blob.rs`, `providers/s3` (SigV4); `Storage::start_upload` reserves quota, `complete_upload` checks the real size; the part size grows to stay under 10,000 parts; `max_file_bytes` default 5 GiB, part 16 MiB | a way to list uploaded parts so a browser can resume (no such route anywhere); range, copy and lifecycle in the adapter; a real test against ArvanCloud at 50 GB (unverified) |
| Share links | `storage_share`: hashed token, expiry (1 hour to 30 days), `max_downloads`, revoke; `/s/{token}` redeems atomically and redirects to a presigned URL | expiry capped by the file's retention; a per-download log; a rate limit on `/s/` (none seen) |
| Download metering | each redeem holds and captures `gb_downloaded` on the **site** wallet | a per-owner traffic quota (the wallet bills the operator, not the owner) |
| Sweep | hourly: expired files, uploads older than 24 hours, tombstones after 30 days | grace period and "plan lapsed" deletion (it keys on the object's own expiry) |
| Quota | `storage_quota` per subject plus reservations | tied to a plan |
| Sign-in | end users with SMS codes, 30-day sessions, rate limits per phone and IP | a disable-user flag (not found) |
| Plans | catalogue with `quotas` JSON, a checkout through a Zibal intent, `duration_days`, entitlement window, manual refund | grace; enforcement on upload and link creation (no caller outside plans) |
| Member surface | `X-Karb-As: member` with `MemberLimits` (small private files, no multipart, no shares) | wrong seam for this product, see §4 |
| Module surface | commands, public pages, an app mount, blocks (`module.rs`); tables and migrations by guide | a module cannot add its own HTTP routes |

Kernel budget: `crates/core/src` is 26,660 lines against a limit of 26,700 (F20), so any kernel change raises the limit and needs the `core-change` label.

## 4. Approaches
| | How | Trade-off |
|---|---|---|
| **A (recommended)** | A `transfer` module on the kernel storage seam: its own plans, traffic ledger, abuse tables, sweep and commands; the uploader is a built app on an app mount; share and report pages are module public pages | Most of it is module code. Needs one small kernel seam: a per-mount member profile that allows large files and shares |
| B | Loosen `MemberLimits` for everyone | Cheapest; unsafe: sign-up is open to any phone, so every site with a mount would accept 50 GB uploads and public links |
| C | Keep the Go service, put the landing page on KarBaft | Nothing to build; breaks the native rule, and the product keeps its two-system operation. The fallback if A proves too large |

## 5. Design (approach A)
**Module `transfer`**, tables by module migration:
- `transfer_download`: one row per link handed out (file, owner, token hash, bytes charged, time). Writes are batched, because the write pool is one connection and a hot link would queue. A per-owner, per-period counter stays atomic (`used + size > quota` is checked in the same transaction as the increment).
- `transfer_report`: a report from the public page (link, reason, contact), a status, who handled it, an audit trail.
- A `disabled` flag on a file (the link answers 410 with the report text) and on a user (login refused, links paused). The user flag is the one likely kernel change.
- Plans as three catalogue entries with `quotas` (`storage_bytes`, `traffic_bytes`, `max_file_bytes`, `retention_days`); one definition feeds the pricing section on the landing page (module sections, NC-3), so the editor and the product cannot drift.

**Upload gates** run when an upload starts: active entitlement (or grace), file size within the plan, storage within quota counting unfinished uploads (checked in one transaction, which closes the race the old product had). Resume needs a route that lists the parts the bucket holds; that is the second kernel-side piece, small, in the S3 provider and the storage API.

**Sweep** extends the kernel sweep through a hook: delete files whose owner's entitlement ended more than 3 days ago, plus the existing expiry. Owners who never had a plan are never swept. Rows are kept as tombstones; whether contents or logs must be kept for the legal period is open (§8).

**Sharing:** the existing share link, expiry capped by the file's retention, redeem writes one `transfer_download` row and checks the traffic quota. `/s/{token}` stays the address, so links already in the wild can keep working if the old tokens are imported (KarBaft stores a hash; the old table stores the token, so hashing at import works). A rate limit per address and per link is added.

**Abuse (new, it does not exist today):** a public `/report` page with a real form; a report disables the link at once for urgent categories; an owner is notified and can appeal; every action is audited; per-account and per-address rate limits on upload and download; a spend alert to the operator over the existing alert path.

**Uploader and account pages:** a built browser app on an app mount (signed-in members only, which fits), talking to the storage API and `transfer` commands. It needs the member profile of §4: large files, multipart, shares, with limits taken from the plan. Pricing and the landing page are blocks and a module section.

**Money:** subscriptions on `plans.rs` (Zibal checkout, `duration_days`, buy-again extends), plus the missing grace and the upload and link gates. Per-user wallets are not used. The site wallet keeps metering our cost (bytes out, SMS), separately from the owner's traffic quota.

**Not carried over:** Redis (SQLite tables with expiry replace OTP, sessions and rate limits), the Bale-split encrypted dump (KarBaft's own backup), the Go CLI (commands and the dashboard), the duplicated plan catalogue.

## 6. Delivery in slices, each with an exit test
1. **Storage spike:** a 6 GB and then a 50 GB multipart upload against an ArvanCloud test bucket with resume after a killed connection; part limits, URL lifetime and egress cost recorded. Needs credentials (FD-34) and the founder's go.
2. **Resume route and the member profile** (the small kernel seam, `core-change`).
3. **`transfer` module:** plans, gates, traffic ledger, sweep with grace. Exit: the old product's plan and quota rules pass as tests.
4. **Abuse:** report page, disable flags, rate limits, alerts.
5. **Uploader app and pages**, pricing from plan data.
6. **Import and cut-over:** users, files, shares (tokens hashed), subscriptions; objects registered in place or copied (open, §8); a dry run reports counts; DNS on the founder's go, old service kept for rollback.

## 7. Goals, non-goals, risks
Goals: every behaviour in §2 kept; the abuse gap closed; one plan definition; one operator. Non-goals: private shares by phone number and organisations (drafts in the old repo) until v1 is live; per-user wallets. Anti-goals: a member surface that accepts 50 GB on every site; a download counter that stalls the site under a hot link.
Risks: ArvanCloud's real multipart limits and egress price are unverified; the single write connection under bursts; public links on an open phone sign-up need the abuse path before launch; personal data (phone numbers, file names, access logs) under ADR 0017 and the legal retention duty.

## 8. For the founder
**Your considerations on this module (to come):** _left open on purpose_.
Questions the research could not answer:
1. Real numbers: users, files, bucket bytes, monthly traffic, and which plans are actually sold.
2. The legal retention period for access logs and content (the old specs leave it open). It decides what the sweep may delete and what the module must log.
3. Zibal in v1, or keep hand activation first?
4. Is the SMS verify template with Kavenegar approved, and does the module reuse KarBaft's SMS providers?
5. Who handles abuse reports, and which contact goes on the report page?
6. Are private shares and organisations out of v1?
7. Is the bucket shared with KarBaft's, and can existing objects be registered in place (one bucket, same keys) or must they be copied?
8. May the spike (slice 1) use a test bucket and credentials?

## 9. Not verified
ArvanCloud multipart limits, URL lifetime and egress price (only signing tests exist); the client uploader's concurrency and retry behaviour (not read); whether the module can hook the kernel sweep without a kernel change; RAM per site with this load; the leads spam-protection details; `docs/metrics.md`.
