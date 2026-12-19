# Baseline: the opportunity atlas and content program, against what the repo already has

**Date:** 2026-12-18 · **Status:** draft for the founder, nothing approved · **Box:** none (planning and content only)
**Basis:** `origin/dev` at `424e63d`; issues, PRs, labels, milestones and project #25 exported on 2026-12-18 (249 issues, 269 PRs).
**Trigger:** a master prompt (from a ChatGPT session) asking for a "Universal Opportunity Atlas", 1,000 canonical articles in every language, landing pages, demos, price lists and feature lists, and a GitHub program of 27 epics. The prompt says that it is not an approved specification. This document checks it against the repository before anything is created.

---

## 1. Summary

1. **Most of the prompt is already in flight here, under other names.** The atlas is #280 (business knowledge map), with #283–#286 (classification backbone, business profiles, Iranian market research), #259 (licence → family), #271 (licence → features → price) and #184 (segments × geographies × markets). The content engine is #361 (FD-49). Demos are #257 and #340. Landing is #195 (FD-44, FD-47). Pricing is #170, #175, #200 and #394. Languages are the language layer (ADR 0028). **What does not exist** is an editorial master plan, an SEO strategy, a feature-availability registry with evidence, and a single tracking record that ties these together.
2. **The prompt's global reach conflicts with approved scope.** `VISION.md`, `CLAUDE.md` and the master reference (§11, §15) say Iran first, Horizon 1 is an Iranian WordPress, and international expansion is deferred until the initial offer is validated. The one approved exception is the foreign lane (ADR 0029, one client in Dubai on `ger`). A catalog of every country and language can be **recorded**, but under `PARKING.md`'s rule it is not **worked on** until it becomes the current rung.
3. **The engine cannot publish multilingual blog posts yet.** Pages in a second language are built (slices 2a, 2b). Blog posts in a second language are slice 3, PR #484, still open. The language layer supports `fa`, `ar` and `en` only, and a fourth language is a non-goal. Until #484 merges, karbaft.ir can publish articles in Persian only.
4. **Prices must stay drafts.** FD-47 says no plan goes on sale and no link sends visitors to `/plans`. The karbaft.ir pack already holds pioneer dental prices, marked "locked 1405/9/21". A price list per industry can be planned, but only as a proposal.
5. **Everything created on GitHub is public.** The repository is public, and the master reference (§16) keeps raw competitor material and sensitive commercial detail in private notes. Strategy text, pricing proposals and competitor comparisons need a check before they become issues or discussions.

## 2. What the prompt asks for, mapped to existing work

| Prompt area (its epic numbers) | Already here | Status | Gap |
|---|---|---|---|
| 1 Discovery and baseline | This document | Draft | — |
| 2–8 Atlas and taxonomies (industry, geography, language, organisation, business model, web types) | #280 knowledge map; #283 backbone (ISIC likely), #284 profiles, #285 platform models, #286 Iranian market; #259 licence families (38 families from 4,904 mojavez.ir licences, `data/licenses/`); #184 segment × geography × market; master reference §4 "Capability Atlas" (P) | Research prompts written; answers not yet pasted back; families done | Geography, language and organisation registries are not started. Website-type and business-model catalogs are not started. |
| 9 Capability and feature registry | `docs/roadmap/matrix.csv` (37 capabilities × A1–A7); `integrations.csv`; `docs/PRIMITIVES.md`; `KERNEL.md`; master reference §4 lists the statuses `unknown → proposed → implemented → tested → production-proven → deprecated` | Exists for capabilities, not for features | No **feature** registry with evidence (test, PR, live site) that the marketing pages can read. |
| 10 Workflow registry | master reference §9; engine (ADR 0025); revenue circulation #415 | Partly designed | No workflow catalog. |
| 11 AI agent and skill registry | `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md`; #178, #326; engine roles | Designed, idle (#326) | No agent catalog. Per-skill autonomy is parked. |
| 12 Scoring and prioritisation | `docs/roadmap/README.md` priority formula (reach × value × unlock × own_use ÷ effort) | Approved method | The prompt's 18-factor score would duplicate it. Extend the existing formula instead. |
| 13 1,000-article editorial plan | 3 posts on karbaft.ir (`sites/karbaft.ir/pack.json`); FD-43 "content before landing" | Lane approved, no plan | **Missing.** |
| 14 Multilingual program | Language layer (ADR 0028): `fa` base, `ar` and `en`; slices 1, 2a, 2b merged; 2c, 3, 4 open (#483, #484, #485) | Blocked for blog posts | No glossary, no translation-quality rule, no editorial process per language. |
| 15 Landing page IA | #195, FD-44, FD-47; #264 "find your licence"; #340 demo section; pages on karbaft.ir: home, demo, about, contact, services, privacy, terms, refund, dandanpezeshki | Live in part | No IA for industry, solution or feature hubs. |
| 16 Solution catalog | #271 (licence → features → price → link), #257, packs: dental, engineering, handicrafts, law-office, mobile-shop, professional, restaurant, salon | 8 packs exist | No solution record that joins pack + features + demo + price + articles. |
| 17 Demo catalog | #257 epic, #261–#265, #340 (7 demos, founder gates), FD-48 provisioning, #383, #384 | Specs written, gates open | — (extend, don't duplicate) |
| 18 Pricing catalog | `docs/business/2026-12-10-pricing-proposal.fa.md`; plans in the karbaft.ir pack; #170, #175, #200, #394; FD-20 prepaid wallet; FD-47 | Drafts only | No pricing catalog spec per industry or tier. |
| 19 International SEO | #303 (SEO tooling research), #439 (page SEO and structured data), the engine's sitemap, hreflang and canonical per language | Engine side partly built | No editorial SEO strategy. |
| 20 Editorial quality | `docs/business/README.md` (measured / sourced / assumed / unknown); FD-47's "later" rule for the assistant | Rules exist, scattered | No written content quality standard. |
| 21 Future content factory | #361 content engine (FD-49) with slices #387–#391; PR #362 design draft, unmerged | Approved direction | **Do not create a second factory.** The prompt's factory is #361 widened. |
| 22 Commercial analytics | bazdid analytics; #390 per-post measurement; #377 sales loop (on hold) | Partly | — |
| 23 Knowledge governance | `FOUNDER_DECISIONS.md` (FD-1…FD-50), `docs/adr/`, `PARKING.md` | Exists | Use these; no new decision register. |
| 24–27 Future engineering, infra, integration, partnership backlogs | `PARKING.md`, `integrations.csv`, project #25 Horizon field | Exists | Use these; no new backlog files. |

## 3. Conflicts that need the founder

| # | Conflict | Prompt says | Repo says | Suggested resolution |
|---|---|---|---|---|
| C1 | Geography | Cover all 249 countries, phased languages up to 180+ | Iran first; international deferred (master reference §11); foreign lane limited to ADR 0029 | Catalog as **data** (ISO lists cost little), and mark every non-Iranian row `catalogued`, not `targeted`. Write articles for Iran, with English or Arabic only where ADR 0029 or the foreign lane needs them. |
| C2 | Languages | Every language, as a first-class goal | `fa`, `ar`, `en` only; fourth language a non-goal (language layer §3) | Registry yes; publishing limited to `fa` now, then `en` and `ar` after #484. |
| C3 | New program vs. order of work | 27 epics now | FD-42 order plus FD-43 lanes; "new ideas → PARKING.md" | The **content lane** of FD-43 is already approved, so an editorial plan fits now. The atlas fits under #280. The factory, the agent registry and the global packs go to `PARKING.md`. |
| C4 | Where the atlas lives | New top-level `atlas/`, `content-factory/`, `demo-factory/` | #280 already proposes `data/business/` next to `data/licenses/` | Use `data/business/` (data) and `docs/` (specs). No new top-level folders. |
| C5 | Prices | Per-industry price lists in every currency | FD-47: plans stay drafts; final prices are the founder's (FD-37, `docs/business/README.md`) | Price **proposals** in `docs/business/`, in toman, marked as proposals. No public price page until the founder says go. |
| C6 | Article volume | 1,000 canonical, up to 180,000 variants | 3 posts live; the owner approves publication; Google's scaled-content policy | Plan 1,000 **topics**. Write and publish in batches of about 10, each one checked against the feature registry. |
| C7 | Article mix | 200 industry, 150 agents, 150 workflows, 100 countries… | Customers today are Iranian SMBs (dental first); the AI assistant is "later" everywhere (FD-47) | Re-weight toward the A1–A7 archetypes and the 38 licence families. Write agent and workflow articles as "how it will work" only where a spec exists, and mark them so. |
| C8 | Public GitHub | Discussions for pricing, competitive positioning, strategy | Public repo; competitor teardowns and sensitive detail stay private (master reference §16) | Post the structure and open questions publicly. Keep competitor detail and price reasoning in `docs/business/` or private notes. |
| C9 | Project fields | New fields: Initiative, Epic, Workstream, Content readiness… | Project #25 already has Lane (including Content and Landing and sign-up), Horizon, Box, Gate, Who, Outcome, Priority, Size | Reuse #25. At most one new field (`Content type`) if the editorial batches need it. |
| C10 | Labels | About 25 new labels | 27 labels, including `area:content`, `research`, `needs-spec` | Add none at first. If needed later: `content:article`, `content:landing`. |

## 4. What can go ahead now (reversible, in the repo, no runtime change)

1. This baseline (docs PR).
2. **Atlas spec v0** as an extension of #280: the record types, ids, statuses and how they join (`data/business/`). Seeded only with data the repo already has: the 38 families, the 8 packs, the 37 matrix capabilities and the A1–A7 archetypes.
3. **Feature-availability registry v0:** every feature a page could claim, with its status and evidence (PR, test, live site), built from the code and specs. This is the prerequisite for any honest feature list or landing page.
4. **Editorial master plan v0:** 1,000 topic rows (CSV), using the prompt's allocation (§5), grouped into clusters, each row linked to families, capabilities and features, with a target market, target languages and a `claim_status`. Generated in validated batches of 100.
5. **Content quality standard:** one page that gathers the rules already in the repo (measured / sourced / assumed; "later" for unbuilt features; no fabricated cases; consent; personal data).
6. **SEO strategy v0:** Persian topic clusters, URL plan inside the current engine, hreflang once #484 lands.
7. **Pricing catalog spec v0** (proposals only) and **solution record spec v0**, joining packs, features, demos, prices and articles.
8. First article batch drafts in Persian, as files for review. Publishing stays the founder's call.

## 5. Founder answers (in chat, 2026-12-18)

| # | Question | Answer | What it changes |
|---|---|---|---|
| 1 | Scope (C1–C3) | **"Global, as the prompt says"** | The atlas and the editorial plan cover every country and market as targets, not just as records. This **supersedes C1 and C3 for planning and content only**. Implementation, providers and deployment still follow FD-42, FD-43, ADR 0029 and the hard constraints in `CLAUDE.md`. Follow-up: a numbered ledger entry, plus amendments to `VISION.md` and master reference §11, which still say "Iran first; international deferred". (FD-51 is already used by the page budget, so the next free number needs checking.) |
| 2 | Publishing languages (C2) | **"All, but as roadmap"** | Every language goes into the registry and the localisation roadmap, phased. Publishing follows the engine: `fa` now, `en` and `ar` when #484 (blog posts in a second language) lands, and a fourth language only after the language layer drops its non-goal. |
| 3 | Article mix (C7) | **The prompt's allocation** (200 / 150 / 150 / 100 / 100 / 75 / 75 / 50 / 40 / 30 / 30) | The plan uses it as given. Every row about an unbuilt capability carries `claim_status` (`available`, `coming`, `vision`), so FD-47's "later" rule still holds on each page. The founder may still adjust the mix. |
| 4 | GitHub | **One tracking issue and one discussion**, plus this docs PR, on project #25 | Sub-issues come one batch at a time, not 27 epics at once. |
| 5 | Pricing (C5) | Not asked yet | FD-47 stands: proposals only. |
| 6 | Who approves publishing | Not asked yet | The founder approves each batch (FD-37). |

## 6. Sources inside the repo

`VISION.md`, `PRINCIPLES.md`, `PARKING.md`, `.claude/CLAUDE.md`, `docs/KARBAFT_MASTER_REFERENCE.md`, `docs/roadmap/README.md`, `docs/roadmap/matrix.csv`, `docs/business/*`, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md` (FD-37, FD-41 to FD-50), `docs/superpowers/specs/2026-12-17-language-layer-design.md`, `docs/superpowers/specs/2026-12-17-foreign-lane-on-ger-rfc.md`, `data/licenses/meta.json`, `sites/karbaft.ir/pack.json`, `packs/*`, and issues #184, #195, #257, #259, #271, #280, #283–#286, #340, #361, #387–#391, #415, #474, #484.
