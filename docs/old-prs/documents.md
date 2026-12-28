# Old pull requests: documents and tools

By the steward, 2026-12-28, for session 13. Compared with `train/v0.18.36` `9ca369a13`. **Nothing was closed or changed.** #813 to #816 (the Cell) stay the founder's and are not here.

The open list holds 25 documents besides those four; with #561, #1402 and #1413 that makes 28. All join the train without a conflict except #561 and #851. "Built" is read from the code, not from a running site.

**Sum:** take 9 · follows another area 1 · replaced 2 · discard 1 · founder 15 (eight questions, none urgent).

## Take (9)

| Pull request | True today? | Before it goes in |
|---|---|---|
| #829 feature gate | decided (its text: accepted 2026-12-22, all defaults) and built since (#1307) | it says "nothing here is built": correct that |
| #830, #844 seven sketches as data | true as a measurement of 22 December: 12 of 61 sections whole | say that `rail`, `span`, `span_rows` and `stay` came later, so the score is old |
| #840 shapes of layout and motion | partly overtaken: `span` by the uneven grid note, overlap by its own note, both in the train. `rail` and the header that stays are built. Only here: `fold_by`, form fields as blocks, `sequence`, the held scene | mark each item. Three files in the train point to these two notes, which are missing there |
| #902 channel hub abroad | decided (its text: accepted 2026-12-23), not built | nothing. Building waits with the foreign channels |
| #912 six interface notes | partly overtaken: choosing a pack by picture is built. Not in the train: connector (#950), swatches and text fill (#1008), live demos | mark each item. If the founder drops #950 or #1008, its note goes too |
| #1358 facts per foreign provider | facts of 24 December. ifthenpay, Stripe and OpenRouter are built since; there is no Telegram, Instagram or WhatsApp adapter in the train | it says "nothing here is built": correct that |
| #1380 country profiles | partly built: `karb-provision` and the profile of Portugal | the same correction. It also repairs the dead link in `countries/README.md` |
| #1413 `scripts/affected` | true; its own test passes with the train joined | nothing. Its owner is `contract-crate`; nothing calls it yet |

**Ready since 2026-12-28:** worker 2 brought the first eight rows up to date: eight commits on `train/v0.18.37` `a76d408cc`, documents only, head `2d89522929bd067858e15f48f123fad4db51b320`. The steward read the list of commits and files and the "what is built" marks, not every line. Take that commit, **not the tip of `claude/steward-docs-1`**: the tip also holds the page count, which stays out of `dev`. #1413 is with `contract-crate`.

## Follows another area (1)

| Pull request | Why |
|---|---|
| #1002 payment for a module's own record | the design of #1009, whose verdict is with session 3 and F. Take or discard both together |

## Replaced (2)

| Pull request | By |
|---|---|
| #1405 FD-70 | its commit is in the train (#1417) |
| #819 plan for the Cell's export | #823, `karb home export`. The plan lists eight things the export did not have when it was written, among them the way back (#892, #1177) and the commit on the host. **Copy that table to #826 before closing** |

## Discard (1)

| Pull request | Why |
|---|---|
| #1402 light optimisation on the test machine | the trial is finished and answers no: the largest Rust group took 4,102 s against 2,771 s without it, the release group 1,695 s against 1,017 s (runs 52118576784 and 52099010517, one run each) |

## Founder (15 pull requests, eight questions)

None blocks the refactoring. The last column is the steward's advice.

| Pull request | State | Question | Advice |
|---|---|---|---|
| #851, #791 envelope | FD-61 and FD-62 were reported by other sessions, never confirmed; #791 rests on FD-61. #851 is in conflict | Did you say "Merge dark now" about the envelope, and "yes, buyer's side first" about the shop? | ask together with #828, which is session 3's |
| #785, #786, #789, #793, #794, #842: skills, memory and goals, limited autonomy, reading pictures and voice, export and erase, automation | never decided, not built; each ends with its own decisions | Keep these six as proposals, and decide each when its turn comes? | yes. Put them in marked "proposal, not decided", so they are not lost. #786 is named as the plan behind the first goal |
| #774 enquiries from abroad | never decided. `leads` still has no email field | For foreign sites: a new module, or email and the rest added to `leads`? | wait for the first foreign client |
| #841 content engine | never decided. Sending a post by hand is built (#388); an agent that writes is not (#1293) | Do its five defaults hold, for example that an agent reads only published text? | decide with #1293 |
| #846 accounts | partly overtaken: colleagues, roles and switching a person off are built (#1351). Not found in the train: a link to the visitor sign-in page in the footer, and recovering a forgotten password (the login page only says whom to ask) | Do its defaults for the remaining part hold? | password recovery first; correct the text before it goes in |
| #1020 a home on GitHub | never decided, stands on #816 | none until the Cell is chosen | wait |
| #1330 one business profile for all texts | never decided, not built | Should address, phone and hours be kept in one place, and every page read them from there? | yes, after the refactoring: it removes copies |
| #1412 outreach to dental clinics | a proposal of 15 December; sales wait (FD-68) | Keep it as a proposal for when sales start again? | yes, marked as a proposal |
| #561 guard for agents | in conflict, and half overtaken: it guards the `core-change` label, which FD-63 removed. The other half, only one session merges, is still a rule and nothing enforces it | Do you still want a program that stops every other session from merging? | if yes, write it anew and small; do not use this branch. Its split of `just check` into web and Rust can be taken alone |

**Limits:** the plans were read in their status, goal, decisions and borders, not line by line. Where a text says "accepted by the founder", that is the text's word; only what is in `FOUNDER_DECISIONS.md` is confirmed.
