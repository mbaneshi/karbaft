# One closing list

> **Outcome, 2026-12-27.** The founder approved it with conditions: every unfinished requirement keeps a home, a status and a link to its first discussion; #813 stays open; no branch is deleted. So 13 pull requests and 250 issues close. **`closed-items.tsv` is the list to use**: per item its status, what is left and its home. The text below is the proposal as it was asked; two things in it were wrong or too short: #812 was not carried out in full (only stage 1 was), and the single item of 345 is now #1397, the three questions are #1398.

2026-12-27, `dev` `fab0ce819`. **Nothing here is closed.** 14 pull requests and 250 issues. Closing deletes nothing: text, comments and branches stay, and each can be reopened.

## Pull requests (14)

| Group | Pull requests | Evidence |
|---|---|---|
| Every commit is in a pull request that stays open | 850 854 881 (in 893) · 897 (in 950) · 920 926 (in 1008) · 989 (in 1293) · 1068 (in 1296) · 1366 (in 1368) | `git merge-base --is-ancestor`, each head |
| Every commit is in `dev` | 1297 1307 1353 | the same; their open questions are below |
| Plan that was carried out | 812 (shared contract crate) | #820 and #821 are merged |
| Replaced by a wider text | 813 (one engine for any entity) | #816, section 14.3, part by part |

**Open questions kept from 1297, 1307 and 1353** (not lost, not urgent, all switched off today): should the task list be in karbaft.ir's build and in the clinic and shop packs? · when a price is first set, are modules that are off given or sold? · should a buyer get an SMS when the shop confirms, since each one costs money?

## Issues (250)

| Group | Issues | Where it lives on | Evidence |
|---|---|---|---|
| 197 countries, one issue each | `country-research.tsv` | #1087, which keeps the goal and method | all made on 2026-12-23 from one text with only the country's name changed; no comment on any of them; waits under FD-68 |
| WordPress gap map, 18 areas | 298 to 315 | #316, which lists all 18 | not started, "later" in #316 |
| Pricing research | 526 to 532 | #524 | waits under FD-68 |
| Product for individuals | 624, 631 to 642 | #380 | on hold; two of them are decisions (632 name, 633 voice and photos) and go into the list there |
| W3: move filetransfer.ir onto ground (first customer) | 94 | #428 | old plan, before the site list |
| W3: Rangnameh R2 blocks and R3 composer | 95 | #670 | page blocks built (#116); the composer was replaced by the page program |
| Rework pricing: done-for-you setup + maintenance subscription | 170 | #524 | direction of 2026-12-10, replaced by the pricing issue; its open amounts (server cost, hourly value, final prices) belong there |
| Wave 2 re-plan: build and run the business by conversation (dr | 171 | #178 | rejected draft; its need is the business-by-conversation program |
| Before deploying #227: an engine config naming an unregistered | 237 | nothing left | past: that check was for one old release; the balance watch was made independent in #248 |
| #191: put the founder's §10 answers (FD-48) on the issue, so t | 268 | nothing left | done: #267 merged, FD-48 in the decisions file, #191 closed |
| Map of the founder's notes (2026-12-14): what we have, what we | 328 | #1393 | map of 2026-12-14, replaced by KNOWLEDGE_MAP.md and this data |
| Tracking: founder priorities of 2026-12-14 — payment, provisio | 345 | #1393 | priority list of 2026-12-14; its open items are own issues (#319 #320 #343 #197 #335); order now: FD-65 |
| fleet: «تأیید» sends the provision job at once, not at the nex | 352 | #353 | built: `aa6a9e9e`; live progress and the measured time stay in the other issue |
| NC-12: linked cards, section anchors, numbered section markers | 436 | #425 | built: #664; the rest is content of one site |
| Language layer slice 1: save text by its language (Arabic stor | 549 | nothing left | built: ADR 0028 slice 1, table record_language |
| Research: strategic coverage, traceability and backlog reconci | 595 | #1393 | its backlog part is done by this pass; the wider audit is outside the program |
| Kernel: the F20 line limit can be raised without the core-chan | 602 | nothing left | premise gone: FD-63 removed the label it was about |
| Backlog triage: sort the 209 open issues with the Eisenhower m | 620 | #1393 | sorting of the backlog, done by this pass; its two open calls (park the page gaps 434 to 451? is a foreign client's site down?) go to 421 and 474 |
| AI infra 4: choose one proving workload for the new infrastruc | 629 | #628 | answered: the lead follow-up was chosen and merged (#825) |

**Small thing that lives only in 345:** after signing in, the dashboard opens its home page, not the page that was asked for. Still so in `dev` (`web/dashboard/src/routes/+layout.svelte`, line 106). Kept in the register.

**Before closing:** #524 and #380 do not list their children yet, and #1087 has only the number 197. The steward first writes the list of titles and numbers, and the shared country prompts, into those three issues, then closes.

**Not on the list on purpose:** 93 (two follow-ups), 525 (competitor prices: a first pass exists only on the branch of the closed #519), 438 439 440 444 448 (a part still missing), 814 815 819 (the Cell), 826 (the same), 883 (the founder wants it open), and the research notes 281 to 293, 589 to 594 and 690 to 694, whose content is not written anywhere else.
