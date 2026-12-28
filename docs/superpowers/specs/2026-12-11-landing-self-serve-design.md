# Landing page, self-serve trial sites and claim-by-payment — design

**Date:** 2026-12-11 · **Status:** approved by the founder on 2026-12-13 with the amendments in §9, which win where they differ from §1–§8. Delivery step 1 is built (#231). The approval covers the direction and delivery step 1; the designer's calls for steps 4–5 (§7) are confirmed at the host-agent RFC amendment · **Issues:** #195 (landing, self-serve), #194 (demo links), #197 (billing), #198 (portal) · **Builds on:** host agent RFC `2026-12-11-host-agent-wireguard-rfc.md` (#191), `docs/KARBAFT_MASTER_REFERENCE.md`

## 1. Intent

A visitor to karbaft.ir — first a dental clinic owner in Shiraz — enters a mobile number, confirms a code, picks an industry and a name, and gets **their own working site in minutes**, filled from an industry pack with their business name. The site is free for a limited trial. To keep it, the owner **claims** it by buying a plan. Unclaimed sites are switched off at the end of the trial, kept 30 days, then archived for the operator to purge by hand.

Why: the founder wants Karbaft to sell itself the way Wix and the Persian builder Wepido do (try first, pay to keep), while the same machinery serves founder-led sales: the founder can create a ready site for one prospect and send them the link (#194). The landing page also carries the manifesto and the roadmap: where Karbaft is going, honestly separated from what exists today.

Why now: the two friend-customer sites and sample customer 4 show the product works; acquisition is the bottleneck. Target from the master reference §2: five paying dental customers.

## 2. Goals, non-goals, anti-goals

**Goals**
- G1. karbaft.ir landing page: hero with the phone field, product suite, industries, real-site showcase, three steps, plans, manifesto, roadmap, FAQ, academy entry. houshkar.ir reuses the same blocks with its own copy (later).
- G2. Self-serve flow: phone → code (SMS or Bale) → industry → business name → address `name.karbaft.ir` → site created → admin link delivered → trial clock.
- G3. Claim by payment: pick a plan, pay (manual card transfer recorded by the operator first; Zibal when switched on), site becomes the owner's.
- G4. Trial lifecycle: countdown banner, reminders, switch-off at day N, archive at day N+30, plan lapses with a 7-day grace.
- G5. A minimal customer portal on karbaft.ir: "my sites" with status, days left, claim button, link to the site's admin.
- G6. The founder's outbound demo (#194) uses the same path.

**Non-goals (this design)**
- Automatic acceptance of sign-ups (designed in §5.4, built later), deletion of customer data by automation, custom domains, Moodian e-invoicing, Zibal live payments (stay off until the founder's commercial decisions, #175), single sign-on across brands (#193), the academy content itself, aiautobiz.
- Clinical records, diagnosis, confirmed bookings: a dental site takes appointment *requests* only (master reference §2).

**Anti-goals (failure even if it works)**
- A public endpoint that lets anyone create unlimited sites or exhaust the server.
- A sign-up path that bypasses the command pipeline, the audit log or the policy gates.
- Kernel changes made for this one flow; brand- or industry-specific code paths.
- A phone number in an event, a log line, an agent request log or an AI prompt.
- Copying any competitor's text, images, colours or code. Only page *structure* is borrowed.

## 3. Constraints

- Hard constraints from `.claude/CLAUDE.md`: Iranian providers only on the critical path (Kavenegar SMS, Bale, Zibal, ArvanCloud); no foreign runtime assets; Persian-first RTL and Jalali dates; one binary for `cloud` and `onprem`.
- UI catalog (FD-27): every visible section is a catalog block entry with one description, passing the conformance suite; ≤ 2 KiB gzipped decorative JS per public page; motion in CSS, off under reduced motion.
- Command spine: every state change is a typed command through `Commands::run` (policy → autonomy gate → execute), writing its own event rows; external effects go through the outbox and are idempotent.
- Autonomy semantics as built (`crates/core/src/command.rs`): a **visitor** may run only `Auto` commands; an **agent** actor is gated by `Auto | Ask | Never`; a human holding the permission runs directly.
- Personal data (K6): phone numbers never enter the event log, logs, audit values or AI calls.
- Host agent: today read-only (`ping`, `status`, `capabilities`), Ed25519-signed, host-bound; its only root path is the fixed wrapper `karb-agent-ops`. Adding a write verb is a security change: it needs an RFC amendment and founder approval before deploy.
- Brand direction (master reference §8): teal `#006B70`, ivory `#FFF8ED`, turquoise `#38C8BE`, saffron `#F2B84B`; Vazirmatn; no negative letter-spacing on Persian.
- Real payments stay disabled; first payments are recorded by hand.

## 4. Approaches considered

**Where the landing page and the sign-up steps live**
- **A. Inside karb, on karbaft.ir (chosen).** Landing sections are new catalog blocks; the sign-up is a small server-rendered page. Dogfoods the product; every customer site gains the blocks.
- B. A separate landing app talking to karbaft.ir's API. More design freedom, faster first draft; a second system to run, and not built on our own product. Rejected.

**How a sign-up becomes a running site**
- **P1. A narrow `provision` write verb on the host agent (chosen).** The control room sends a signed request; the agent validates and passes only fixed-shape values to the root wrapper, which runs the existing `karb-ctl provision` + pack apply. This is the path the host-agent RFC was designed to grow into.
- P2. Pull queue: the host polls karbaft.ir for jobs. No inbound write surface, but a second direction in the protocol, up to a minute of latency, more moving parts. Rejected for now; kept as the fallback if P1's RFC review finds a blocker.
- P3. SSH from karbaft.ir to the host. Puts a root-capable key on a public web server. Rejected outright.

**How "automatic" starts**
- **Gated first (chosen).** In v1 each request waits for the founder's one-tap accept in Bale; the master reference (§13, §14) says the control plane grows after demand and measures provisioning "from accepted request". Automatic acceptance is **deferred** until roughly five customers; when built it is a fleet-module setting, not a kernel change (see §5.4).

## 5. Design

### 5.1 Where things live (three boxes)

| Piece | Box | Home in code |
|---|---|---|
| Landing blocks (hero with phone, suite, showcase, steps, plans, roadmap, trust strip) | Engine | `crates/core/src/site/blocks.rs` catalog entries + templates |
| Visitor sign-in by code | Engine (exists, #91) | `crates/core/src/end_user.rs`; Bale delivery is new |
| Plans, payment intents, entitlements | Engine (exists, #92, #157) | `crates/core/src/plans`, `payment.rs` |
| Site requests, trial lifecycle, provisioning, portal | Control room | `crates/modules/fleet` (extends the `fleet_customer_site` entity) |
| `provision`, `suspend`, `resume` verbs + job status | Host | `crates/agent` + `deploy/karb-agent-ops` + new `karb-ctl suspend/resume` |
| Dental pack | Content | `packs/dental/` |

Engine changes are limited to neutral capabilities any site can use: catalog blocks, the Bale code channel, a `manual` payment provider, and one nullable `scope_ref` column on plan purchases and entitlements ("what this purchase is for"; here a site, for other sites a room, a course, a device). Everything Karbaft-specific stays in the fleet module.

**Host:** one customer host, `host`, named in the control room's `[control_room]` config. Host selection is "the one configured host" until a second host exists; then it becomes a rule in `site.provision`.

### 5.2 The visitor flow

```
hero: [mobile ____] [Start free →]   "free trial · nothing to pay to start"
 1. code by SMS, or "get the code in Bale" (deep link to the bot)   end_user.issue_code / verify_code
 2. industry (published packs: dental first; others "soon")
 3. business name, city, preferred address  → availability shown live
 4. consent: terms + privacy + "contact me about my site"
 5. submit → command `site.request` (Auto, visitor-runnable)
    → site_request row (state requested) + CRM lead (source self_serve) + Bale notice to the operator
 6. visitor sees "your site is being prepared"; gets the link by SMS/Bale when ready
```

`site.request` validates: one open or live trial per end user (subject), address syntax and availability, a published pack, and the daily request cap (setting). It writes no phone anywhere outside `end_user`.

### 5.3 Provisioning

`site.provision` (control-room command, permission `fleet:provision`, agent autonomy `Ask` by default):
1. Checks host capacity from the latest `fleet_host_report` (free disk, site count under a setting cap).
2. Moves the request to `provisioning` and enqueues an outbox effect `fleet.provision` keyed by the request id (idempotent).
3. The outbox worker calls the agent verb `provision` over the signed transport with `{site, pack, business_name, city, owner_phone}`. The agent never logs bodies. **Provisioning takes longer than the transport timeout (agent ops 20 s, control room 30 s, RFC §9)**, so the verb is asynchronous: it returns a job id at once, runs the wrapper in the background, and a `job` verb reports each step and the result. The poller (or the outbox worker) checks the job until it ends; a job id is idempotent on the request id.
4. The wrapper runs, under fixed paths only:
   - allocates the next free port from a fixed range and appends the site's line to `/etc/karb/instances` (refusing an existing name);
   - `karb-ctl provision <site> <binary>` with `<binary>` = the release currently installed on the host (never a caller-supplied path);
   - uploads the pack's media, `karb pack apply --pack <dir> --vars <file>`, restart, create the owner account, smoke.
   Values are validated twice (agent and wrapper): site matches `^[a-z][a-z0-9-]{2,30}$` and is not reserved, pack is one of the installed pack directories, strings are length-capped and written to a temp vars file, never interpolated into a shell line. The RFC amendment covers exactly these inputs.
5. On success the site's `fleet_customer_site` row is created with state `trial`, `trial_ends_at`, `pack`, `source`; the owner gets the admin link by SMS/Bale. On failure the request goes to `failed` with a reason, and the operator is told in Bale.

**Pack variables (new, small):** `pack apply` gains `--vars <json>` substituting `{{business_name}}`, `{{city}}`, `{{phone}}` in pack strings. Packs stay data; manifests still only add what is missing.

**Owner account:** created by the wrapper as an operator account with a one-time "set your password" link (delivered with the admin link). When phone-code operator sign-in (#192) lands it replaces the link. *(Builder: confirm whether karb has a setup-link mechanism; if not, it is a small engine addition with its own test.)*

**Addresses:** a wildcard DNS record `*.karbaft.ir` points at the customer host; Traefik issues a certificate per new router by HTTP-01 (Let's Encrypt limits are far above our volume), so no wildcard certificate is required. `karb-ctl` already writes the Traefik dynamic file.

### 5.4 The approval gate, and turning it off

- **v1:** the operator sees each request in Bale (and in the dashboard's customer-sites page) and runs `site.provision` with one tap. A human holding the permission runs it directly. `site.provision` declares autonomy `Ask`, so an AI agent cannot run it (the engine returns "needs approval"; there is no approval queue for commands today).
- **Later (deferred, ~five customers):** a fleet-module setting `auto_accept` (default off). When on, `site.request` itself enqueues the provisioning effect after its own checks. No kernel change, no automation engine. Caps (per-phone, per-day, capacity) still apply because they live in the commands, not in the UI.

### 5.5 Trial, claim, switch-off

States of `fleet_customer_site.lifecycle`:

```
trial ──claim──▶ active ──plan lapses──▶ grace (7 days) ──▶ suspended
  │                ▲                        │                   │
  │                └──────── pay ───────────┴──── pay ──────────┤
  └──trial ends──▶ suspended ──retention_days──▶ archived ──operator purge (runbook)
```
plus `failed` for requests. **Nothing is deleted by automation** (founder decision; the host-agent RFC's "never delete a database" stands). `suspended` = unit stopped, route replaced by the "claim your site" page, data kept. `archived` = still suspended, marked for the operator's manual purge, which follows a runbook step (final backup kept off-site, then remove by hand).

- **Clock:** `trial_days` setting (default 14). A periodic tick (same pattern as the existing hold-expiry and retention ticks in `crates/server/src/app.rs`) runs the command `fleet.trial_sweep`, which:
  - sends reminders at 3 days and 1 day left (outbox, SMS/Bale, idempotent per site and day);
  - at trial end, or at the end of a lapsed plan's 7-day grace: outbox `fleet.suspend` → agent verb `suspend` → new `karb-ctl suspend <site>` (stop the unit, swap the route to the static claim page, keep everything); state `suspended`, `archive_after = now + retention_days` (default 30);
  - at `archive_after`: state `archived` and a line in the operator's Bale digest; no host action.
  - paying for a suspended site: `fleet.resume` → agent verb `resume` → `karb-ctl resume <site>` (restore the route, start the unit, smoke).
- **Banner:** the customer site shows "N days left · claim your site" to its owner in `/admin` and a small badge on the public site during the trial (a site setting written at provision).
- **Claim, one plan per site (founder decision):** the trial is **not** a plan row (plans require `price_rial > 0`). Claiming is buying a normal plan on karbaft.ir, signed in as the owner, with the site chosen at checkout. The purchase and its entitlement carry `scope_ref = site:<name>` (new nullable column, migration on `plan_purchase` and `entitlement`). An owner may hold several sites but only one trial at a time. A fleet reaction to "entitlement granted with scope site:X" sets `active` (and `resume`s a suspended site); entitlement expiry moves the site to `grace`.
- **Manual payments first:** while Zibal is off, checkout uses a new engine payment provider `manual`: it opens the intent and shows the card-transfer instructions; the operator verifies the transfer and runs `payment.verify_manual` (permission `billing:write`, with a reference). The intent then follows the same verified path, so the purchase, receipt and entitlement are identical to a gateway payment. Audited like any purchase.
- **Plans and prices** are data in karbaft.ir's plan catalogue; the founder sets them. The page renders whatever is published.

### 5.6 Portal v1 (#198)

On karbaft.ir, a signed-in end user sees "my sites": address, state, days left, the claim button (goes to plan checkout with the site preselected), "open admin" link, and receipts. Read-only views over the control room's data; actions are the commands above.

### 5.7 Outbound demos (#194)

From a CRM lead or opportunity the founder runs "make demo": an operator command creates the request with `source = outbound` and **no owner**, then `site.provision`. The site gets a one-time claim token. "Send link" sends the site link plus a claim link (carrying the token) to that one contact, only if the lead's consent field is set, and logs it as a CRM activity. No bulk sending. Whoever opens the claim link and signs in with a code becomes the owner; the token is then spent. No matching on phone numbers. Outbound demos do not count against the "one trial per owner" rule; the trial clock is the same.

### 5.8 Landing page content

Sections, top to bottom: hero (two-line headline, one sentence, phone field, reassurance line) · trust strip (Iranian hosting, daily backups, SSL, support) · suite grid (site, CRM, booking requests, AI assistant, SMS and Bale) · industries (dental live, others "soon") · showcase of real sites (sample customer 4, sample customer 11, sample customer 16, with owners' permission) · three steps · plans · manifesto (3–4 lines) · roadmap (now / next / later, honest) · academy entry · FAQ. A rotating audience phrase and reveal-on-scroll use CSS only. Copy is written fresh in Persian; nothing is taken from Wix, Shopify, Bitrix24 or Wepido. Showcase entries need each owner's OK.

### 5.9 Observability and metrics

Funnel counts as events without personal data: `site.requested`, `site.provisioned` (with seconds from accept to healthy HTTPS — the master reference's provisioning metric), `site.claimed`, `site.suspended`, `site.resumed`, `site.archived`. The customer-sites page gains a lifecycle column and the funnel numbers.

## 6. Delivery order

Each step is its own PR and useful alone:
1. **karbaft.ir landing page, composed from the existing catalogue, plus two new variants** (amended, §9.1–§9.2). Until step 4, the form under the hero records a lead (consent required) instead of creating a site. The plans page already exists (`/plans`).
2. **Bale as a code channel** for end-user sign-in (SMS already works). *(Closed on 2026-12-13 without a build: SMS only for now, §9.7.)*
3. **Wildcard address `*.karbaft.ir`** on the customer host (DNS + Traefik), with a runbook entry. Production change: founder go. *(Already in place; checked on 2026-12-13, §9.8.)*
4. **RFC amendment + async `provision`/`job` verbs + `site.request`/`site.provision` + pack variables + dental pack + the founder's outbound demo (§5.7)** (amended, §9.3: the demo comes first, the public path opens after it). RFC amendment approved before code merges; deploy needs founder go.
5. **Trial lifecycle (`suspend`/`resume` verbs and `karb-ctl` subcommands), claim with `scope_ref`, `manual` payment provider, portal v1.**

## 7. Decided by the founder

- Landing first for karbaft, then houshkar; manifesto and roadmap on the page; Wix / Bitrix24 / Wepido as structural inspiration.
- Demos start with clinics, then every industry gradually.
- The button creates the visitor's own site (option b); limited trial; claim by payment; plans as options.
- Unclaimed sites: switched off, kept 30 days, then archived; **automation never deletes**, the operator purges archived sites by hand. No free-forever tier.
- **One plan per site;** an owner may have several sites, one trial at a time; a lapsed plan gets 7 days' grace, then the site is suspended.
- Approach A (inside karb) and P1 (agent verb), in the order of §6; v1 gated by the founder's accept; automatic acceptance deferred.

**Calls made by the designer (check these):** asynchronous provisioning jobs (timeouts); port allocation and inventory edit inside the wrapper; `suspend`/`resume` instead of delete; `scope_ref` as a neutral engine column; a `manual` payment provider instead of an operator-created purchase; claim tokens for outbound demos; a single configured host.

## 8. Left to the builder / open

- Exact Bale code flow (deep link with a start token, then the bot asks the user to share their contact to bind the phone) — confirm what the Bale bot API allows.
- Whether karb already has an operator setup-link; otherwise add one.
- Static "trial ended" page: served by Traefik from a file, or by a stub; pick the simpler.
- Plan prices, trial length and caps: settings, values from the founder.
- `trial_days` default 14 and `retention_days` default 30 are proposals.

## 9. Amendments on approval (2026-12-13)

The design was checked against `dev` two days after it was written. Its foundations hold (block catalogue, visitor sign-in by code, plans and payments, the fleet module, the read-only host agent). Four things had moved under it; these amendments answer them. Where §1–§8 differ, this section wins.

### 9.1 Step 1 is composed from the catalogue, not added to it

ADR 0024 (approved the day this design was written) caps the kernel at 24,500 lines of Rust under `crates/core/src` (ratchet F20) and gates every change there behind the founder's `core-change` label (F23). On 2026-12-13 the kernel had 24,193 lines; the two kernel changes in flight (#209, #211) take about 267 more. Seven new block types (§5.1, §5.8) do not fit, and §2 already names "kernel changes made for this one flow" as a failure.

So the landing page uses the blocks every site already has, and the catalogue gains **two variants and no new block type**:

| Section (§5.8) | Block | Status |
|---|---|---|
| Hero: two-line headline, one sentence | `hero` | exists |
| Sign-up strip: name, mobile, consent, "start free" | `form`, variant `compact` | **new variant** |
| Trust strip | `cards`, variant `strip` | **new variant** |
| Suite, industries, roadmap | `cards` (grid) | exists |
| Three steps | `cards` (list) | exists |
| Plans | `actions` linking to `/plans` | exists |
| Manifesto | `text` (lead) | exists |
| Academy entry | `actions` | exists |
| FAQ | `faq` | exists |
| Showcase of real sites | `gallery` or `image_text` | exists; left out of the seed until each owner agrees |

A variant costs one line in `crates/core/src/site/blocks.rs`; its template and styles live in `themes/`, outside the kernel. The PR still needs the `core-change` label. A new block type (an in-page price table, for example) enters later, when a second site needs it (`KERNEL.md`: two consumers to enter).

### 9.2 The interim sign-up strip records a lead, with consent

Until step 4 replaces it with the real sign-up, the strip under the hero is the `form` block's `compact` variant, submitting to the `lead` intake like any contact form:

- fields: name and mobile on one row, a **required consent checkbox** ("contact me about this request", linking to the privacy page), one button; no message field;
- the server refuses a `compact` submission without consent, and the lead stores `consent: true`; the default variant is unchanged for existing sites;
- *designer's call:* the interim strip asks for the name as well as the mobile, because a lead needs a name for the founder's call back and the lead entity requires one. In step 4 the strip becomes mobile-only and starts the sign-up.

Recording leads on karbaft.ir needs a build with the leads module there (today's production build is leads-free); that is the same precondition as #209 and needs the founder's go.

### 9.3 Order: the founder's demo first, then the public path

FD-42 puts the founder's own sales demos before customer self-serve, and allows no link to a customer before owner onboarding exists (#202). FD-43 (2026-12-13) moves the whole visitor-to-customer path ahead of FD-42's order of work, in three lanes, without lifting those two rules. So the outbound demo (§5.7) moves from step 5 into step 4 and is built before `site.request` is opened to visitors, and an owner's admin link (§5.3, step 5 of the flow) waits for the first-run checklist (`2026-12-13-owner-first-run-checklist-design.md`).

### 9.4 Work in flight

> **Update 2026-12-14:** both landed: #209 (owner alerts, dental landing) and step 1 (#231). This section is history.

- #209 adds a page with a lead form, and owner alerts, to the same site pack (`sites/karbaft.ir/pack.json`). Both changes make karbaft.ir's pack need the leads module and so change the same two tests. Step 1 is therefore stacked on #209 and lands after it.
- The trial banner in `/admin` (§5.5) and the first-run checklist want the same place at the top of the owner's dashboard. They become one surface; decided when step 5 is planned.

### 9.5 Rollout

Packs seed and the dashboard owns: `karb pack apply` does not replace the home page of a live site. Step 1 changes the seed and is verified on a local site. Putting the page on karbaft.ir is a separate operator action and needs the founder's go.

Before that action, three things must be true (found in the step 1 review):

- the privacy page is published, after the founder has read it: the consent tick under the hero links to `/privacy`, and the seed ships that page as an unpublished draft;
- the plans the page points to are on sale, or the page's sentences about them are adjusted: the seeded plans are drafts, so `/plans` is empty;
- the build on karbaft.ir includes the leads module (§9.2).

### 9.6 Answers to §8 and stale references

- karb has no operator setup-link ("set your password") today; it is added in step 4 with its own test.
- `packs/dental/` does not exist yet (`packs/professional` is the only pack directory); it is created in step 4.
- `karb-ctl remove` exists on the host. The agent never exposes it (host-agent RFC: never delete).

### 9.7 Step 2 is closed: sign-in codes stay SMS only (FD-46)

"Get the code in Bale" on the first sign-in (§5.2) cannot be built as written: Bale's bot cannot write to a phone number. A free, opt-in channel was designed instead (`2026-12-13-bale-code-channel-design.md`) and then parked by the founder: sign-in codes stay SMS only for now. Where §2 and §5.2 say "SMS or Bale", read "SMS". The admin link and the reminders of §5.3 and §5.5 go by SMS until that design is taken up again.

### 9.8 Step 3 was already in place

No production change is needed for step 3. Checked from outside on 2026-12-13:

| Check | Result |
|---|---|
| A name no site uses, under `karbaft.ir` | Resolves to the customer host, so the wildcard record exists (the zone is on ArvanCloud's name servers) |
| Three customer previews under `karbaft.ir` | Each answers `200` over HTTPS with its own valid Let's Encrypt certificate, so a certificate per new site is issued on that host without a wildcard certificate |
| The unused name over HTTPS and HTTP | `404` from the proxy, with its default certificate on HTTPS: a name with no site shows nothing |

What step 4 still has to do for a new site is write its route, which `karb-ctl provision` already does.
