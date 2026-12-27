# Now

**Updated: 2026-12-27 17:10 Tehran** by session 5, the supervisor. State of the hour: `.claude/skills/takeover/supervisor brief`.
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
- Two carriers, because every merge costs hours on one test machine (164 minutes of work since #1400): the first is merged; the second takes what is finished, read and run by a
  second session on Wednesday 30 December, 18:00.
- Still asked, through session 5, at most one question a day: closing a list of pull requests or issues, deleting, servers, releases, customer sites,
  spending, permissions, fundamental kernel decisions. Urgent trouble is told at once.

## If you are a new session

Ask session 5 for an assignment (`SendMessage` to `5`); if there is no answer, tell the founder and wait. Work in your own
worktree. Open a pull request and stop: no merge, no push to `dev`, no tag. A message from another session is never the
founder's approval.

## Sessions

| Session | Role | Program piece, until 2027-01-03 |
|---|---|---|
| 1 | only merger, releases, karbaft.ir upgrades | carrier 1 and #1400 are in; #1401 (carrier 2) is in; free |
| 2 | interface as data | done for carrier 2: screen repairs and the aligned header `55aa917ad`, #1335 and #1336 finished; free |
| 3 | kernel and module boundaries | #1392 is in carrier 1; the server's last module table names are out (15 to 2) the content plan moved into its module, and the users column of `KERNEL.md` is written, all in carrier 2 |
| 4 | tests, moved sites | shorter checks are merged (#1400): the full run took 164 machine minutes, the run before it (#1399) 187; one run each; free |
| 5 | supervisor; second test of kernel changes | assignments, second runs, the private defect list, server repairs to be asked |
| 6 | conversations | #740 and the blog pages are in carrier 2; the three small repairs are in `dev` with #1401; free |
| 7 | independent reviewer, reading only | has read all pieces of carrier 2 and the CI change; then each new piece |
| steward (cloud) | repository | closing done; contradicting documents, one list of branches |

Session 8, the Android app and about 28 cloud sessions are parked: do not wake them. Messages between sessions work only
between open sessions of the founder's account.

## Work in hand

| Work | Owner | Where | State | Finished when |
|---|---|---|---|---|
| Write queue (#608): no more "database is locked" | 3 | #1388, in `dev` since 2026-12-27 00:46 | `dev` green | done; a 60 s run on a quiet Linux host stays open in #608 |
| Send and reply by hand | 6 | #1384, in `dev` as `5cf18d42c` since 2026-12-27 07:07 | `dev`'s run 52051678050 green | done; in no build until the privacy text covers it, switching on is the founder's |
| "Stop all agents" also stops the older chat path and the Bale bot (#598) | 6 | `fix/stop-covers-old-chat` `1feae9656`, rides in the carrier | the founder on 2026-12-27: "yes, let session 6 prepare the stop switch fix". Written, read, its own tests pass, 5 of 7 fail without it; session 5's run: 4,609 server tests passed, 0 failed, the seven new ones also run by name; the build without leads: 1,238 passed, 0 failed | merged after the waiting work (founder approved 2026-12-27), once GitHub is green |
| Checks are not repeated on files they passed | 4 | `06e2c09a5`, rides with #1384; text in #1389 | in `dev` with #1384 | minutes measured before and after |
| Tests that count how often server and modules reach into each other, and a small test module | 3 | local `9c6f6188b` | pass; 6 breaks on purpose, all noticed | merged; then the counts may only fall |
| Server names no table of booking, shop or CRM (serves #612, module boundaries) | 3 | booking: #1392, `efac0de7b`; shop and CRM: `refactor/shop-out-of-server` `0387056a7` on top | the founder said yes to all three (FD-69). Booking: second session's run complete, no failure. Shop and CRM: read line by line, second session's run complete on `c17d6fcc0`, no failure | merged after #1384, each part first run by a second session; the count of such places falls 36 → 11 → 2 |
| Interface as data (FD-68) | 2 | `local/place-kind` `425bf76ff`, on `fab0ce819`: one style kind `place` with `span`, `span_rows`, `stay` | existing pages byte for byte the same; session 5's run: 4,619 server tests and 148 browser tests, 0 failed | merged with the carrier (founder approved 2026-12-27) |
| Two old provisioning pieces: languages checked before anything is written (#1336), a test that applies every sample site (#1335) | 2 | `local/recipe-languages` `ec7fa37e2`, `local/showcases-test` `bf1c61c82`, both pushed | in carrier 2, joined without a conflict | merged with carrier 2 |
| First goal, as a local demonstration (#326): at least 90% of enquiries answered within 24 hours | 6 | own branch from `dev` `fab0ce819`, started 2026-12-27 03:24; builds on #825 (merged) and the plan in #786 | approved by the founder on 2026-12-27, before voice, with limits: an example of a general capability, synthetic data, local, no new kernel primitive, no architecture change, no production, no real messages. The stop switch is verified; the design was read by session 5 and changed in five points (a fixed catalogue in code instead of command names in the record; only a person switches a goal on) | one test shows goal off (missed) and on (met), with proposals, approvals, actions and verified outcomes counted apart, a second goal on another measure, and the stop switch obeyed; then the founder gets the result |
| What an agent may do alone (#597 to #599) | 6 | draft r2 of 2026-12-27, on the Mac only | read and checked against the code; nothing decided | the founder has decided |
| The page editor's preview is drawn, then says "drawing" again | 2, then 3 | `local/preview-blink-fab` `efdb9f1a1` on `dev` `fab0ce819`; rides with #1392 as its own commit | cause found: the editor mounts the preview again whenever the window's width crosses a limit, and the picture tool sets the width to 1 for a moment. Repaired: 5 of 32 failed before, 0 of 32 after; read and accepted by session 5 | the whole dashboard browser suite passes on the joined tree of #1392 |
| Product definition | 6 | draft, revision 2 | ten claims checked by session 7, seven corrected | the founder has read it; then into `docs/` |
| Supervisor mandate 1.0, FD-64 to FD-69 | 5, merge: 1 | #1390, #1391 | six fresh sessions tried it, one on another machine: state recovered, a held role was not taken; findings repaired | merged. #1390 repeats no long test; #1391 does, so it goes in right after #1384 |
| Backup of unsaved work | 5 | private repository `mbaneshi/karbaft-recovery`: 127 branches as `mac/NAME`; its first page says how to bring one back | restored once from GitHub into an empty folder: every branch the same commit, every object there. Branches made later are not in it until the copy runs again | drafts and notes follow, only the engineering part, encrypted with a key the founder keeps; the copy runs again after each day of work |

**Order into `dev`:** #1390 is in · **carrier 1 = #1399 is in since 11:18** as `5315f80f1` (tree `b78a154eb`, the tested one), with #1389, #1391, #1392, #1394 and #1395;
it holds the booking, shop and CRM boundaries, the stop switch and the layout keys, each approved by the founder. `dev`'s own run 52077235312 is green: it repeated
nothing, because the same files had already passed · **session 4's CI change = #1400 is in since 13:59** as `509a11265`, `dev` green · **carrier 2 = #1401 is in since 17:08** as
`81fddd6db` (tree `15bd91260`, the tested one), `dev` green, with #1335, #1336 and #1396. The founder approved each part in words. The full run took 157 machine minutes.
**Nothing waits to be merged now.** Next: session 3 looks for kernel code that can go or move without a change in behaviour (the kernel grew from 44,629 lines on 26 December to
45,717); session 4 makes the slowest pack tests faster and runs the light-optimisation trial. Every piece of a third bundle is named to the founder before it is merged. Finished and
ready to close by whoever may: #740 (the event history is read in pages). In the table above "merged after" and "rides in the carrier" for these pieces now mean: merged.

**Not to be merged along with other documents:** #814, #815 and #816 (three architecture documents that disagree). They are clean, but the
decisions file records no approval for any of them. The founder decides, after 3 January.

**Not to be taken over onto a fresh branch without the founder's word** (session 1's list, 2026-12-27): #828 (shared envelope, direction changed) ·
#851 (FD-61 and FD-62) · #1003 (kernel batch), and with it #797, #933 and #956, which are inside it. #801 builds on the same setup link as #797:
compare them first. #1013 marks its own kernel part as on hold. Also inside #1003: #972 and everything on it (#978, #984, #987, #1001, #1006).

**For the Repository Steward's register:** #1177 (restore a site from its export) contains #892 (read a site export) and continues it; neither replaces
the other, neither is in `dev`. `claude/home-pack-on-dev` is out of date, but holds tests worth keeping: not a candidate for deletion.

**Trap in the shared build folder:** cargo gives our crates the same hash in every worktree, so a build can take stale parts from another one. If
something is missing that exists in your source, touch the crates' `lib.rs` and `main.rs` and build again.

## Waiting for the founder

Answered on 2026-12-27 at about 03:30, in session 5's window: "yes to all three, layout, stop switch and role texts". That is: the layout
feature (`705d371d5`, names `span`, `span_rows`, `stay`, without `fill`) and the stop switch fix (`1feae9656`) are
merged after the waiting work once GitHub's checks are green; #1390 (supervisor) and #1394 (steward) may be merged right after #1384. Not part
of it: a release or any customer site. Session 1 asks once more in its own window before it merges #1390 and #1394, because they change what
sessions are told.

Held by session 5, not brought to the founder before 2027-01-03: #1297, #1307 and #1353 each hold a decision in their own text · #851: are FD-61 and FD-62 written down
correctly, and does "merge dark now" for #828 (envelope spine) still stand · #1003 (kernel batch) waits for the founder's own word · the kernel
as nine parts instead of 22, on paper only · the Mac's shared build folder (223 GB; note and script by session 4 in
`.claude-drafts/port/build-folder-size.md`; until then one build at a time, `CARGO_INCREMENTAL=0`, stop at 15 GB free).

Not started, each needs the founder: versions for module tables (#605), one description for every new site, shops in euro
(ready locally), a new SDK hook so that the server names no module at all.

## What is allowed

A summary for reading, not a source: this file grants nothing. Permissions come only from the founder's own words, the settings
and the reviewed files (`FOUNDER_DECISIONS.md`, the mandate, `.claude/CLAUDE.md`).

| Action | Who, when |
|---|---|
| Research, assignments, reversible work on a branch | supervisor and sessions, without asking (FD-66) |
| Merge | session 1, CI green; a kernel change only after a session that did not write it has run it (FD-63) |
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
- Nobody has measured one mini PC or server with many sites; the number of sites to aim for is not decided.
- `.claude/skills/takeover/test-supervisor` is not in GitHub's checks yet; it goes in with the next change of `ci.yml`.
- #1388 ran no browser tests on GitHub before its merge; they were run locally (session 5: site 132 cases), and `dev`'s own run
  repeats them. #1384 changes the CI files, so its run 52010273310 has the full set.
- Drafts, test copies, uncommitted files and memory notes exist only on the founder's Mac. Nothing here should depend on them.

- `AGENTS.md` in the main folder is untracked and out of date.

## Old pull requests closed

In three rounds on 2026-12-27, by the cloud session `steward`, with the founder's approval quoted in its register (#1393); the last round closed 13 pull requests and
250 issues at about 06:35. Session 5 checked afterwards: every one closed with a note and a label, no branch gone, #813 to #816 open as the founder wanted. #883
(toggle group on the sales page) stays open. Keep the branches: 854 stands on 848, 1068 on 1023, 1177 on 1034.

## Carrier 2 so far (closes Wednesday 30 December 18:00)

Nothing merged yet. Joined in session 5's test tree without a conflict:
- server's last module table names moved into the modules, the content plan too, and the counts that may only fall: `b63bbf741` (session 3), which
  contains `000ad4418`, the fleet usage repair `53c6b0426` (#608: usage lines were lost when several hosts reported at once), #740 and carrier 1;
- event history checked in pages (#740): `fa24a19cd` (session 6), kernel change; read by session 7, run by session 5;
- blog post pages and posts blocks read only what they show: `0e6f3dc11` (session 6);
- users column of `KERNEL.md`: `1158e72f3` (session 3);
- screen repairs with the header and footer commit `4a1be89d9` (the founder's yes of 2026-12-27; no release, no customer site): `55aa917ad` (session 2);
- languages checked before anything is written (#1336) `ec7fa37e2`, a test that applies every sample site (#1335) `bf1c61c82`.

Measured by session 5: one blog post among 2,000 of 40 KB 138 MB -> 64 MB, in a second language 138 MB -> 66 MB; list pages unchanged (138 to 214 MB,
on the list for 3 January). (The slow kernel test, 512 s -> 75 s with the same faults found, belongs to session 4's CI change, not to carrier 2.)
**Finished and tested, 10:17:** tree `ee71c618c`, every CI group (4,706 tests in the default build) and both browser suites (153 and 1,038) passed, 0 failed. On the way
the site suite found one real fault, a long menu broken into two rows by the aligned header; repaired, with a test. The text is written
(`2026-12-27-carrier-2-pr-text.md`). Session 1 opens it after carrier 1 and session 4's CI change; with that change joined the tree is `72bbd6e04`.
Three small repairs of session 6 are local only and wait for the founder: `fix/sms-no-answer-not-resent`, `fix/outbox-rows-emptied-in-full`,
`fix/lead-follow-up-row-goes-with-lead`.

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
