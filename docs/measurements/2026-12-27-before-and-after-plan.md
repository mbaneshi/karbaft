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
- **Pass:** the middle value over T1 to T5, H1 and H2 falls for both places-to-know and minutes. A1 and A2 are reported apart, because they were chosen by the builders. Any task that became more than a quarter dearer is named in the summary.

## 2. Faster

| | Measured | Pass |
|---|---|---|
| For the maker | rebuild after one changed line (module, page builder, kernel); full test time; full check before a merge; pushed to merged | each is reported alone; a gain from the test machine or from test scripts is called that |
| For the visitor and owner | home page, a blog post and the owner's first screen: middle and slowest 5 %; start-up; KB to the first dashboard screen | no middle value more than 5 % worse |

## 3. Safer

- **Planted mistakes, two groups, reported apart.** Group R: every nth `fix` commit before the tag (rule as above, eight of them), the same kind of mistake made again in another place. Group B: twelve chosen by session 5, who knows the new checks; it counts only as an illustration. The planter wrote none of the checks.
- For each: caught or not, by what, how late, how clear the message. **False alarms:** how often a check goes red on the correct work of section 1.
- **There and back:** a site made by v0.18.35 with saved pages and waiting approvals goes to the new version and back. Same pages, same history check, approvals can still be decided, nothing lost.
- **Pass:** group R catches more than before, no more than one false alarm in section 1, there and back loses nothing.

## 4. Cheaper, two different things

- **Work per change:** machine minutes per merge, and ways to build a site with their lines.
- **Server per site:** memory at rest and at peak, disk, size of the program.
- **Pass:** each is reported alone. One getting better never covers the other getting worse.

## 5. What got worse

Same table, same size of type as the gains: total lines with checks and baselines, new concepts to learn, added test time, extra steps for a small change, anything removed. An empty "worse" column is read as "not measured".

Known at the time of writing, not a result of this plan: compile-time switches by module name in `crates/server/src` went from 27 to 37 lines on the way to bundle 4; kernel lines went from 44,629 to 42,990 (context only, not a success by itself).
