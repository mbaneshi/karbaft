# Related GitHub issues (read-only inventory)

Snapshot of `mbaneshi/karbaft` on 2026-12-20 (282 issues and 292 PRs read; 6 Discussions, all tied to the closed, unmerged PR #519 pricing/commercial planning program and none about a personal assistant). **The inventory itself changed nothing on GitHub; on 2026-12-20 the founder then approved filing the findings issue #624 (Individual Needs Matrix findings) and the 12 proposed issues #631–#642 (listed at the end).** Almost no issue has comments (#344, #380, #326, #297, #171 have one each). Dependencies are written as "Refs" in bodies, not as GitHub sub-issue links. Implementation status comes from merged PRs and the code audit, not from issue text alone.

**Headline:** the personal-assistant idea exists only as **#344 (personal-assistant idea, to design)**, **#380 (personal-assistant proposal, on hold)** and **#381 (personal-OS vision, on hold)**. No personal-assistant code exists. What exists is the business-side substrate: wallet, end-user accounts, plans, storage, the durable engine and the Bale hub.

## Product

| Issue | In plain words | State | Relevance | Status |
|---|---|---|---|---|
| #344 | Personal AI assistant for individuals in Iran; an individual as a "business of one" | open | high | design only, no spec |
| #380 | Assistant that becomes your own software; consumer product on Karbaft infrastructure | open, **on hold** | high | not started |
| #381 | Personal digital OS for human life (Karbaft Core / Business / Houshkar Personal) | open, **on hold** | north star | not started |
| #178 | AI-native business OS: understand → propose → approve → act → audit | open | high | partial (assistant and changesets exist) |
| #179 | Universal changesets (propose create/update on any entity) | open | medium | partial: only 4 `page.*` commands |
| #181 | Personal-data placeholders: AI sees `[phone-1]`, system fills real values on approval | open | high (privacy) | not started |
| #326 | Goals and a background agent per business | open | high | not started; engine substrate exists |
| #333 | The assistant interviews the business (onboarding conversation) | open | medium | not started |
| #184 | Roadmap: segments × geographies × markets (individuals = step 1) | open | medium | not started |
| #427 | Port 6: houshkar, decide site vs product (existing paid caption product) | open | medium | needs founder decision |

## Architecture and intelligence

| Issue | In plain words | State | Status |
|---|---|---|---|
| #459 | MCP server design and how an agent learns a business's context | open, needs-spec | no MCP in code |
| #539 | Universal agent/workflow architecture (skills, memory, goals, autonomy 0–5) | open | docs only |
| #234 | Which commands must never be agent tools (approver executes) | open question | not started |
| #235 | Risk tier R3 meaning; a role reading sensitive data cannot hold write commands | open question | not started; fails closed |
| #382 | Engine phase-A gaps (wallet hold on model calls, alerts, approvals) | closed | **done** (PR #408, wallet pays for engine model calls) |
| ADR 0025 / PRs #220, #227 | Durable governed agent runs; approver executes | merged | in code, **not in production use**; no run creators or roles |
| #359 | AvalAI multimodal: voice, images, OCR, PDFs, embeddings | open | not started; adapter is text-only |
| #297 | Assistant accepts voice, images, files in dashboard chat | open | not started; message content is a plain string |
| #180 | Bale multimodal intake | open | parked as envelope #575 |
| #575 | Parked: envelope (kernel spine, then Bale photo/voice path) | open, parked | waits for founder go |
| #293 | RFC: media pipeline v2 | open | research |
| PR #11 | Business agent with changesets | merged | done (text chat) |
| PR #163 | Knowledge: Persian FTS5 search | merged | done (keyword only) |
| #172 | Bale assistant bug: stray `*`, over-claiming self-description | open | not started (Persian reply quality) |

## User experience, accounts and money

| Issue | In plain words | State | Status |
|---|---|---|---|
| #342 | Owner app for Android/iOS in Bazaar and Myket | open | not started; PR #409 Android spec draft |
| #337 | Companion app (SMS gateway, notification capture) | open, parked | not started |
| #192 | Phone-code sign-in for operators | closed | **done** (PRs #375, #376; SMS only) |
| #91 | End-user accounts with SMS sign-in | closed | **done** (PR #113) |
| #448 | Branded public sign-in and member area for end users | open | partial |
| #198 | Customer portal on karbaft.ir | open, **on hold** | not started |
| #59 | Wallet and AI usage charging (prepaid wallet per site) | closed | **done** (PR #66) |
| #61 | Payments capability, Zibal, wallet top-up | closed | **done** (PR #67) |
| #517 | ZarinPal provider | closed | **done** (PR #543) |
| #92 | Plans and end-user payments | closed | **done** (PRs #114, #157) |
| #117 | Wire signed-in end user into storage and plans, quotas from plans | open | not started; stubs remain |
| #90 | File storage capability | closed | **done** (PR #115) |
| #446 | Per-end-user wallet and charge-before/refund tool run | open, needs-spec | **blocked**: the real product repository is unknown |
| #527 | AI and agent unit economics (cost per message by model class) | open | **empty research shell, no numbers** |
| #175 | Founder checklist for commercial launch (markup, free-tier cap, minimum top-up) | open | undecided |
| #197 | How customers pay Karbaft (plans, trial, wallet, invoices) | open | not started |
| #356 | SMS reliability (two network paths, fallback) | open | not started |

## Privacy

| Issue | In plain words | Status |
|---|---|---|
| #34, #36, #38, #53 | Audit allowlist, safe event payloads, retention sweep and erasure, login throttle | **done** |
| #181 | Personal-data placeholders before AI call | not started |
| #323 | Import/export everything a business owns | not started |
| PR #74 | Persian privacy notice | merged (page unpublished) |

## Overlaps

- #344 ⊂ #380 ⊂ #381: one product, three scopes (idea, proposal, vision).
- #178 and #380 repeat the same loop for business owners and for individuals.
- #297, #180, #359, #334, #575: all concern voice, photo and file input; different seams, same capability.
- #342, #337, #338: three mobile/device ideas.
- #198, #193, #448: overlapping identity work.
- #459 and #539: tool and context exposure defined twice.
- Pricing: #521, #524–#532, #197, #170, #175; many point to files that exist only in **closed, unmerged PR #519**.

## Contradictions and tensions

1. **Brand.** #380/#381 propose Houshkar as the consumer face; the 2026-12-11 brand architecture says houshkar is AI-first for existing sites, and #427 says it is also a paid caption product.
2. **Voice/photos online vs local.** #359 and #297 route them through AvalAI (Iranian provider, foreign upstream models); parked #575 says personal photos and voice "never go to an online model". The assistant's whole input surface sits in the second category.
3. **Foreign providers.** FD-21 (Iranian critical path) vs #341 (Google through a server abroad) and #474 (foreign lane on `ger`).
4. **Approvals on dashboard only (FD-32)** vs a chat-first consumer assistant that needs in-chat approval (#182 suggests starting with a link).
5. **Order of work.** FD-42 says AI comes after clean-up, packs and provisioning; #380 proposes a private beta in about 5–6 weeks.
6. **"Business of one" vs per-end-user model.** #344/#380 treat a person as an instance; #446/#91/#92 treat an end user as a subject inside a business site.
7. **Wallet free mode.** #380 itself says the wallet's no-row free mode must never be the public free tier.

## Outdated statements

- #344 lists phone-code sign-in as planned; it shipped (#192).
- #380's engine "known gap" about wallet holds is closed by #382.
- #380's "~17.5 MB idle RSS per instance" is stale; measured production is ≈32–35 MB (docs/metrics.md).
- #380's timeline predates the clinic-sales priority (#545/FD-58).

## Missing decisions

Target persona and first three jobs (#344); brand; channel order (PWA, Bale, Android in Bazaar/Myket, iOS route); voice/photo data policy; instance per person vs shared store; free-tier cap, markup, minimum top-up, final prices (#175; prices are the founder's per FD-37); per-end-user wallet (#446); Persian quality gate (no accuracy numbers exist); which commands are never agent tools (#234, #235); memory and retrieval design (FTS5 keyword only today); consumer abuse prevention (none designed; #53 login throttle and #373 demo-request limit are the only related items); consent, legal texts and retention for conversations.

## Existing holds

#377 (sales loop), #378 (server dashboard), #380, #381 and #198 are on hold until the founder settles UI, AI and rebranding. #394 (outcome pricing) on hold. #575 waits for the founder's go. #545/FD-58: planning only, no blanket implementation authorisation. #540 awaits FD-55. FD-37 and FD-47: final prices and plans stay with the founder. #459 and #297 are held by FD-42's order.

## Proposed new issues (filed 2026-12-20 at the founder's request)

Filed with `claude-issue` after the founder approved. Issue numbers are in the last position of each line. The findings issue is #624 (Individual Needs Matrix findings and founder decisions).

1. Research spike: Persian quality benchmark of AvalAI-reachable models on 50–100 real prompts (feeds NEED-003, CAP-004). → **#637**
2. Fill #527 (AI unit economics) with measured tokens and cost per conversation for consumer-style chats. → **#631**
3. Check AvalAI and Kavenegar resale terms for a consumer product. → **#638**
4. Decision record: voice and photos — online (#359) vs local-only (#575), per data category. → **#633**
5. Spec: per-person identity and wallet for a personal product (unblocks #446). → **#639**
6. Design: consumer chat runtime — streaming, cancel, history, memory (outside the kernel budget). → **#634**
7. Design: inspectable personal memory ("what you know about me", NEED-002) with export/delete across derived indexes. → **#635**
8. Spec: teen-safe mode and parental policy (CAP-050) plus legal review of minors' data. → **#640**
9. Legal review: the seven questions in [privacy-and-safety.md](privacy-and-safety.md). → **#636**
10. Validation program: 10–20 interviews and a short survey ([validation-plan.md](validation-plan.md)). → **#642**
11. Decision: brand for individuals (Karbaft vs Houshkar vs new), reconciling the 2026-12-11 architecture and #427. → **#632**
12. Spike: offline-capable PWA shell and national-network-only behaviour (NEED-327, CAP-051). → **#641**

## Open questions

- Which of #344/#380/#381 should be closed, merged or re-scoped once the founder decides direction?
- Should PR #519's pricing files be reopened so #527/#524 can reference real documents?

## Sources

`gh issue/pr view` (read-only) on 2026-12-20; code audit of `dev` @ 94df145d (v0.18.13).
