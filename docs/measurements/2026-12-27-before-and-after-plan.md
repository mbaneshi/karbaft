# Before and after the refactoring: what is measured, fixed before any result exists

Written 27 December 2026, 23:30 (Tehran) by session 5, after a critique by session 7 (independent). No measurement had been reported when this was committed. A later change to this file is a new commit with its reason; results never go into this file.

**Before** = `v0.18.35` (c5f0e8562) itself. **After** = `dev` on 2 January 2027, 18:00. Work that is only on a branch by then is shown in its own column, "on a branch", never as "after". Same machine, build settings, features, data and warm-up on both. Every timed run at least three times; middle value and spread are given.

## 1. Easier: what a change costs

Tasks by rule, not by hand: all 527 commits with feat, fix, refactor or perf that changed `crates/` between 15 and 25 December, oldest first, every 52nd (ten commits), of those the 1st, 3rd, 5th, 7th and 9th.

| Task | Taken from | Kind of change |
|---|---|---|
| T1 | 5e847bc18 | a new behaviour inside one module, with what the server must know of it |
| T2 | db86e0240 | a new page block |
| T3 | 3aa222ad2 | one more entry in a table that already exists |
| T4 | 0e7e4aff3 | a visibility rule that depends on a parent record |
| T5 | db25e0204 | a decision kept at upgrade: kernel, server and dashboard |
| H1 | chosen to be HARDER now | one act that writes in two modules, all or nothing |
| H2 | chosen to be HARDER now | a new required statement every record type must make |
| A1 | what the refactoring is for | add a module: table, command, something waiting for the owner, readiness, a screen |
| A2 | what the refactoring is for | take the shop module out |

- Each task is "another one of this kind", with a brief written from the old commit only. The brief is the same on both sides.
- A fresh agent does each task on each side: nobody does the same task twice, and nobody who built the new boundaries does any.
- Counted: files and lines outside the place where the change belongs; every place a person must KNOW of (tests, baselines, notes, lists included); minutes until green.
- **Acceptance test first:** each brief gets a test of the finished work, written before any run, the same on both sides and not shown to the agent. Not passed means not finished, and is shown. Briefs and tests, H1, H2, A1 and A2 included, are committed before the first run.
- **The agent cannot read the answer:** it gets an export of its version without later history, without this file and without access to the repository over the network. Same model and settings on both sides, the order of runs mixed.
- **Three runs** for each of T1 to T5, H1 and H2 on each side, the middle one counts; A1 and A2 once. If that proves too dear, fixed now and not later: one run each, places-to-know decides and minutes are information only.
- **Counted by a script from the record of the run:** files changed plus files opened, the same on both sides. Nobody estimates "what one must know".
- **Pass:** places-to-know falls in at least five of the seven tasks T1 to T5, H1, H2, and so do minutes when there were three runs. A1 and A2 are reported apart, because they were chosen by the builders. Any task that became more than a quarter dearer is named in the summary.

## 2. Faster

| | Measured | Pass |
|---|---|---|
| For the maker | rebuild after one changed line (module, page builder, kernel); full test time; full check before a merge; pushed to merged | each is reported alone; a gain from the test machine or from test scripts is called that |
| For the visitor and owner | home page, a blog post and the owner's first screen: middle and slowest 5 %; start-up; KB to the first dashboard screen | no middle value more than 5 % worse |

**How the visitor and owner lines are counted on 2 January:** one series, planned before it starts, six runs a side in mixed order, and the middle value of ALL of them decides. A second series is never run because the first looked bad; a series broken by a fault is reported with the fault and repeated whole. Before each run the machine must be quiet; its load is recorded, and the report says the smallest change the setup could have seen. Speed on a list or a blog post is given with the number of records it was measured at.

**The likely range stands beside every verdict.** All 36 before/after pairs of the six runs a side, sorted, without the five lowest and the five highest: that is the range (about 95 %) in which the real change lies. It changes no verdict. It shows what "unchanged" can hide, so nobody writes "nothing got worse" where the test could only not see it.

**When the word "faster" may be used:** only for a line that improves by more than 5 % and by more than its own spread. Otherwise the word is "unchanged". The test site has 20 pages, 200 posts and 100 products, invented.

## 3. Safer

- **Planted mistakes, two groups, reported apart.** Group R decides: every 25th `fix` commit that changed `crates/`, 15 to 25 December, oldest first: `78c30f99c`, `936ba8849`, `43f428c6e`, `6522fc1d7`, `f02fa2ca2`, `4b1e53d2f`, `0b048ebfb`, `8bc358844`. The same kind of mistake is made again in another place. A fresh agent that has read none of the checks chooses the place and plants it; the list of places is committed before anything runs. Group B: twelve chosen by session 5, who knows the new checks; an illustration only.
- For each: caught or not, by what, how late, how clear the message. **False alarms,** on both versions: how often a check goes red on correct work. A check that goes red only because a number in a baseline must be edited is a false alarm.
- **There and back:** a site made by v0.18.35 with saved pages and waiting approvals goes to the new version and back. Same pages, same history check, approvals can still be decided. Then, on the new version, a page is saved, an approval decided and a booking taken before going back, and it is said exactly what is lost: our way back restores the copy made before the update. Apart from that: does the old program open the new database as it is, or refuse?
- **Pass:** group R catches more than before, no more false alarms than before, there and back loses only what was done after the update and says so.

## 4. Cheaper, two different things

- **Work per change:** machine minutes per merge, and ways to build a site with their lines.
- **Server per site:** memory at rest and at peak, disk, size of the program.
- **When the word "cheaper" may be used:** the same rule as for "faster", for each line alone. One getting better never covers the other getting worse.

A word (easier, faster, safer, cheaper) that does not pass is reported as "not shown", never averaged with the others. `dev` also holds ordinary work of this week, so a gain or a loss belongs to the version, not provably to the refactoring.

## 5. What got worse

Same table, same size of type as the gains: total lines with checks and baselines, new concepts to learn, added test time, extra steps for a small change, anything removed. An empty "worse" column is read as "not measured".

Known at the time of writing, not a result of this plan: compile-time switches by module name in `crates/server/src` went from 27 to 37 lines on the way to bundle 4; kernel lines went from 44,629 to 42,990 (context only, not a success by itself).

## 6. The delegation of 27 December (FD-70)

- **Interventions of the founder,** counted per day, 00:00 to 24:00 Tehran, from the sessions' own messages and the founder's: a session that stopped to wait for the founder; something typed or run by the founder in a window other than session 5's. Known for 27 December before the delegation: at least 7 stops (five sessions in the evening, `export` and `contract-file` at night), not a full count.
- **Throughput:** hours from the last change of a piece to a green full check of the exact tree in `dev` that holds it (a version that could be released), middle value; and pieces per day that got there. Before: bundles 1 to 3 of 27 December and #1383.
- **Quality:** red runs on `dev`, repairs of something merged in the same week, assignments stopped or thrown away.
- **Pass:** fewer interventions per day, more pieces or fewer hours, and no line under quality worse. Otherwise "not shown".

## Changes to this plan

- 27 December, 23:33, before any result: seven holes named by session 7 closed (when a word may be used, three runs, acceptance tests, agents that cannot read the answer, the list for group R, what the way back loses, counting by script).
- 27 December, 23:40, before any result: section 6 added, because the founder asked to see whether the delegation helped.
- 28 December, 00:24, AFTER a first pass on `b812767b8` and before the version of 2 January: section 2 says which runs count. The limits (5 %, and more than the spread) are unchanged. Reason: session 7 found that two series of three runs gave two different answers under the same rule.
- 28 December, 01:25, AFTER the series of six on `b812767b8` and before the version of 2 January: the likely range is printed beside each verdict. The limits are unchanged, and so is every verdict. Reason: session 7 found that with more runs the spread can only grow, so the rule sees less, not more.
