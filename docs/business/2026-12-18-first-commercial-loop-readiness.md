# First commercial loop readiness: dental clinics in Fars

**Date:** 2026-12-18 · **Code read:** `origin/dev` at `356b01c` (read-only), plus PR and issue state on GitHub the same day · **Data:** `data/business/first-loop-readiness.csv` (one row per stage, 14 stages) · **Scope:** this verifies the loop the founder described. It does not redesign it. **Planning only:** nothing here authorises a runtime change, a production step or a refactor.

Each claim is marked **fact** (seen in code, a test, a tag, a PR or an ADR), **hypothesis** or **recommendation**.

## 1. Readiness matrix (summary)

Columns: **B** built (code and tests) · **P** production-enabled (in a karbaft.ir release and switched on) · **E** tested end to end · **C** commercially usable today. Values: yes · partly · no.

| # | Stage | Where it runs | B | P | E | C | Exact blocker |
|---|---|---|---|---|---|---|---|
| 1 | Discovery | find-clinic DB (**outside repo, founder to confirm**) → `tools/lead-scout` → CRM CSV import | yes | partly | partly | yes, by hand | the founder's go for the live import; find-clinic's source licence written down |
| 2 | Digital-presence audit | `lead-scout --presence` (homepage only, 0–5); anything richer **outside repo, founder to confirm** | partly | no | no | limited | the result is not carried into the CRM; 12 of 773 Shiraz rows have a website |
| 3 | Opportunity identification | import checkbox creates opportunities; score typed in by hand | partly | yes | partly | yes, by hand | no scoring rules (a scoring engine, if one exists, is **outside repo, founder to confirm**) |
| 4 | Content generation | demo site from the dental pack; outreach text from a hand-written `growth_asset` template | partly | partly | partly | yes, by hand | no AI wording (S8), video (S7) or content engine (#361) in the repo |
| 5 | Outreach preparation | `crm.outreach.draft` / `check`, tracking link `/d/<tag>` | yes | **no** | partly | no | **S3 and S4 are in no release tag** |
| 6 | Human-reviewed sending | `crm.outreach.approve` (agents never), `mark_sent` for manual | yes | **no** | partly | manual only | not released; Bale and SMS not usable for cold outreach (see §4) |
| 7 | Response | `log_reply` by hand; `link_opened` automatic | yes | no | partly | yes, by hand | no inbound SMS or Bale path into the CRM |
| 8 | Follow-up | CRM v1 «پیگیری‌های امروز»; the pulse (S5) is on an open PR | partly | partly | partly | yes, by hand | PR #516 (the pulse, S5) and PR #501 (its plan) not merged |
| 9 | Proposal | stage `proposal`; template document | stage only | yes | n/a | **after a price is approved** | **no monetary price approved (FD-53); plans stay drafts (FD-47)** |
| 10 | Payment | plans + Zibal checkout; operator wallet credit | yes | **no** | fakes only | manual card transfer only | Zibal sandbox only, visitor SMS sign-in inactive (#319); ZarinPal PR #543 open; S6 (payment → won) not built |
| 11 | Provisioning | «ساخت دمو» path: fleet request → accept → job runner → setup link by SMS | yes | yes (demos) | yes (demos) | yes, on the founder's go | setup-link SMS not retried (#356); fallback is a founder CLI step |
| 12 | Delivery | owner checklist (#225), lessons (#232), private preview until cut-over | yes | yes | no | yes, on the founder's go | custom domain not built (#196, PR #544); off-site backup of new arvan-box sites to confirm |
| 13 | Support | owner alerts, read-only site status, backups | yes | yes | partly | yes, by hand | no support channel; no site-down alert (#190) |
| 14 | Feedback | nothing in the product | no | no | no | manual only | none in the repo (parked in `PARKING.md`) |

**Fact, the headline:** the code for stages 1, 3, 5, 6, 7 and 11 is built and tested. But the outreach queue and the tracking link (S3, PR #472; S4, PR #494) are merged to `dev` and **are in no release tag**. `git tag --contains` returns nothing for `dc05ceb` (S3) and `59ffbe7` (S4), and the latest tag, `v0.18.10`, has S1 and S2 only. Unless karbaft.ir runs an untagged build (**founder to confirm** the live version), the queue the founder will use for reviewed sending is not in production yet.

**Fact:** CRM and fleet are always compiled in (`crates/modules/all/Cargo.toml`: not optional), and a compiled module is enabled on first boot (`crates/core/src/module.rs`, `(None, None) => enabled`). So the production `--features leads` build carries them, and no feature flag is needed.

## 2. The only real blockers to the first paying customer, in order

Everything else on the list can run by hand. These cannot.

1. **An approved offer and price (founder decision).** FD-53 approves no monetary price, and FD-47 keeps every plan a draft with nothing on sale. The pioneer dental prices in `sites/karbaft.ir/pack.json` are draft text. *Smallest unblock:* the founder approves **one pilot offer** (e.g. dental basic setup plus monthly hosting), sold by quote through a proposal. Plans stay drafts and FD-47 is not lifted (pricing register P-11: "request a quote").
2. **A lawful way to take the money and issue a receipt (founder).** Zibal is the sandbox merchant only (#319). Visitor checkout needs SMS sign-in, which is not active (#319). The terms and refund drafts are unpublished, and VAT status is open (#175). *Smallest unblock:* card transfer against a written invoice and proposal, which #319 already allows until Zibal is live, with the terms and refund pages read and published. ZarinPal is the faster online route: the merchant is approved per #517, but PR #543 still needs the `core-change` label and one sandbox check. **FD-34's 14-day window ends around 2026-12-24.**
3. **A reliable way to hand the site to the owner.** The owner's setup link goes out once by SMS and is not retried (`crates/server/src/fleet/jobs.rs`). The first real try failed on 2026-12-14 (#356), and Kavenegar answers `412 invalid sender` (#319). *Smallest unblock:* the founder runs `karb user create-owner --setup-link` on the host when the SMS fails (`crates/server/src/main.rs` `CreateOwner`), or activates the Kavenegar transactional line.
4. **The founder's go on three production steps:** importing the prospect list into the live CRM (PR #454), accepting the customer's site request (FD-48), and the cut-over from private preview (FD-42). These are decisions, not code.

**Not blockers (fact):**
- The outreach queue being unreleased. Without it the founder can send by hand and log the activity in CRM v1, which is live. **Recommendation:** release S3 and S4 anyway, since the agent may upgrade karbaft.ir through the FD-50 wrapper. It gives the founder the tracking link, the masked queue and the funnel.
- SMS for outreach, the pulse (S5), AI wording, scoring and payment → won (S6). None is needed for one customer.

**Before delivery, not before the sale:** confirm the off-site backup runs for the new arvan-box site (FD-38, FD-39), and keep the custom-domain claim qualified (PR #544, FD-56(5)).

## 3. What exists for outbound messages (verified in code)

| Control | Exists | Where | Missing |
|---|---|---|---|
| Approval | yes: `crm.outreach.approve` is `Autonomy::Never` with its own grant `crm_outreach:approve`; it approves the exact version that `check` showed (`stale_draft` otherwise) | `crates/modules/crm/src/outreach.rs` line 30–33, 639–642 | no standing rules (by design, spec §5.4); it is **a separate queue** from changesets and engine approvals (one list is C0 of #382); no separation of duties, since only an admin role exists |
| Tamper guard | yes: drafts and settings can only be decided through the outreach commands (seal table) | `crates/modules/crm/src/guard.rs` | guard refusals surface as HTTP 500; generic `crm.log_activity` can still write `outreach_sent` (PR #494 known limits) |
| Opt-out / suppression | per-record `do_not_contact` on business and contact, checked first; a `stop` reply sets it | `lib.rs` Business/Contact; `outreach.rs` `do_not_contact()`, `LogReply` | **no suppression list keyed on the phone number:** a re-imported or re-created record starts clean; stop is logged by hand only; no inbound capture |
| Consent recording | free-text `Contact.consent_note` and `how_obtained`; the site lead form records one consent tick | `lib.rs` Contact; `features.csv` `feat:forms.consent` | **no structured consent** (basis, date, channel, proof, marketing vs service); no opt-in flow for promotional SMS |
| Cold-SMS gate | `cold_sms_enabled` false by default; an SMS is refused unless it is on **and** an opt-out line is set; the line is appended to every SMS | `lib.rs` OutreachSettings defaults; `outreach.rs` `queued_body()` | the founder's legal wording (spec §8 gate) is not recorded |
| Rate limits | daily cap 20, quiet hours 21:00–09:00 Asia/Tehran, re-contact 14 days, under `BEGIN IMMEDIATE` | `outreach.rs` `check_limits()` | no per-provider throughput limit; **a queued message cannot be cancelled and may be delivered inside quiet hours** (needs `outbox::cancel`, a core change) |
| Provider requirements | SMS needs a normalised Iranian mobile; Bale needs a `bale_id` (a bot can only write to people who messaged it first) | `channel.rs` `recipient_for()` | Kavenegar has no sender line (#319); Melli Payamak (#502, PR #505) needs a private line and an allow-listed IP, and **refuses text with a link** (code 14), which blocks `{demo_link}`; template (pattern) sends are not on the `SmsProvider` port (#502) |
| Audit of every send | each draft and decision is an audited entity write; the outbox row holds the provider state; `reconcile` reads it back | kernel entity audit; `outreach.rs` `Reconcile` | no SMS log with provider and delivery per message (#343); SMS not charged to the wallet (#343); outbox keeps recipient and body after erase; no retention rule on drafts (PR #494) |
| Personal data to AI | no AI call in the loop | spec §3 | redaction is a precondition for S8 |

### What the repo already says about Iranian outbound rules (fact)

- `docs/roadmap/README.md` line 69–70, rules for the growth layer: "Never scrape Divar or any other platform. Official APIs only." and "No promotional SMS without opt-in, and always an unsubscribe." Line 71–72: lead data is personal data, and external lead tools stay userland and use the API.
- `docs/roadmap/matrix.csv`: `sms_campaigns` ("Promotional SMS needs opt-in and unsubscribe"); `drv_divar` ("Official API only, never scrape").
- `tools/lead-scout/README.md`: no Google Maps scraping, no outreach, no personal data (mobiles dropped).
- **FD-34 (activation package):** Kavenegar is used only for sign-in codes and the owner's own alerts, "no bulk or marketing SMS". **Cold SMS outreach through Kavenegar therefore needs a new founder decision**, not only the legal wording.
- Revenue spec §2 anti-goal: "any message sent that the founder did not approve, or sent to someone with no lawful basis to be contacted."
- **Hypothesis, to verify with the provider and the regulator:** in Iran, promotional SMS must go from an advertising line with an operator-level opt-out, and a service (transactional) line may not carry marketing. Neither rule is written in the repo.

## 4. Preconditions for any automated outbound message

Every box must be ticked for a channel before any message on it is sent without the founder's click per message. Today **none** is ticked for SMS; Bale is closer, because it only reaches people who wrote first.

- [ ] **Consent record:** structured consent per contact and channel (basis, date, source, proof); promotional SMS only with recorded opt-in (roadmap rule)
- [ ] **Suppression list** keyed on the normalised phone and the Bale id, checked before every send, surviving re-import and erase
- [ ] **Inbound stop handling:** an inbound path (provider receive or smsgate) that sets do-not-contact without a human
- [ ] **Legal wording and opt-out line** read and recorded by the founder (spec §8 gate); for SMS, a founder decision that amends FD-34's "no marketing SMS"
- [ ] **Provider fit:** an advertising line if the content is promotional; sender line set; IP allow-list; link policy (Melli Payamak refuses links); template or pattern rules
- [ ] **Cancel and expiry** of queued messages, so nothing is delivered after approval inside quiet hours (core change, `outbox::cancel`)
- [ ] **Per-message SMS log and wallet metering** (#343)
- [ ] **Retention** on drafts and outbox bodies
- [ ] **Approval policy:** a standing rule (template × segment) is its own founder decision after repeated manual approvals (spec §5.4); approvals stay in the dashboard (FD-56(3)); in the end one list (#382 C0)
- [ ] **Roles:** someone other than the drafter approves, once a second role exists (today admin only)
- [ ] **Kill switch and caps** visible in the dashboard (cap, quiet hours and re-contact exist; a channel-wide off switch exists for cold SMS only)

## 5. Shortest path to the first paying customer

| Step | What | Owner | Manual or system |
|---|---|---|---|
| 1 | Approve one pilot offer and its price, sold by quote (FD-47 stands) | founder | decision |
| 2 | Confirm find-clinic's sources and licence; run `lead-scout --from-clinic-db … --city شیراز`; pick 20–30 clinics; import with opportunities; set score and reason | founder | tool + manual |
| 3 | Cut a release with S3 and S4 and upgrade karbaft.ir (FD-50 wrapper); set `link_base`; write and approve one `growth_asset` message | release agent, founder | system |
| 4 | «ساخت دمو» from each chosen opportunity (no per-demo approval, 2026-12-12; banner and noindex) | founder (accept) | system |
| 5 | Draft in the queue on the `manual` channel; review; call the clinic's landline or visit, sharing the `/d/<tag>` link; `mark_sent` | founder | manual send |
| 6 | Log replies and stops; work «پیگیری‌های امروز» | founder | manual |
| 7 | Meeting and demo walk-through; proposal from `docs/business/2026-12-10-proposal-template.fa.md` | founder | manual |
| 8 | Invoice; card transfer; move the opportunity to `won` | founder | manual |
| 9 | Provision the customer site (fleet request → accept); owner link by SMS or `create-owner --setup-link` | founder, system | system + fallback |
| 10 | Owner checklist and lessons; content from the clinic; confirm off-site backup; cut-over on the founder's go | founder | manual |
| 11 | Day-7 and day-30 check-in; write a delivery-run record (no personal data in the repo) | founder | manual |

**Recommendation:** run steps 2–8 on 20–30 clinics in one two-week window, so the response-rate number means something.

## 6. What to measure

| Metric | Definition | Source today |
|---|---|---|
| Response rate | `reply` ÷ `outreach_sent`, per `asset_tag` and per channel | S1 funnel (`Funnel.svelte`), live |
| Link-open rate | opportunities with `link_opened` ÷ `outreach_sent` | `/d/<tag>`, after S3 ships |
| Meeting rate, win rate | opportunities reaching `meeting` / `won` ÷ contacted | CRM stages |
| Cost per acquisition | (SMS cost + founder minutes × H + demo hosting share) ÷ won | manual sheet; H and V are open (#175, #526) |
| Time to first reply | `reply.occurred_at` − first `outreach_sent` | CRM activities |
| Time to delivery | payment date → healthy HTTPS site with the owner signed in | delivery-run record |
| Human minutes per stage | per stage and per person | delivery-run record |
| Demo build time | request accepted → `ready` | fleet request steps |

## 7. Discrepancies between the founder's description and the repo

1. **Discovery runs outside the repo (fact).** The prospect data lives in the founder's private `find-clinic` database. The repo has only the exporter (`lead-scout`) and the CSV import. The Houshkar engine is not in the repo, and nothing "talks through the API": S2 was amended to a CSV, because there is no machine auth (spec §8).
2. **Digital-presence audit is thin (fact).** It is an opt-in, homepage-only check scored 0–5. It writes to `report.json`, never to the CRM, and it covers only clinics that have a website (12 of 773 in Shiraz). A richer audit, if one exists, is **outside repo, founder to confirm**.
3. **Opportunity identification has no logic in the repo (fact).** The score is typed in by hand, and the scoring rule set (spec §8) was not built.
4. **Content generation in the repo is template-only (fact).** Demo sites come from the dental pack with variables; outreach text is a hand-written template with `{business}` and `{demo_link}`. AI wording (S8), templated video (S7) and the content engine (#361, #387–#389) are not built. AI generation, if it runs, is **outside repo, founder to confirm**.
5. **Outreach preparation is built but not released (fact).** No tag contains S3 or S4.
6. **"SMS is being connected" understates the gap (fact).**
   - Kavenegar fails with 412 (#319), and FD-34 allows it only for sign-in and alerts.
   - The phone gateway failed on 2026-12-14 (#356).
   - Melli Payamak is an unmerged PR (#505), untested against the real service, and refuses links.
   - Cold SMS is off by default and needs the founder's wording.
   - The imported clinics have **landlines only**, so SMS outreach to them is impossible until a mobile with consent is recorded.
7. **"Payment is being connected" (fact).** Zibal is sandbox only. ZarinPal is an open PR (#543) that needs `core-change`. Checkout needs visitor SMS sign-in (#319). Plans are not on sale (FD-47), and no price is approved (FD-53). Payment → `won` (S6) is not built.
8. **Tracking is stale (fact).** #415's slice checklist is all unchecked, though S1–S4 are merged. The S4 plan that PR #494 cites (`docs/superpowers/plans/2026-12-17-revenue-circulation-s4.md`) is not on `dev`.
9. **Not the first paying dental customer overall (fact).** Taban dental clinic is already a paying customer, outside karb, and its off-site backup has been paused since 2026-11-21 (#187). The first paying customer *through this loop* is still ahead.
10. **The FD-42 gate (fact plus a founder call).** "No preview link before owner onboarding exists": the checklist (#225) and lessons (#232) are merged, but #202 stays open for its academy layer. Whether the gate counts as met is the founder's call.

## 8. Reconciliation

- **FD-42 / FD-43:** the path keeps previews private and the cut-over and every production step on the founder's go. Demos need no per-demo approval (2026-12-12).
- **FD-47 / FD-53:** nothing is put on sale; one pilot price is approved for a quote only.
- **FD-52:** Iran is the validation market; nothing here limits the global design.
- **FD-54:** no publication without approval.
- **FD-55:** this is the internal run of the First Autonomous Delivery Loop (#545), with human steps removed one at a time.
- **FD-56(3):** approvals stay in the dashboard.
- **FD-56(5):** the custom-domain claim stays qualified (PR #544).
- **FD-34 / FD-50 and the release-agent rule:** unchanged; any SMS-marketing use needs a new decision.
