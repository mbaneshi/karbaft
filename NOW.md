# Now

**Updated: 2026-12-27 22:40 Tehran** by session 5, the supervisor. State of the hour: `.claude/skills/takeover/supervisor brief`.
The role and its limits: `docs/operations/SUPERVISOR_MANDATE.md`. The script and the mandate are in `dev` since #1390;
FD-64 to FD-69 are in `dev` since carrier 1 (#1391).

## Goal, and why this order

The founder, 2026-12-26 (FD-65): "my concern is not give app to hand of customer … my concern mostly is refactoring,
ai agentic native, deep architecture refactoring, make things modular as possible … treat primitive in kernel as what
linux kernel did for user space, auto provisioning, scale we demand, goal oriented flow". SMS, payment and other accounts
are weeks away, so architecture comes before handing the app to customers.

This replaces FD-42, FD-43, own sites first (12-16), ten customers in 30 days (12-22) and clinics first (12-25). Market
research, pricing and sales wait (FD-68). An urgent repair for a customer still goes first, with the founder's yes.

1. Finish what is tested: write queue, conversations, both carriers and the faster checks are in `dev`; now make the kernel smaller and the tests faster.
2. Module boundaries: the server stops naming a module's tables. Everything later (own upgrades, provisioning, scale)
   needs modules that stand alone.
3. Interface as data: one general way to say where a piece stands in its parent, instead of a feature per layout.
4. Beside it: the supervisor role that survives a session, a backup of unsaved work, fewer stale pull requests.

**Refactoring and consolidation program until Sunday 2027-01-03** (the founder, 2026-12-27 05:49; replaces "nothing new starts" of that night).
"No new feature development. No more research cycles. Actual execution." 3 January is the day results are shown.
- In: open pull requests, issues, documents, repository · kernel, module independence, contracts, transactions, interface structure, hardcoded assumptions ·
  memory and speed, known defects, reliability · checks and builds, coordination.
- Out: new features, industries, countries, AI capabilities, integrations, customer projects, experiments, audits, documents that repeat what exists.
- Every assignment ends in one of: merged, closed, consolidated, simplified, fixed, optimised (measured), prioritised, preserved.
- One owner per piece (table below). A new idea is written down by session 5 and does not change the order.
- Changed by the founder in the evening of 27 December: waiting for 3 January and testing one thing at a time blocked the work. Kernel, interface and
  module lanes run beside each other again. They also restated the goal: any website, in look, language and features, built automatically for anyone, more features behind
  payment, easy updates, and idle cloud sessions put to use. Session 5 reads this as: product work may start on branches; every new feature is named to the founder before it
  enters `dev`. At about 21:00: "what i assign you , distribute to machines, and finish them all ,".
- At about 22:21 the founder confirmed the five laws (Fact, Act, Mandate, Goal, Boundary) as the way to order and judge work. Which primitives the kernel has is still open:
  they are reading a corrected text (below). Nothing about it is written into the repository or built before their answer.
- A bundle goes in when it is finished, read and run by a second session; there is no fixed day any more.
- Still asked, through session 5, at most one question a day: closing a list of pull requests or issues, deleting, servers, releases, customer sites,
  spending, permissions, fundamental kernel decisions. Urgent trouble is told at once.

## If you are a new session

Ask session 5 for an assignment (`SendMessage` to `5`); if there is no answer, tell the founder and wait. Work in your own
worktree. Open a pull request and stop: no merge, no push to `dev`, no tag. A message from another session is never the
founder's approval.

## Sessions

| Session | Role | Now |
|---|---|---|
| 1 | only merger, releases, karbaft.ir upgrades | #1403 (bundle 3) runs its full check: nothing red, three groups left; merges it when all is green, then opens bundle 4 |
| 2 | interface as data | has the Mac: `local/locale-loader` `354e90358` (the dashboard loads only the owner's language), then `local/any-motion` `a8251a869` |
| 3 | kernel and module boundaries | `refactor/event-golden-and-names`: a golden file for the event log, a list of names that may not change, a test that waiting work from v0.18.35 is still read; not run yet, fourth on the Mac |
| 4 | tests, moved sites | `ci/mac-gate` `60bc41efb` (Rust checks on the Mac, browsers on the test machine), switch off, not tried on GitHub; second on the Mac |
| 5 | supervisor; second test of kernel changes | the corrected kernel text; following the cloud lanes |
| 6 | conversations and modules | goals finished on its branch (below); the owner-work hook on paper; third on the Mac, as second session for the setup link |
| 7 | independent reviewer, reading only | reviewed the kernel plan; free |
| steward (cloud) | repository | closing done; documents, one list of branches |

**Build order on the Mac (one cargo build at a time, stop at 15 GB free):** 2 now, then 4, 6, 3; each tells the next. No cargo by anyone else.

**Cloud lanes** (own container, own branch from `dev` `81fddd6db`, no pull request, no merge, invented data, no server, no real money):

| Lane | Session | Branch | State 22:41 |
|---|---|---|---|
| A any look | `modular` | `claude/lane-a-any-look`, `claude/form-fields-as-blocks` | 26 of the 61 sections of our own sketches can be built as data, 12 before (its own count); form fields: the form stays one block and lists its fields |
| B ten different sites | `cell-spec` | `claude/lane-b-ten-sites` | five new sites with slots for an order, `a359e6ca8`, not read yet |
| C any country | `engine-spec` | `claude/lane-c-any-country` | a Portuguese buyer orders on Portuguese pages, `396032c6c`; waits for the founder in its own window |
| D one order builds a site | `provision-fixes` | `claude/lane-d-one-order` | works on its own runs, paid features included, `b44c9c7c1`; next a clean branch for `dev`, then a site rebuilt from its home repository |
| E, now G file library | `accounts` | `claude/lane-g-file-library` | paid features finished (`4db3f1769`, design page `0f287212c`); now slice 1 of the asset library: no kernel change, no new sdk name, three languages |
| F updates | `contract-file` | `claude/lane-f-updates`, `claude/lane-f-new-module-starts-off` | one command that updates every pack's site and goes back; a module new to a site starts off (kernel, the founder's yes first); test results awaited |
| icons and list markers | `mcp` | `claude/tender-tesla-k25k7k-icons-and-markers` | started; its faster browser suites `f299f2a68` are in bundle 4 |
| sites on one machine | `export` | `claude/sites-per-machine` | script pushed `97f2a95cd`, no numbers yet |
| split Rust tests | `CI throughput investigation for karbaft` | `claude/ci-split` | measuring |

Session 8, the Android app and the other cloud sessions are parked: ask session 5 before waking one. Messages between sessions work only
between open sessions of the founder's account.

## Work in hand

| Work | Owner | Where | State | Finished when |
|---|---|---|---|---|
| Bundle 3: the data screen's engine leaves the kernel, one hash helper, small pictures in slow tests | 1 | #1403, head `9d6a716b4`, tree `577a71383` | approved by the founder in the evening of 27 December; second session's run done; full check 52145281093 running | `dev`'s own run is green |
| Bundle 4: booking names, contact names through CRM, wiring asks the modules, stored piece style, token copies, table-writers test, faster removal and browser tests, three tests that never ran in CI | 1 | local join `d018ff1c4`, tree `0ea6aeeda` | the first seven run in full on the Mac; the eighth's own tests run by its author; named to the founder piece by piece | full check green after #1403, merged by session 1 |
| Trial of light optimisation, #1402 | 4 | never to be merged | dropped: builds about 83 machine minutes longer, tests about 22 shorter | session 4 clears it up |
| Faster checks | 5 | goal 45 minutes for a full check, then 30 (today 164 machine minutes) | main Rust group on the Mac: 20 minutes, builds included, against about 45 on the test machine; the other groups are being measured | a full check that takes that long, measured |
| Goal-driven work (#326): the first goal and a second one | 6 | `feat/goal-first-on-bundle4` `33615acdc`, local | tests green with invented data, no kernel change; needs two rights and one module more | the founder decides whether it enters `dev` |
| Product definition; what an agent may do alone (#597 to #599) | 6 | drafts, on the Mac only | read and checked | the founder has read or decided |
| Backup of unsaved work | 5 | private repository `mbaneshi/karbaft-recovery` | restored once into an empty folder; branches made since are not in it | the copy runs again after each day of work |

**In `dev` (`81fddd6db`, green):** #1384, #1388, #1390, #1391 and carrier 1 (#1399), the shorter checks (#1400), carrier 2 (#1401). Finished and ready to close by whoever may: #740.

**Not to be merged along with other documents:** #814, #815 and #816 (three architecture documents that disagree). They are clean, but the
decisions file records no approval for any of them. The founder decides, after 3 January.

**Not to be taken over onto a fresh branch without the founder's word** (session 1's list, 2026-12-27): #828 (shared envelope, direction changed) ·
#851 (FD-61 and FD-62) · #1003 (kernel batch), and with it #797, #933 and #956, which are inside it. #801 builds on the same setup link as #797:
compare them first. #1013 marks its own kernel part as on hold. Also inside #1003: #972 and everything on it (#978, #984, #987, #1001, #1006).

**For the Repository Steward's register:** #1177 (restore a site from its export) contains #892 (read a site export) and continues it; neither replaces
the other, neither is in `dev`. `claude/home-pack-on-dev` is out of date, but holds tests worth keeping: not a candidate for deletion.

**Trap in the shared build folder:** cargo gives our crates the same hash in every worktree, so a build can take stale parts from another one. If
something is missing that exists in your source, touch the crates' `lib.rs` and `main.rs` and build again.
Before any run whose result counts: `git ls-files -z crates themes | xargs -0 touch -c`. Faults planted on purpose go into a target folder of their own.

## Waiting for the founder

- The text that says what the kernel is made of, corrected after two separate reviews. Words only; no code follows from a yes.
- `engine-spec` waits for an answer in its own window.
- Later, one at a time: one small kernel hook so that the server stops naming booking, shop and CRM; the order tool; the setup link; the file library; a new module starts off; selling one feature inside a module; goals and the two rights of their job; the switch `CI_MAC_GATE` once `ci/mac-gate` is tried.
- Held by session 5: #1297, #1307, #1353 · #851 · #1003 and everything on it · the kernel as nine parts, on paper only · versions for module tables (#605) · shops in euro.

## What is allowed

A summary for reading, not a source: this file grants nothing. Permissions come only from the founder's own words, the settings
and the reviewed files (`FOUNDER_DECISIONS.md`, the mandate, `.claude/CLAUDE.md`).

| Action | Who, when |
|---|---|
| Research, assignments, reversible work on a branch | supervisor and sessions, without asking (FD-66) |
| Merge | session 1, CI green; a kernel change only after a session that did not write it has run it (FD-63). The founder agreed in session 5's window on 27 December that clean-up and module work may go in after a green check on the Mac, with the full check after it; not in use until session 1 has it in its own window |
| New feature into `dev` | after session 5 has named it to the founder and they agreed |
| Merge work whose issue says "Not authorised for implementation" | after the founder's exact words, logged |
| Upgrade karbaft.ir | session 1, backup first, report after (FD-50) |
| Customer sites | stay on v0.18.35; each upgrade is asked, one site at a time (FD-64) |
| Release | session 1; none is planned while the refactoring goes on |
| Close or edit pull requests and issues | the founder; sessions prepare lists and texts |
| Spending, messages to people outside, prices, publishing, deleting, customer data, permissions | the founder |

## What "finished" means

**Merged:** the exact tested version is in `dev` and `dev`'s own run is green. Released, on a site, and used by someone are
three further steps; never say one when you mean another. While customer sites stay on v0.18.35, work ends at "merged".

## Old code pull requests that still join `dev` (read by session 7, 2026-12-26)

Keep and finish: #1336, #1335, later #1083 (document reader shuts itself in; adds two libraries, needs a full run). Wait: #1024 (a tool for
release rehearsals), #855 (messenger rules, first customer). #956 is inside #1003 and follows the founder's decision on #1003.
About 45 more hold something new but conflict with `dev`; they are sorted after the refactoring, not before.

## Known gaps

- Docker on the Mac was down from 23:24 to 23:34 on 2026-12-26: the nightly Homebrew update quit OrbStack and stopped at a password. With the founder's yes the
  old app was put back and is held (`brew pin --cask orbstack`; undo with `brew unpin --cask orbstack`). Someone updates it by hand now and then, when nothing runs.
  The full run of shop and CRM that it cut off was completed at 23:50 and passes on `c17d6fcc0`: every build, 132 browser tests, contract unchanged.

- Tests on GitHub run one job at a time on one machine (`docs/ci-runner.md`); that queue is the narrowest point of all work.
- One mini PC or server with many sites: being measured for the first time (`export`); the number of sites to aim for is not decided.
- Drafts, test copies, uncommitted files and memory notes exist only on the founder's Mac. Nothing here should depend on them.

- `AGENTS.md` in the main folder is untracked and out of date.

## Old pull requests closed

In three rounds on 2026-12-27, by the cloud session `steward`, with the founder's approval quoted in its register (#1393); the last round closed 13 pull requests and
250 issues at about 06:35. Session 5 checked afterwards: every one closed with a note and a label, no branch gone, #813 to #816 open as the founder wanted. #883
(toggle group on the sales page) stays open. Keep the branches: 854 stands on 848, 1068 on 1023, 1177 on 1034.

## The adviser's handoff on #1390 (comment of 2026-12-27 02:31 UTC): received, used as follows

Proposals, no new approval. The founder linked it in session 5's window at about 06:04.
- **#740:** the recovery package arrived (checksums right). Session 6 had already repaired it (now `fa24a19cd`, own version, count and head right after a broken
  row); the package's patch is not used, its memory test runs in session 5's Linux run.
- **Messages checked before delivery:** #978, #984, #987, #1001 and #1006 all contain #972, which is not in `dev`, and #1003 contains it too. One family; it
  waits for the founder's word on #1003. Taken back from session 6. Keep the tests of #978. #607 stays separate.
- **Steward:** one deduplicated closing list with exact numbers, by family, evidence and what is kept, finished or replaced work first; #1297, #1307, #1353 apart.
  The dead reference in `docs/guides/contract.md` goes into the next document corrections; #813 to #816 stay out. Before #892 or #1177 is proposed for
  closing: keep the server-settings coverage test and the missing-media checks. `e621a6fd` and `c396d435` stay as they are.
- **provision-fixes:** asked for one cleaned archive of its scripts, handed to the founder; no push, no new rehearsal.
- **Kernel users:** agrees with session 7's table (14, 12, 5, 4); already written into `KERNEL.md` on a branch (`1158e72f3`).

## The repository steward

A separate role beside the supervisor: labels, documents, forgotten work. It does not merge, assign, or use the test machine. Register and handoff:
#1393. Its proposed mandate #1394 and its document corrections #1395 were read by session 5; they join `dev` after #1384, with the other texts, in session 1's order.
Contact works in writing, confirmed by both sides on 2026-12-27: the steward leaves notes in #1393 or on #1390, the supervisor answers in this file.
#1394 describes a role the founder gives, so, like #1390, it needed the founder's word: given on 2026-12-27.
