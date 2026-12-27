# Revenue circulation: find, demo, reach, close, learn — design

**Status:** draft for founder approval (2026-12-17). **Box:** Karbaft's own instance first (customer space, box 3, plus the control room's demo job); later a module any business switches on. **Builds on:** CRM v1 (`2026-12-10-crm-v1.md`), the landing/self-serve design (`2026-12-11-landing-self-serve-design.md`), the content engine design (FD-49), the engine approval model (`2026-12-13-engine-approval-model-rfc.md`), the Fars dentists GTM kit. **Build starts:** after the own-sites porting is done and the founder says go (AI-native OS order, 2026-12-17). Writing this spec does not start it.

> **Changed since (2026-12-27):** slices are in `dev`: the funnel (S1, #432), outreach drafts and their approval (S4, #494), the pulse (S5, #516). The plans beside this file say what each slice covers.

## 1. Intent

Revenue is the blood of the business: a stranger has to become a paying customer, repeatedly, without the founder carrying every step by hand. Today each step exists in pieces (a private clinic finder, the CRM pipeline, automatic demo sites, SMS and Bale providers, a wallet, a content design) but nothing moves a lead from one step to the next, and nothing tells us which action earned a reply.

This design joins those pieces into one loop with a pulse:

```
find → enrich/score → demo site → outreach (with proof) → follow-up → close → onboard → referral
  ▲                                                                                       │
  └──── content / video / social attract strangers into the same pipeline ◄───────────────┘
        every step and every asset is measured; results feed back into scoring
```

It is the first "cell" of the wider organism idea (a business that senses and acts on its environment). This spec covers only the revenue circulation. Competitor watching, cost reduction, loyalty programmes, agency and foreign-market collaboration are named in §9 and are not designed here.

First for Karbaft itself (Shiraz dentists, then the other roster industries). Then the same machinery, pointed at the customer's own market, becomes a module a client switches on.

## 2. Goals, non-goals, anti-goals

**Goals**
1. One prospect type (Shiraz dentists) travels the whole loop, with a measured count at every stage.
2. The founder's click is the only thing between a draft and a sent message, post or video (§5.4).
3. Every outgoing asset carries an attribution tag, so "which message, post or video got the reply" is answerable.
4. The loop is made of existing parts wherever one exists; new code is the glue, the scheduler and the measurement.
5. The same loop works on `cloud` and `onprem`, and for a customer's own CRM.

**Non-goals (v1)**
- Competitor, price or review watching; Divar and other marketplace scraping; foreign channels (ger relay); agency or partner exchange.
- AI-generated video; autonomous goals ("get me ten clients") — that is the AI-native OS heartbeat, later.
- Bulk or unattended sending. No standing approval rules in v1.

**Anti-goals (failure even if it "works")**
- A spam machine: any message sent that the founder did not approve, or sent to someone with no lawful basis to be contacted.
- Gathering data for months with no deal closed (the plumbing-first trap that rejected Wave 2).
- Lead names, phones or clinic details reaching an AI provider un-redacted.
- A second CRM, second approval list or second scheduler beside the ones we have.

## 3. Constraints (carried, not negotiable here)

- Iranian providers only on the critical path; AvalAI for any LLM call, behind the existing adapter (FD-21, hard constraints).
- Persian-first, RTL, Jalali. No foreign runtime dependencies in anything users load.
- Lead and contact data is personal data: retention rule, audit on export, redaction before any AI call. GTM kit rule stands: no clinic names or phones to AI, anonymised notes only.
- One approval list is the goal (RFC §2, gap 3 of #382, which belongs to C0 of the AI-native OS plan). The engine's approval store is bound to durable runs (run id, tool, step), so outreach does not borrow it with synthetic runs. See §5.4 for how v1 uses the kernel's existing "ask" path and joins the one list when C0 lands.
- Demos: per the founder's 2026-12-12 decision they need no per-demo approval (ours or on the clinic's request), carry the "demo, not official" banner and a noindex rule. Hosting stays on arvan-box; any new production step needs the founder's go.
- Kernel size: new behaviour lives in modules and the server, not the kernel, unless the `core-change` label is on.
- Build in-house (FD-41): no Postiz, no third-party outreach tool.

## 4. Approaches considered

- **A. Pipeline-first.** Extend the CRM with more stages and per-stage roles. Safe and tidy, but only manages leads we already hold; nothing senses or acts, so no circulation.
- **B. Circulation-first, one thin vertical slice (chosen by the founder, 2026-12-17).** One prospect type through the whole loop, each stage at its thinnest working form, measured end to end. Other sensors plug in later as extra "find" sources.
- **C. Sensor-first platform.** General framework for Divar, competitors, reviews, SEO first. Rejected: plumbing before a closed deal, the same shape as the rejected Wave 2 draft.

## 5. Design

### 5.1 Stages, owners and what already exists

| Stage | What happens | Built on | New |
|---|---|---|---|
| Find | Clinics enter as `crm_business` with provenance | CRM CSV import, `find-clinic` export (555 rows) | `lead-scout` reads the finder's database and emits the CRM import CSV; API push later (see amendment under §8) |
| Score | fit + urgency number on the business | CRM fields | `score` + `score_reason`; rule-based first (no AI) |
| Demo | demo site built from the lead | «ساخت دمو», host agent, job runner, `make-demo-pack` | trigger from an opportunity; link demo URL back on the record |
| Outreach | message drafted with the demo link | smsgate/Kavenegar, Bale providers, GTM templates | draft generator; sending only after approval |
| Follow-up | next touch scheduled and drafted when due | `crm_opportunity.next_follow_up`, «پیگیری‌های امروز» | the scheduler (§5.3) |
| Close | claim by payment, wallet | landing/self-serve claim, Zibal, wallet | opportunity → `won` set from the payment event |
| Onboard / referral | first-run checklist, then a referral ask | owner checklist (#225), lessons (#232) | referral draft after N days live |
| Measure | counts per stage, per asset | `crm_activity` | funnel read model (§5.5) |

### 5.2 Data additions (module `crm`, no kernel change expected)

- `crm_business.score` (integer), `score_reason` (text, no personal data).
- `crm_opportunity.demo_url`, `source_campaign`.
- `crm_activity.asset_tag` (text). `ActivityKind` today is note, call, meeting, demo, message; **[call]** add `outreach_sent`, `reply`, `link_opened`. Stage moves are never automatic except: first `outreach_sent` moves discovered/qualified to contacted; `reply` leaves the stage as is and raises a follow-up for the founder; `won` comes only from §5.1 Close. Existing stages (including Qualified and Onboarding) are kept as they are.
- `crm_contact.do_not_contact` (bool) and `crm_business.do_not_contact` (bool); the sender refuses either. **[call]** Replies and "stop" are logged by hand in v1 (one click on the record); inbound SMS capture through smsgate is a later slice, because no reply path into the CRM exists today.
- New schema fields are an ordinary module migration inside `crm`; no kernel change is expected, and the PR states the count of files touched outside `crm` and `server`.
- New entity `growth_asset`: kind (message template / post / video / landing block), title, body or file ref, `tag` (unique, short), channel, created_by, status (draft / approved / published / retired). Every outgoing item references one asset tag. This is the attribution key.

### 5.3 The pulse (heartbeat for this slice only)

**[call]** A server-side timer worker (a tokio interval task in the same style as the fleet poller; the FD-48 job runner is host-side and only does provision, suspend and resume, so it is not used). No goals and no agent loop. Each tick it does only deterministic work:
1. find follow-ups that are due and have no open draft;
2. for each, create a draft (template filled from the record; AI wording is a later slice) and put it in the approval list;
3. mark stale opportunities for the founder's review;
4. write the tick to the audit log.

It never sends. The goal-driven heartbeat, morning brief and agent loop belong to the AI-native OS design and are out of scope. The worker is a plain function, so the later heartbeat can call the same steps.

### 5.4 Approval and sending

- **[call]** Sending is a kernel command (`crm.send_outreach`, and equivalents for post and video publish) registered with autonomy `Ask`, so the existing needs-approval path holds it until the founder decides. No engine change, no synthetic runs. Each pending item shows the draft body, a masked recipient (the raw number is revealed only on the detail view, like CRM contacts), the asset tag and why it was drafted. When C0 unifies the approval list, these items appear in it unchanged; until then they have their own list on the dashboard.
- The founder approves, edits or rejects. Approve triggers the send through the provider adapter; the send, the reply and the failure are `crm_activity` rows.
- In v1 there are **no standing rules**. A later "auto-approve this template to this segment" is a separate decision once a type has been approved repeatedly, and needs the founder's explicit go.
- Rate and consent limits live in the sender: per-day cap, quiet hours, one touch per contact per N days, a hard "do not contact" flag that nothing can override. A contact who replies "stop" is flagged by the worker.

### 5.5 Measurement

A read model (view or small table, builder's call) with counts per stage per week and per `asset_tag`: found, scored, demo built, demo opened, outreach approved, sent, replied, meeting, won. The home dashboard shows the funnel and the best and worst assets. Scoring rules are tuned by hand from this in v1; learning automatically is a later slice.

### 5.6 Content, video, social

These do two jobs in the same loop.

- **Outbound proof:** a short walkthrough of *that clinic's* demo, attached to outreach.
- **Inbound attraction:** posts, short videos and articles that bring strangers to a landing page or form, which creates a lead in the same pipeline with the asset tag as `source_campaign`.

Rules: publishing uses the content-engine slices (#387 read tools and post/SEO, #388 channel profiles and site/Bale publishers); foreign channels wait for the ger RFC (#391). Posts are drafted from the business's own data through read tools, redacted before any model call, and always wait in the approval list.

**Video (v1, templated, in-house):** a fixed Persian template (title card, 4–6 screenshots of the demo site with captions, closing card with the offer) rendered from screenshots and text. No AI video, no voice in v1 (captions only). The rendering route is left to the builder (§8); AI voice-over and any AI video provider need a separate decision because no Iranian provider is verified.

### 5.7 Reuse for customers

The entities and the pulse are generic; only the "find" source, templates and the scoring rules are per business. A dentist's cell watches patients and referrals; Karbaft's cell watches clinics. The module is switched on per site and obeys that site's approval list, wallet and consent rules. Nothing in v1 is built Karbaft-only that a customer could not reuse, except the finder importer.

### 5.8 Ports and adapters (founder, 2026-12-17: diverse options and flexibility)

Every place the loop touches the outside world is a **port** (a small trait owned by the module) with **adapters** behind it, the same pattern as `providers/*`. The loop never names a vendor or a channel; a site's configuration picks adapters, and a second one can be added for failover or reach without touching the loop.

| Port | What it does | Adapters, v1 → later |
|---|---|---|
| `SourcePort` (find) | yields candidate businesses with provenance | finder import (API, userland) → OSM, directories, Divar (after its terms check), a customer's own list |
| `ChannelPort` (reach) | send a draft, optionally receive replies | smsgate, Kavenegar, Bale, `manual` (you send by hand; the system only logs it) → second SMS gateway, ger channels (WhatsApp, Telegram, Instagram) |
| `PublisherPort` (content) | publish a post or video | site, Bale channel → ger publisher |
| `RenderPort` (video) | turn template + screenshots into a file | in-house templated renderer → any other renderer |
| `ScorerPort` | number and reason for a lead | rule set → model-assisted (redacted) |
| `PaymentPort` | claim / wallet top-up | Zibal (existing) |

**`ChannelPort` contract (the one that matters most):**
- `capabilities`: can_send, can_receive, supports_attachment, delivery_receipt, unit cost, per-day cap default, and `cold_contact` (true for any channel that reaches a person who has not contacted us).
- `send(draft) → Receipt` (provider id, status). Failures return a reason, never panic; the sender may fall through to the next adapter in the site's **fallback order** only if the approved draft allows that channel.
- `inbound()` is optional; the `manual` adapter and any adapter without it rely on the one-click reply log (§5.2).
- Consent and caps are enforced **above** the port, in the sender, so no adapter can bypass `do_not_contact`, quiet hours or the approval step.

**Per-segment choice, not global:** a site stores a channel preference list per segment (e.g. dentists: Bale, then SMS; warm leads who replied: WhatsApp manual). The founder sets it from the dashboard; a customer sets their own.

**Gate by capability, not by channel name:** the legal-wording gate (§8) applies to any enabled adapter with `cold_contact = true` and SMS-like reach. Enabling `manual` or Bale needs no such gate, so S4 can ship with those first and add SMS once the wording is read.

## 6. Delivery order (thin slices, each shippable)

1. **S1 Funnel and attribution:** score fields, `growth_asset`, `asset_tag` on activities, funnel read model on the home page. No new sending. Value alone: we see the pipeline.
2. **S2 Find:** `lead-scout` turns the finder's database into the CRM import CSV with provenance (amended 2026-12-17: no API push in S2); certain/possible duplicate rules from CRM v1 apply in the dashboard import.
3. **S3 Demo from a lead:** trigger «ساخت دمو» from an opportunity; demo URL stored; "demo opened" recorded.
4. **S4 Outreach drafts, the approval list and the `ChannelPort`:** templates (no AI), the founder's queue, caps and "do not contact". Ships first with the `manual` and Bale adapters; smsgate and Kavenegar adapters join as soon as the cold-SMS wording is read (the gate in §8), without changing the loop.
5. **S5 The pulse:** follow-up drafts on a timer.
6. **S6 Close and referral:** `won` from the payment event; referral draft.
7. **S7 Content and templated video** into the same pipeline, tagged, through the approval list (rides on #387/#388).
8. **S8 AI wording** for drafts (after #359 and #389; redaction first).

The first three give a measured funnel with the founder still hand-sending; S4 is the first slice where the system acts.

## 7. Decided by the founder

- Approach B, circulation-first, one thin slice (2026-12-17).
- The founder owns the first approvals himself (2026-12-17).
- Demo, video, content and social belong in this same loop (2026-12-17).
- Per-demo approval is not needed (2026-12-12); outreach is approved.
- Order: building starts after own-sites porting; the AI-native OS sequence (platform, senses, heartbeat) is unchanged and is not pulled forward.

## 8. Left to the builder / open

Marked **[call]** are proposals I made that the founder has not decided.

- **[call]** Scoring in v1 is a plain rule set the founder can read, not a model.
- **[call]** The pulse uses the existing job runner; if the runner cannot do timed work, a minimal scheduler lands first as its own PR.
- **[call]** Funnel read model as a view versus a table.
- **[call]** Video rendering route (headless browser screenshots plus a muxer, or an in-process renderer); must run on both targets and not add a heavy dependency. Disk and RAM cost to be measured (`docs/metrics.md`).
- Which adapters are enabled first and in what fallback order per segment: configuration, decided by the founder in the dashboard, not in code (§5.8).
- Legal basis and wording for cold SMS to clinics (consent, opt-out line). Needs the founder's read before S4 ships.
- Quiet hours, daily caps and re-contact interval values.
- Whether `growth_asset` is its own entity or reuses the content engine's post entity.
- **[call]** "Demo opened" means *link opened*: outreach carries a short tracking link on karbaft.ir (`/d/<tag>`) that records `link_opened` against the opportunity and redirects to the demo URL. Demo sites never call back, so there is no new auth surface. It does not prove a person read the demo; the spec says "link opened" everywhere for that reason (S3 acceptance reads the same).
- **[call, amended 2026-12-17 while planning S2]** The finder does not write through an API in S2: the repo has no machine auth (cookie sessions and one bot bearer path only), and the duplicate rule lives in the dashboard. `lead-scout` (in the repo) reads the finder's database read-only and writes the import CSV with `Source::Import` and `source_ref` `find-clinic:<id>`; the dashboard's audited CSV import does the writing. A machine-auth decision (and a server-side import command) is a later slice.
- **[call]** Payment to `won`: the opportunity stores the demo/site-request id; the claim payment event carries that id; no phone matching.
- **Gate:** the legal wording and opt-out line for cold SMS must be read by the founder before any SMS adapter with `cold_contact = true` is enabled (§5.8). It blocks those adapters only, not S4 as a whole.
- Port trait shapes and where they live (module crate versus `core::sdk`) are the builder's call; keep them in the module until a second consumer needs them (two to enter the kernel, three to freeze).

## 9. Later, not designed here

Competitor and price watching, review and SEO sensing, Divar and marketplace sources (each needs a terms-of-service check first), foreign channels through ger, agency and partner exchange, cross-border markets, loyalty and referral programmes beyond one ask, cost-reduction signals, standing approval rules, goal-driven heartbeat. They plug in as extra sensors or extra actions on the same loop once S1–S6 have real numbers.

## 10. Acceptance for the first three slices

1. The home page shows the funnel with counts per stage and per asset tag, computed from real rows.
2. 20 clinics imported through the API appear with provenance and a score and reason; certain duplicates are skipped, possible duplicates flagged.
3. From one opportunity, a demo is built; its URL is on the record; opening the tracking link writes a `link_opened` activity and lands on the demo.
4. All gates green; RAM and disk effect recorded in `docs/metrics.md`; files touched outside `crm`/`server` counted in the PR.
