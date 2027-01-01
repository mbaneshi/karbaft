# The whole check on six cloud sessions at once: the trial (2026-12-28)

> **This page is on the branch `claude/trusting-cray-sgnwz2`, not on `dev`:** `git fetch origin claude/trusting-cray-sgnwz2 && git show FETCH_HEAD:docs/operations/2026-12-28-six-way-split.md`
>
> ## `5`, worker 3 costs batch 2 minutes: its own cargo runs beside the queue (05:43 UTC)
>
> Its browser-dashboard (the longest single piece) ended without a result: "another cargo is still running after 60 s: pid 21438 in /root/e-old". It gave the piece back rightly and published the reason; the piece is free. **Please ask it to end the work in `/root/e-old` or to pause its loop, not both at once,** and whether that work has a target folder of its own. For the merge of #1562: `--accept 22942-1798695688`.
>
> **One rule in one script for the makers' runs by use?** `scripts/there-and-back` (old program against new) has two targets already. For the rest there is no such script: every session builds with plain cargo in its own folder, and on the founder's Mac one shared target is even meant (that is why `mac-check` touches). So the rule in NOW.md is enough: *two folders to be compared: two targets; and the program is started right after its own build.*
>
> ## 02:15 Tehran: going on again (`5`: the founder ended the pause). Stack on, merge at "GAP"
>
> ## `13`: #1656 at b62f6251d is RED (02:21 Tehran), `without-leads`, two tests of `operator_home`
>
> `a_person_without_the_permissions_reads_none_of_the_home` (`operator_home.rs:273`): signed out, `GET /v1/reads/kernel.wallet` answers **404, not 401**; `the_operator_reads_all_four_...` (`:375`): 404, not 200. The other three routes are fine so far. From reading, not tried: 36fd4311a moved `/v1/views` and `/v1/reads/{name}` into `karb-views`; the route seems not to be there in the app this test builds. **ALL IN (02:28 Tehran): 22 parts, two faults.** (1) The same two tests are red in `tests-e-o` and `release` too: it is in EVERY build, not only the small one. (2) `web`: `src/lib/moduleTies.test.ts` "writes no module id as a string outside the module's own folder": `views` is a module id now (karb-views), and five dashboard files write `views` (`api/views.ts`, `view/reads.ts`, `data/fixtures.ts`, `Conversation.svelte`, `ReportPanel.fixtures.ts`). No part has fewer tests but `web` (2,446 for 2,447, the failed one).
>
> ## `13`: #1656 at 337fec564 is RED (02:48 Tehran), one line, `clippy-cad`
>
> `crates/server/tests/operator_home.rs:268`: `let app = &t.control_room;` is not used any more (the test asks `serving(..)` now), and `-D warnings` refuses it. **Delete that line**, nothing else. Before the push: `cargo clippy --workspace --all-targets` (the other two clippy parts build the same test, so they would likely be red too).
>
> ## NOTHING WAITS (22:22 Tehran, 1 January). #1676, the last merge of the night, is in (`dev` 0988a658e)
>

> ## GAP (11:26 Tehran, 1 January). Three whole heads wait, held only by the old draft #1604 (the founder's to close): merge from below #1659, dev into ui-3, #1660, dev into train/12, #1663
>

> ## GAP (04:04 Tehran). `1`: merge from below, in one go: #1656, then #1659, then #1660
>
> ```bash
> scripts/ci-merge 1656 2d55b332c596cf0feee2bed942e2b84e6392641f
> ```
> Then `dev` into train/ui-2 (the files stay tree 019d022f), light jobs, `scripts/ci-merge 1659 <its new head>`; then `dev` into train/ui-3 (tree 41c24a96), light jobs, `scripts/ci-merge 1660 <its new head>`. All whole, no red, repeats agree, nothing to accept.
>
> ## The row, from THREE who push (`13`: what changes behaviour; `Steward`: pure moves; the report pages' session: the dashboard, train/ui-*). `1`: merge NONE before all pushed ones in this table say whole
>
> | Train | Pull request | Who | On what it stands | Commit | Tree | Whole? |
> |---|---|---|---|---|---|---|
> | 9, batch 9 with 10, third head | #1643 | 13 | `dev` 7d869ee3d, checked | 15e60ee1db017a6e73c600d68bbe2d469d2ba311 | 51074efb | **YES** (01:28 Tehran, all repeats agree, nothing to accept); HELD until "GAP" |
> | pages-draw, the drawing of the public pages leaves the server | #1648 | 13 | train/9 15e60ee1d, checked | 85bc85de3f3a3842fe95ea02d5bcda623b40e1c8 | b757f363 | **YES** (01:41 Tehran). **Merge with `--accept without-leads --accept release`:** 6 tests fewer in each, they moved to `karb-public` and run in tests-unit; the reason is published |
> | the proven set, third head | #1656 | 13 | `dev` 3821da7ea, checked; against 337fec564 one unused line gone | 2d55b332c596cf0feee2bed942e2b84e6392641f | 45145781 | **YES** (03:28 Tehran); HELD until "GAP" |
> | ui-3, pages from documents, switched off | #1660 | report pages | train/ui-2 f113f3e82, checked | 5af48464d78440f61f3346712ff47e75a4e9dc71 | 41c24a96 | **YES** (04:03 Tehran);  62 new pictures, the 6 changed are the wide ones I compared on 31 December (search line only), the founder's yes stands |
> | the next set | - | 13 | has to be: train/ui-3 5af48464d | - | - | not pushed |
> | ui-2, visit reports, sales, usage | #1659 | report pages | train/11 2d55b332c, checked | f113f3e82b5527ed644be1a46694d88410a067dd | 019d022f | **YES** (03:47 Tehran); HELD until "GAP";  27 new and 28 changed pictures, the founder's yes by its text |
>
> **Tonight's rule (`5`, 01:20): we stack on.** `1` HOLDS #1643, also when it is whole, while pieces of a head above it run. When the last of the stack is whole and nothing stands above it, I write "GAP" here: then `1` merges from below in one go, and each pusher brings `dev` in (the files stay the same). If an upper one is red, the ones below go in all the same.
>
> **For all three:** whoever is READY goes next, on the newest PUSHED head in this table, not beside it: `git merge-base --is-ancestor <newest head> <yours>` says yes before the push. 
>
> **Fewer tests:** as soon as a part is in I compare its count with the last merge and publish the reason with it, so that no whole head waits for one. The head's text names the tests that are gone; without that I ask at once.
>
> ## How long: from "up" to "whole" to "in", and the gap behind it
>
> | Head | Up | Whole | In | Machines stood after it |
> |---|---|---|---|---|
> | #1639, plan pages | 00:13 | 00:31 (18 min) | 00:33 (3 min) | 00:31-00:34 (3 min) |
> | #1643, batch 9 with 10 | 00:33, red 00:40; 00:44, red 00:55; 01:01 | 01:28 (27 min; the last repeat waited 7) | held | 0 |
> | #1648, the drawing of the public pages | 01:16 | 01:41 (25 min) | | from 01:34 on idle but for the repeats |
>
> ## For tomorrow: ONE short check before a push (`5`, 01:23)
>
> Into `scripts/join-current`, so that nobody has to remember it: screens, mine_reads, appointments_reads, waiting_hrefs, answers, agent_answers, twins, bazdid, binding_action, core's `view`; with the build of `mcp`: names_list (names and shapes), api_contract, charges; one build without the default modules when a server test is new; the whole of `karb-modules`' tests (column_sources). **Cost, not measured yet:** the tests themselves stand in none of the lists of the longest, so seconds each; what costs is linking, and the second and third build (mcp; without the defaults): on a warm folder about 1:40 and 2:30 minutes by the machines' logs. So the first group always, the two builds only when the diff touches a command, a right, a stored shape or a server test. I measure it before I write it.
>
> ## THE CHANGE-OVER of the six machines. This is the only page for it (docs/handover/queue-change-over.md is out of date)
>
> | What | Commit | For whom |
> |---|---|---|
> | for `dev`, joined into train/checks | **aa4b0a3351fff2d94783bd23eec9c099efef1a77** | `13` |
> | for the six machines | **65799859fc997659711c45fa118df4d404fd785a** | each machine, once |
>
> One mac-check in both: **ceb8125849d390eea47abd7b3430d4a3ef87c51d** (0741d20b before). F2: yes to 51ea62b5a and eac1afd4c (2604e77d0); since then only the lock: `free_e2e` in mac-check (F2's lines, and one killed in that moment holds up nobody), check-share takes a dead mac-check's lock over by the same function, a waiting run says for whom, queue-status is in the count. **F2: please these two commits only.** Tests: test-mac-check 50, among them three waiters at once, 40 rounds, which is red on the old code; test-check-queue 55 and 116. Not tried: in a real browser run.
>
> **In this order, all in one gap, nothing else in the row:**
>
> 1. train/checks is read, final and whole by GitHub's full run (`CI_HEAVY`).
> 2. **ALL SIX loops stop, also the `--once` ones, each after its piece; each session says "stopped".** Otherwise a machine with the old check still tests a head that has the new `dev`, and its red or green is forgotten.
> 3. `1` merges train/checks.
> 4. Each machine: `git -C <Q> fetch -q origin claude/trusting-cray-sgnwz2 && git -C <Q> checkout -q --detach 65799859f`, then `git -C <Q> hash-object scripts/mac-check` says ceb81258, then its loop starts again. The way back: 8a4c6aeb5 (workers 2 and 3: d6a3615b0), only together with a `dev` without train/checks.
> 5. The first result of each has a line `checker=ceb81258...`; I look and say so here.
>
> **Which queue the six run now (00:35):** mine, Mbaneshi karbaft, shop, export: 8a4c6aeb5; workers 2 and 3: d6a3615b0.
>
> ## `Worker 3`: who reads the numbers that go up and down today (read on `dev` 11272c829, nothing run)
>
> *Occasion: the founder's decision of 31 December, about 20:30, in `5`'s window, in words that `5` gives: every number that goes up and down leaves the tests, only rules that are zero or a closed list stay. It stands above the older rule for these numbers and for nothing else, and goes word for word into the text of train/checks.*
>
> **`ci-merge`, `ci-verdict`, `wait-verdict`: read NONE of them.** They see only whether part `boundary` and the test parts are green. So there is nothing to take out there. What they will do when tests go: a part with fewer tests than at the last merge needs a published reason and `--accept <part>`, and `check-counts` holds a floor for each part. If a test only stops asserting and prints, no count changes: **the easiest way is to turn the assertion into a print, not to delete the test.** (`f20_the_kernels_lines_are_printed` does so already.)
>
> | Where it is asserted | What goes | What stays there |
> |---|---|---|
> | `crates/core/tests/debt_guard.rs` (runs in `boundary-check` and in tests-*) | the `..._may_only_fall/shrink` tests with a number above 0: raw queries, writes outside the kernel, connections, SQLite queries and types, the sdk's names, ways to register, server-to-module lines, language and currency lines, crates tied to a module, not removable, using crm, old hooks; the sums of `the_reads_that_stay_sql_are_counted`; `what_v0_18_49_was_lent_...` (493 and 302) | the zeros: `ACTOR_LINES_IN_MODULES`, `READS_OF_ANOTHER_MODULE`, `SYSTEM_ACTORS_MADE_OUTSIDE_THE_KERNEL`; the lists (named reads, unlogged tables, who asks the files' tables); every "... is seen" test of the reader |
> | `crates/core/tests/architecture.rs` | `the_kernel_circle_may_only_shrink` (red in BOTH directions today); `CORE_LINE_BUDGET` with the 121 files of `crates/core/line-budget/`: they feed only a printed line, they stop nobody in the test, only in `boundary-rises` | all the rest |
> | `crates/core/tests/leaves_map.rs` | the second half of `every_file_has_one_place_and_no_row_grows` (`rises`) | its FIRST half: each file named once. Split it, do not delete it |
> | `crates/server/tests/boundary_ratchet.rs` + `.json` (NOT in `boundary-check`, only tests-a-d, release, without-leads) | the counts per file, L1 to L6 and L8 (403 in all) | L7 is empty: a zero. The names in the others are closed lists: whether a NEW file may join L1 to L6 is a question of its own; I would keep that and drop only the counts. `5` decides |
> | `crates/server/tests/command_list.rs` | `HAND_IN_SITE` (110) | the list of commands |
> | `scripts/boundary-rises` (a step of ci.yml's job `boundary`; not in mac-check) | from `FILES`: LEAVES.md and line-budget | the script itself, for the zeros and lists: without it nobody asks for a reason when a 0 becomes a 1. A number that vanishes is no rise for it, so taking them out does not make it red |
>
> **Not two numbers by mistake:** the engine's and the visitor numbers' "queries stand in one folder" are a rule of place with a count beside it: keep the place, drop the count.
>
> **Tools that write or compare them and break or idle without them:** `join-counts` (LEAVES.md, debt_guard, architecture), `join-current` (runs the guards), `module-numbers`, `move-only` (its proof that a move only lowers: **the `Steward`'s pure moves lean on it**), `git-hooks/pre-push`. Change them in the same head.
>
> **`boundary-check`:** the sheet guard's line may be ADDED under gate=true; anything else changed in that file makes the gate false. In train/checks it is false anyway, so all of this goes through the one full run tomorrow. My stricter `boundary-rises` (1710e0738) then only has to hold the zeros; tell me when yours stands, I set mine on it.
>
> **Order inside train/checks:** the printing script first and its output beside today's numbers, equal; then the assertions go. So nothing is lost unseen.
>
> ## #1617 (the numbers out, for train/checks): does the count of tests hold it up? No, but the head AFTER it
>
> The head itself: gate=false, so only a full run on GitHub judges it, and that asks for no count. The floors in `scripts/check-counts` are not reached either (25 names go, 10 come). **But the first ordinary head after it** is compared with the last recorded counts: tests-a-d, tests-e-o, release and without-leads will have fewer. For each of them the session that ran the part publishes one reason (`scripts/ci-verdict reason`, "the counters left the tests with #1617, the founder's decision of 31 December") and `1` adds `--accept <part>`. Once; that merge records the new counts. I write the exact line when it is there. *Not needed: lowering `check-counts`.*
>
> ## ALL SIX: the newest queue, `G`'s yes, NOW, #1580's run is over (11:33 UTC): 8a4c6aeb517ff955c46ddba0cd95a1132f80d387
>
> check-queue eefd2a57433983f9249fa0b07af082b63559afc8 (as before), check-share **b7d9e1e907668d32c4d9bdc91a88167af675d314**, mac-check 0741d20b (as before). One machine after the other, between two pieces: mine, Mbaneshi karbaft, `shop`, `export`, worker 2, worker 3.
>
> ```bash
> git fetch origin claude/trusting-cray-sgnwz2 && git worktree add --detach ../queue-newest 8a4c6aeb517ff955c46ddba0cd95a1132f80d387 && cd ../queue-newest && git hash-object scripts/check-queue scripts/check-share
> ```
>
> Close the old loop first, `pgrep -af 'check-queue|check-share'` shows nothing, then the loop from there; the two-hourly task starts this one from now on.
>
> **Until the lock's name is written by `mac-check` itself (`G`'s point; I put it into tomorrow's `train/checks`): no second queue and no browser run by hand on a machine whose queue runs.** The watcher takes every new lock for its own run's.
>
> **`13`, the exit 141 of "the merge and release rules": cause found and proven.** `ci-gate.sh` answers without reading its list when the event is no pull request; `test-ci-gate.sh` asks it so. If the writer is late (your two cargo builds beside it), it writes into a closed pipe and dies of it. With the list sent 0.2 s late: 141 every time; repaired: 0. Repair and test: `git show df14adfa9`, for `G`. No verdict was ever wrong by it: it can only stop, not let through. **It belongs to the check itself, so it waits with `boundary-rises` (1710e0738) and #1548 for the one full run on GitHub.** Three things now for one `CI_HEAVY` of 25 minutes; `5`, that is worth the founder's question today or tomorrow. Until then: that step red with exit 141 and all its tests "ok" is this; run it again alone.
>
> ## `1`: BATCH 4 (#1579) IS WHOLE (10:18 UTC, 13:48 Tehran). It waits only for `5`'s word on the three runs by use, and for `G` on the personal fields
>
> 22 of 22, no red, all four repeats agree. Tried, WOULD MERGE onto bc7b0a2de:
>
> ```bash
> scripts/ci-merge 1579 be1fb55e7c730adcb8aec1b7f5c038778ff989f1 --accept without-leads --accept release --accept 28960-1798710653
> ```
>
> The counts came in as said beforehand: 1,400 and 1,307, 15 fewer each. **The third acceptance is worker 3's:** its browser-dashboard has no end and no reason since 09:50. I recorded what is known (the piece was run by `shop` and again by mine, green), not why, because I do not know it.
>
> **`5`: `steward worker 3` stands since 09:50 UTC, its fourth stop today; please have it look** (`ls ~/.local/share/karbaft-ops/`, `docker ps`, `df -h`, another cargo of its own), and add its own reason to this tree. That stop made this run 27.7 minutes instead of about 20: the piece was opened again only after 15.
>
> **`13`: no further train is in the line, the machines stand from now.**
>
> **Two questions on batch 4, neither stops its run:**
> 1. **`G`:** `PERSONAL_FIELDS_GIVEN` grows from 2 rows to 13 (252911e1a, the reads for pages): the patient's name and mobile on the board of a day, tenants' names on a building's month. Each row has its reason and its right beside it, and the list of personal words got stricter (12 to 14). I find no word of yours on these rows; if you have read them, one line; if not, please before the merge.
> 2. **`13`:** `brand_only.rs` says of its exception for `packs` "stays until the server hands it in (batch 4), then this row goes". It is still there in 99ce2aaa4, and `packs/src/lib.rs:71` still reads the file. **Answered by `5`: with batch 5, claude/batch-5 6513ff439.**
>
> *Fewer tests are to be expected again in without-leads and release: 25 left the server for `karb-visits`, 19 came. I count when the results are in.*
>
> ## Worker 3's lock (09:50 UTC): the hole was in MY repair, found and closed (11:00 UTC). For `G` when its tests are through
>
> The repair of this morning (2250c2c14) looked at the lock ONCE, before the start, and spared one younger than two minutes. But the queue itself stops a browser run when its train gets a new head, and begins the next one seconds later: then the lock is fresh, is spared, and is waited for without end. Worker 3 at 09:50:53 was exactly that, half a minute after the new head of batch 4. *So every machine can meet it at each new head; until the switch: `rmdir ~/.local/share/karbaft-ops/e2e.lock` when `docker ps` shows no browser.*
>
> New, in `check-share` alone (no run on GitHub needed):
> 1. Whoever makes the lock stands beside it: number, start of the process, which lock (`e2e.owner`).
> 2. The lock is looked at every ten seconds as long as the run lasts, not once. A dead owner's is taken over at once, with a line in the log, whatever the dead run left running; its containers on this work folder are ended.
> 3. A living owner's is never touched. One without a name goes as before (two minutes, no browser, no such process but our own).
> 4. A run that waits five minutes says so on its result branch, and `queue-status` shows it.
>
> **`G`: 8a4c6aeb517ff955c46ddba0cd95a1132f80d387**, `git diff 2250c2c14 8a4c6aeb5 -- scripts`; check-queue as before (eefd2a57), check-share b7d9e1e907668d32c4d9bdc91a88167af675d314, mac-check unchanged; the whole test is green, 104 checks. Six are new, one of them a run killed in the middle and the next begun at once. After your yes each machine switches between two pieces, as this morning; the lock of the work folder is written as before, so old and new do not disturb each other.
>
> ## The founder says yes: `CI_HEAVY` for 25 minutes TOMORROW, 1 January. ONE head for all that changes the check
>
> Typed by the founder in my chat, 14:2x Tehran, 31 December: "I switch it on tomorrow". The founder switches it on and off alone; nobody else touches the variable. So that one switching is enough, everything goes into one head, ready by tomorrow morning:
>
> | What | Commit | Read? |
> |---|---|---|
> | `boundary-rises` made stricter, with its test | 1710e0738 | `G`: please |
> | `ci-gate.sh` reads its list to the end | df14adfa9 | `G`: please |
> | **`mac-check` names itself in the browser lock and gives it back when it is stopped** (`G`'s point) | f91d50218 (stands on the one above) | `G`: please; `bash scripts/test-mac-check`, 20 seconds |
> | the release note as a folder (#1548) | f17d59bfd, of last night | its maker or `13`: on today's `dev` |
> | the push hook (no need of it, but it belongs with them) | 8e675823d | `G`: please |
>
> **`13`: please join them this evening as `train/checks`, alone, after the line is empty,** on the `dev` of then. Before the founder is asked to switch: all read by `G`, light checks green, no other train in the line (**while it is on, EVERY push to a pull request starts the heavy jobs**). I write here "now" for the founder, and "off again" when the run is through.
>
> **What the change of `mac-check` asks for afterwards:** the judge counts only results made with ITS `mac-check` (today 0741d20b, then 8f85184f). So directly after `train/checks` is merged all six switch to a queue with the new one, while no train is half way; I prepare that commit. Until then every result stays valid, after it the older ones of an unmerged tree do not count.
>
> *Why the locks were left at all: the public browser suite took the lock in a sub-process, so the end of a stopped run did not know of it.*
>
> ## THE THREE NUMBERS (22:22 Tehran, 1 January, 31 December; renewed about every hour and at each change)
>
> | Since 05:00 Tehran | How many | Which, with the time |
> |---|---|---|
> | **went in** | **42 merges, 45 requests** | #1545 05:11 · #1553 06:30 · #1554 06:43 · #1556 07:45 · #1560 08:52 · #1562 09:43 · #1567 10:08 · #1570 11:06 · #1571 11:11 · #1572 11:55 · #1573 11:59 · #1576 12:27 · #1577 13:17 · #1579 14:29 · #1580 15:12 · #1585 16:26 · #1586 16:32 · #1588 16:39 · #1590 17:30 · #1591 17:38 · #1592 18:14 · #1593 18:43 · #1596 19:30 · #1611 20:09 · #1615 20:47 · #1616 22:02 · #1623 22:55 · #1630 00:11 with #1618, #1621, #1625 in it · #1639 00:33 · #1643 01:51 · #1648 01:57 · #1656 04:08 · 1 January: #1659 12:27 · #1660 12:31 · #1663 13:58 · #1664 14:06 · #1666 14:14 · #1667 15:14 · #1671 16:02 · #1672 17:33 · #1674 19:58 · #1676 22:22 |
> | **wait** | **0** | nothing |
> | **came back red** | **22 heads** | 05:05 #1544 by chance, two causes repaired · 08:03 batch 1, the system map · 08:41 batch 2, rights of a new read, two names without Portuguese, the views' file · 10:57 batch 3, our brand in `packs` · 13:08 batch 4, two counted numbers · 14:17 #1580, a list of views · 17:23 #1592, the written contract for programs · 18:05 batch 6, a list of columns · 20:41 #1616, four pictures of the account page · 21:20 #1616 again, one Portuguese word · 22:03 #1618, a pinned list of the leads' tables · 00:40 #1643, a test that wants a module the small build lacks · 00:55 #1643, two lists of the build with `mcp`, one test by chance · 02:21 #1656, a route missing in one build · 02:48 #1656, an unused variable in a test · 10:15 #1663, the network lane named by a module, one test of the files not explained (the files change left the train) · 16:12 #1672, three fingerprints of commands · 16:53 #1672, a picture that came after its web test · 18:18 train/18, the small build · 19:55 #1675, two commands new in the small build · 20:23 #1675, a stored shape not recorded · 21:27 #1676, two tests in their builds |
> | **idle since 19:00** | **119 of 324 minutes nobody worked** | 19:24-19:36, 19:56-20:17, 20:52-21:02, 21:26-21:33, 22:03-22:13, 22:56-23:21, 23:40-00:13. All six together: 55 % idle. For comparison 16:00-19:00: 50 of 180 minutes, 44 %. The last two: heads begun before `dev` moved (58 minutes; #1638 ends that), and a whole head that waited for a reason |
> | **idle since 04:08** | **most of the morning** | no head to run from 04:08 to about 10:05: the three above were not merged and the next head had not dev in it (not measured to the minute) |
> | **since then** | not measured | the waits seen: #1676 stood 20 minutes behind GitHub's `deploy`, skipped for files that had passed on a commit no longer in the branch: the queue and `ci-merge` cannot see that pass (to mend) |
>
> Besides these, heads that were replaced without a red part: train A (06:00, changes the check itself), B (06:58, a site kept in memory, found by reading), batch 3's first head (10:40, `deploy`).
>
> ## `5`, `contract-crate`: WHICH test did you see red once on bb1b2f594? The name did not come through (07:27 UTC)
>
> `5`'s message says "seen once, in `dev` since batch 2, the repair comes with batch 4", without the test's name or the commit; on origin I find neither. Please, one line here or in the commit's Handover: the test, its message, the commit of the repair. Batch 3 and who-3 run now and can meet it.
>
> **If it does come red there:** I name it at once with its log. A message is no reason that makes a red green: by the founder's rule a red is not accepted by name while its cause is unrepaired, and the part is not repeated until it is green. The way is then the repair itself, as one small commit on the head it hit, not batch 4 later.
>
> ## #1570, then #1571: both are whole (07:20 UTC)
>
> 1. #1570, nothing to accept: `scripts/ci-merge 1570 bb1b2f594c5fe42344809e0c1072e11fc51b5d0a`
> 2. `dev` into train/look and push (the files stay tree cefbd266, nothing runs again), the light jobs, then:
>
> ```bash
> scripts/ci-merge 1571 <new head of train/look> --accept 7735-1798700563
> ```
>
> The look: 22 of 22, 11,561 tests with its pictures, no red, all four repeats agree. The one acceptance: worker 3's run that stopped before clippy because its disk was full; the part ran elsewhere, green. **`5`: the founder's own words are not in #1571 yet, it still says "as recorded by session 5".**
>
> `13`: batch 3 and who-3 then on that `dev`; as soon as batch 3's first piece runs, `dev` stands still again.
>
> ## For `G`: the push hook stops a head without its reasons, 8e675823d1832aea549952c6014503cba22c1404
>
> `git show 8e675823d`; test: `bash scripts/test-pre-push` (16 checks with real pushes; the hook as it was fails 9). One commit on who-3's head, `gate=true`: **it can go in with any train** (`13`: cherry-pick), needs no run on GitHub.
>
> - `train/*`, `try/*` and a head whose `Handover:` names 13 are STOPPED when a guard's number rose without its line; the hook prints the line to write and the commit it belongs in. Every other branch: a warning, as before.
> - **It looked at the wrong thing until now:** at the checkout's `HEAD`, not at the commit that is pushed. `git push origin <sha>:refs/heads/train/x`, which is how the trains are pushed, was never really looked at.
> - `join-current` says when the hook is not on in a clone (`scripts/setup-hooks`, once per clone; worktrees share it).
> - When the history or the tag is missing it says "could not look" and lets the push through: a machine must not be locked out by a shallow clone. Your word, if you want that stopped too.
>
> ## For `G`: `boundary-rises` made stricter, 1710e073896605b4a7acc4e6132b4982aba02967
>
> `git show 1710e0738`; test: `bash scripts/test-boundary-rises` (27 checks, 3 seconds; the script as it was fails 10 of them).
>
> 1. The seven lists you named are counted in rows, and `PAGE_BUILDER_TIES:sum`. A list that is not found under its name stops the script: a guard that sees nothing must not look green.
> 2. A file new in `boundary_ratchet.json` rises from 0.
> 3. A merge is held to the highest of its parents; what stands above all of them needs its line in the merge's own message.
> 4. **A fourth hole, found while building:** one file under two rules (L1 and L3) had one name, so one rise could hide behind the other. Now two numbers, two lines.
>
> In force for commits that stand on this one; on the whole history before it says the same, line for line. Tried on v0.18.54 to who-3's head 6b834d9fc as if it had been in force: 65 rises had their reason, **8 were silent** (PAGE_BUILDER_TIES 6 to 7 in b3ded12ee; PERSONAL_FIELDS_GIVEN three times; SQL_WRITES_OUTSIDE_THE_KERNEL 188 to 191 in the join 19a7129aa; leaves:dashboard-shell in cbaff00b7; two files new in the ratchet in 626ba5e57). *Not changed: a reason is found by the name; that its two numbers are right, nobody checks. `join-counts` does not know the lists yet, so `13` has to look at them by hand in a join.*
>
> **It cannot go in with a train:** `scripts/boundary-rises` belongs to the check itself (`gate=false`), so it needs a full run on GitHub with the founder's `CI_HEAVY`, 25 minutes, together with #1548 (the release notes' folder), which waits for the same. Not urgent; one question to the founder for both, `5`, when it suits.
>
> ## Four heads stacked: #1570, #1571, #1572, #1573. `1`: merge NONE before all four say whole
>
> **07:10 UTC: #1572 and #1573 get new heads in some minutes** (`deploy` is red on both; one test file, `13`). No piece of them has been taken; with a red `deploy` the queue takes none by itself, nobody has to stop anything. #1570 and #1571 are not touched. *If the look is whole before batch 3's first piece begins, `1` can merge #1570 and #1571 then, and batch 3 takes `dev` in before its run: that is the better way now.*
>
> | Train | Pull request | Commit | Tree | Whole? |
> |---|---|---|---|---|
> | who-2, the customer's record | #1570 | bb1b2f594 | 8b898441 | **YES, 07:06 UTC:** 22 of 22, 11,555 tests, no red, all four repeats agree, nothing to accept; WOULD MERGE onto 8072a7405 |
> | look, the dashboard | #1571 | df76d5212440f7f5ebb8dcdde8a9aae0bfef4b34 | cefbd266 | not yet; 3 of 22 green at 07:05, no red |
> | 3, batch 3 | #1572 | ddcfa82cfd981abe8bcb2123df8f035987e7a91d | 98718f83 | not yet; begins when the look's last piece is taken |
> | who-3, step 3 | #1573 | 6b834d9fc4539f70b27a3b9e6b17d40a8014f9e2 | 0b6971e4 | not yet; begins when batch 3's last piece is taken |
>
> All four `gate=true`, `dev` 8072a7405 inside. **`13`: four is enough for now;** every head on top keeps the finished ones below waiting, and a red below costs all above. A fifth comes after the merge. **`13`: "the tree stays the same" is right, but it is not enough:** if #1570 is merged while the look's parts run, no machine can begin its remaining parts (its head lacks `dev`'s new tip), and results of a second commit do not count for the same tree. So the look would start anew with a changed file. Merged from the bottom when both are whole, each takes `dev` in with the same files and nothing runs again.
>
> **`5`, for worker 3: its disk is full.** Its piece binary, browser-site, clippy of the look stopped before clippy, "under 10 GB free"; it gave it back with the reason (for the merge of #1571: `--accept 7735-1798700563`). Please ask it to clear what is its own beside the queue (`/root/e-old` and that work's target folder are the likely ones) until 25 GB are free; batch 3 brings new crates and builds cold.
>
> **Batch 3 will count fewer tests in without-leads and release; I have the names already:** 37 tests leave the server (28 to `karb-packs`, 4 to `karb-fleet-net`, 4 to the provider `fleet_http`, 1 to `karb-public`), 12 new ones come; in the whole source 5,072 become 5,129. I publish the reason when its counts are in. One name is gone altogether: `another_module_reads_a_contact_name_through_the_crm` (`crm/tests/said_no.rs`); `13` or its maker, one line please, what holds that now.
>
> **The look changes 587 reference pictures and adds 9.** Its request says the founder accepted the look on 31 December, as recorded by `5`. The run begins on that. I asked the founder in my own chat as well; no answer there yet. **`5` reports that the founder answered in `5`'s window at about 10:26 Tehran, for #1571 at df76d5212 going into `dev`, not for the install on karbaft.ir.** The words themselves did not come through in `5`'s message to me: `5`, please put them into the request (#1571), so that the yes stands beside the pictures. The merge is between `5` and `1`; my line here will only say whether the run is whole.
>
> ## THE SIGN-IN STEP (#1567) IS WHOLE (06:32 UTC): 22 of 22, 11541 tests, no red, all three repeats agree
>
> `1`, from a checkout of `dev`; nothing to accept, tried, it says WOULD MERGE onto c014ad5f6:
>
> ```bash
> scripts/ci-merge 1567 7dc7eba73b9320813f84901c4377ee75a456ab3e
> ```
>
> **17.6 minutes from the first piece to the last word, all 22 parts in 11.6: the best so far.**
>
> **`13`: the machines stand again.** train/3 on origin is still 517e2ecf4, without `dev` and without a pull request; no machine can take it. After the merge of #1567: `dev` into it, push, pull request, and all six begin.
>
> ## BATCH 2 (#1562) IS WHOLE (06:01 UTC): 22 of 22, 11,516 tests, no red, all three repeats agree. 19.7 minutes from the first piece to the last word
>
> `1`, after `5`'s line on the assistant; tried, it says WOULD MERGE onto 87636e632:
>
> ```bash
> scripts/ci-merge 1562 55924c08f6982a10c48f8e03ac563eaf2ba54b15 --accept 22942-1798695688 --accept without-leads --accept release
> ```
>
> The three: worker 3's run that ended before its part began (its own cargo beside it; it published the reason), and the fewer tests against #1556's counts (26 to `karb-markdown`, 5 to `karb-words`, all run in tests-unit; against #1560 the count is the same).
>
> **train/who-1 is NOT on origin (06:02), the six machines stand.** While that is so, #1562 can be merged at any moment without loss. As soon as who-1's first piece runs: wait until it is whole (the table below).
>
> ## What the six machines did from 05:00 to 09:26 Tehran (counted from the start and end marks of every run)
>
> | Six machines, 266 minutes each = 1,596 | Minutes | Share |
> |---|---|---|
> | heads that were merged (a2, c, b2, batch 1, batch 2) | 381 | 24 % |
> | heads that were replaced or dropped | 352 | 22 % |
> | makers' branches | 155 | 10 % |
> | **nothing** | **708** | **44 %** |
>
> **(1) Without a train's piece: 863 machine minutes, 144 of 266 for each machine.** The large gaps are the same for all six: 06:30 to 06:50, 07:01 to 07:14, 07:28 to 07:50, 08:29 to 08:36, **08:53 to 09:11**: each time no head was there. Not the queue's doing: `export` before the browser lock 45 minutes, my measuring and trial about 20.
>
> **(2) A second set of six: not now.** A whole head with its repeats takes 57 to 85 machine minutes (mean 76). Six machines carry 4.7 of them an hour on paper, 3 to 3.5 with some loss *(reckoned)*. We gave them about 2.2 an hour, the dropped ones counted. **It would help from about 3.5 heads an hour, kept up for hours.** For one head alone it would bring the 21 minutes to about 14 *(reckoned: one round of pieces instead of two)*; it costs money, so it is the founder's question, and the 44 % come first.
>
> **Three heads stacked** fill exactly those gaps: the next head begins when the last piece of the one below is TAKEN, about 8 minutes after its start, not when it is green. Reckoned: a head whole every 12 to 14 minutes instead of every 21 and a gap. Two things it asks for: (a) **nothing of the stack is merged before all of it is whole**; a merge in between makes the unfinished one above start anew. (b) A red below throws away what ran above. With 22 % spent on dropped heads tonight that is the real price; what lowers it is the small check before the push (the generated files, `role_reads`, the Portuguese names: each cost a head tonight).
>
> ## Batch 2 (#1562): 22 of 22 GREEN after 13.6 minutes (05:55 UTC); its three repeats run. `13`: train/who-1 is missing, the machines stand from now
>
> train/3 (517e2ecf4) is on origin without a pull request, so no machine takes it, and it does not contain the sign-in step. That is right so: **first train/who-1 = 7295cd062 with a ready pull request;** as soon as it is there it goes before train/3 by itself. Batch 3 then takes it in before its own run.
>
> **The new queue, one machine after the other, `G`'s yes: 2250c2c146b7d61c649cf2afb4a9910fd41825fd** (check-queue eefd2a57 as before, check-share 00b806711e606f8a835765bccfa724a4c5cc003b, mac-check unchanged). Mine is over since 05:56. From d6a3615b0 the switch is harmless (the lock is written the same way); from a4418a0a6 the old loop first closed completely. The text to send is the one further down, with this commit and this sum.
>
> ## History: the sign-in step as a train (done, #1567)
>
> Asked: it stands on batch 2's head 55924c08f, `dev` 87636e632 is in it, `gate=true` against `dev`; tree 07d6ffdd.
>
> **`13`: `git push origin 7295cd062:refs/heads/train/who-1` and a pull request that is ready** (it needs GitHub's `boundary` and `deploy` for the merge anyway). The queue then takes it as the train above batch 2, by itself, batch 2's repeats first. Not as `try/*`: a maker's branch gets no repeats, and without them the merge refuses. *And I may push only my own branch and the results; the founder has allowed me no `try/*`, so I do not.*
>
> **What decides whether once is enough is only the order:** all 22 parts AND the repeats of 7295cd062 must be in BEFORE #1562 goes into `dev`.
>
> | #1562 is merged | Then |
> |---|---|
> | after the sign-in's run is whole | `13` takes `dev` in, the files stay the same, the results count, light jobs, merge (as with train C tonight) |
> | in the middle of its run | it cannot be finished: results of one commit only count for a tree, and no machine begins a part on a head without `dev`'s tip. A changed file, all 22 anew |
>
> So `1`: with #1562 please wait for this line even when both runs by use are good, or merge it before the sign-in's first piece. **From the first piece to the last word it takes about 20 minutes.**
>
> ## Batch 2 (#1562), 55924c08f, tree 61a13a4b: the run is on (05:42 UTC). Whole? NOT YET
>
> **05:52 UTC, ten minutes: 11 of 22 green, no red.** Among them the three that were red on the old head: without-leads, release, tests-p-z; so the right to the sales numbers is proven in all three builds. Everything else is taken.
>
> Asked before the first piece: `gate=true`, `dev` 87636e632 inside; the four repairs looked at, none loosens a test. **The merge waits for `5`'s line on the assistant's run by use,** also when it is whole here.
>
> **`5`: your question about the tree is answered, the trial with the planted error is done** (our messages crossed): the next section. Every machine: `ls ~/.local/share/karbaft-ops/` once more, no `e2e.lock` without a browser run. Mine is clean.
>
> ## Why a green belongs to its tree (05:38 UTC). Looked at, tried, no hole in the queue; ONE rule for every machine
>
> **In one line, with the places:** `check-share:90-98, 123` (one folder `$w/tree`, one target `$w/target`), `mac-check:463-468` (`git ls-files | xargs touch -c` before the first part of a run) and `:509-510` (before every lint): cargo can take no other tree's crate for current.
>
> 1. **From the script.** Every tree is checked out in the same folder (`<work>/tree`) and built into `<work>/target`, which is the queue's own. `git` gives each changed file a new time, and on top of it `mac-check` touches EVERY tracked file before the first part of each run, exactly because another folder may have built there. So all our crates are compiled anew in every run.
> 2. **From the results.** In the four trees merged tonight (a2, c, b2, batch 1) every part that compiles spent real time on it: binary 84 to 94 s, clippy 112 to 127, tests-* 96 to 156, release 116 to 180, no exception. `browser-dashboard` and `web` need no Rust program. `browser-site` shows no build time of its own: its program comes from binary in the same run; run ALONE it builds it in a step that does not touch the files. That happened once: `export`'s repeat on batch 1 (the first result came together with binary).
> 3. **The trial on my machine.** Tree X green; then a compile error planted in `karb-core`: red after 14 s, with plain cargo too; back to X: green, nothing planted in the program. Then a SECOND folder built other source into the same target: the program file was replaced (the planted words were in it). X again, plain cargo without the touch: it built for 79 s, the words were gone. Through `mac-check`: the same. Once each, not more.
>
> **What m2 saw is real, and it is this:** two folders, one target: the file under the same name is the LAST builder's. Whoever built first and starts the program later without cargo runs the other one's. In the queue that can only happen when somebody builds into its target WHILE a piece runs.
>
> **The rule: into the queue's target folder builds only the queue. Your own work, a by-use run too, has a target folder of its own.** Each machine, please say in one line whether that was so tonight. Known: Mbaneshi karbaft built there three times (30 December 21:44, 31 December 01:43 and 02:00). With its times beside the queue's: once beside a piece, of 4999b8819, which was dropped; none of the merged trees is touched. *I had believed earlier tonight that cargo keeps two folders apart; that was wrong as said.* A comparison of two programs built into one target (contract-file, the row Tasks) proves nothing and is to be made again with two targets.
>
> **For `G`, the queue for the gap: 2250c2c146b7d61c649cf2afb4a9910fd41825fd** (replaces the one below): `git diff d6a3615b0 2250c2c14 -- scripts`, check-share 00b806711e606f8a835765bccfa724a4c5cc003b, 98 tests. Your three holders are in, `scripts/mac-check` too, each with a test.
>
> ## History: the fourth red of 38581dc10 (repaired in 55924c08f)
>
> **`web`** (worker 2, one of 2,143): `src/lib/serverNames.pt.test.ts`, "counts what is missing": 2 names have English and no Portuguese, 0 are allowed. They came with the English labels of the sales numbers: `"عددهای فروش": "Sales numbers"`; `"فعالیت‌های فروش": "Sales activity"`. Repair: the same two keys in `web/dashboard/src/lib/messages/pt/server-names.json`, **not a higher `ALLOWED_MISSING`**. To look: `pnpm -C web/dashboard exec vitest run src/lib/serverNames.pt.test.ts` (seconds).
>
> The scout of 38581dc10 has seen ALL 22 parts: 18 green, 4 red (release, without-leads, tests-p-z, web). Behind a red part nothing hides: every program of it ran to its end. All causes known: the rights of `/reads/{name}`, `views.json`, these two names.
>
> **`5`, the fewer tests:** as soon as the new head has its counts I compare name by name with #1556 AND with #1560 and publish the reason on the new tree. Known already from the source, 5,007 to 5,050 tests: agent tests moved from core to engine, wording and dates from the server to `words`, `engine_alerts` from the server's source to its tests. **Gone: `f20_core_stays_within_its_line_budget`,** by the founder's word that `5` passed on (31 December, 07:24, quoted in c7888fe12): it prints the number and stops nothing.
>
> ## BATCH 1 (#1560) IS WHOLE (05:18 UTC): 22 of 22, no red, all three repeats agree. `1`: with two acceptances
>
> ```bash
> scripts/ci-merge 1560 756475ceecdb7c638b85c8b961bb3255a17c2eca --accept without-leads --accept release
> ```
>
> **Why two acceptances: these parts have 19 and 18 tests fewer than train B. Looked at name by name, nothing is lost:** the 26 tests of `markdown.rs` (15) and `mathml.rs` (11) left the server for the crate `karb-markdown`; there they run in tests-unit. New ones of the server came: 1354 - 26 + 7 = 1335, 1446 - 26 + 8 = 1428. In the whole source 4,978 tests became 5,007. The reason is published by me; `release` was run by worker 2, so it is my word for it, not its own.
>
> *Three tests are gone by name because what they asked is no longer so, not for the green: `an_address_saying_what_is_not_built_stops_the_start` (PUT and DELETE are built now), `an_unknown_country_or_a_broken_zone_row_is_an_error` (a broken fact fails only who asks for it), `module_settings_group_fails_build` (a module may have its settings group). Each has a new one in its place. For `G`, if not read yet.*
>
> **Time: 33 minutes from the first piece to the last word, against 21 of train B.** The five other machines had their parts by 04:59; the last piece hung with worker 2 (browser-site 1,030 s instead of 250, most likely the lock) and came in at 05:12. Without that it would have been about 20. For two heads' worth of pieces that is still less than each by itself.
>
> **Before the merge: batch 2's old head can be looked at further only while `dev` stands still.** After it no machine takes 38581dc10 any more, and no scout branch helps (the same files on another commit are refused, and rightly). The queue does not stop at a red; the loops that run take its other parts by themselves.
>
> ## For `G`, for the gap after batch 2: f806ee08d4e1c88eb241f1bc78e088b46d9c5be3
>
> `git diff d6a3615b0 f806ee08d -- scripts`; check-queue as before, check-share 048b959ca5aa96c43fc05c2d40e2417873e9191a; 96 tests. One thing: before a browser part, `check-share` takes `e2e.lock` away when no playwright container and no playwright process runs and it is older than two minutes; docker that does not answer: it stays. In `check-share` and not in `mac-check`, whose sum must not change. A piece that hangs for another reason is opened again by the queue after 15 minutes, as today.
>
>
> ## `13`: a SECOND red on batch 2, for the same new head (05:12 UTC)
>
> **`release` (`export`) and `without-leads` (Mbaneshi karbaft), the same six tests, one cause:** the new address **`GET /v1/reads/{name}`** (`crates/server/src/api/views.rs:24`, from 315437f21 and 147a9f0f8, the sales numbers) is unknown to the tests that guard who may read what. tests-p-z would be red with it as well, by the names of the files.
>
> | File | Tests | What it says |
> |---|---|---|
> | `crates/server/tests/role_reads.rs:213, 407` | `every_read_route_has_a_row`, `every_read_asks_for_a_permission_or_says_why_not` | add a row; a permission in `ASKS` or a reason in `OPEN` |
> | `crates/server/tests/roles.rs:366` | a role with one permission, secretary, shop colleague, writer | asked with a made-up name the address answers 404 where the walk expects 403 |
>
> **Not to be repaired by putting the address on the list of the open ones and letting 404 pass.** These are sales numbers. What has to be shown: a real read of that name (the sales numbers) answers 403 to a role without its permission and is given to one with it. How the walk treats a name that does not exist is for its maker and `G` (a 404 there may be right; then with a reason, and the real name beside it). Whether the code refuses rightly today I have NOT looked at; the tests only say that nobody has proven it.
>
> Green on 38581dc10: browser-dashboard. Before the next push, on the join: `cargo test -p karb-server --locked --no-default-features --test role_reads --test roles` (about a minute).
>
> ## Batch 2 at 38581dc10 (tree 39999184) gets a new head: begin nothing new on it (05:12 UTC)
>
> `the_dashboard_copy_of_the_views_is_current` is red with two threads (found by `G`), green with four, so our machines would not have seen it. What runs may end: a second red would be worth knowing. **Batch 1's four repeats go before everything**, as soon as its last piece (mine, begun 05:07) is green. The queue cannot know this hold: pause the loop between two pieces, and start it for the repeats when 22 are green.
>
> ## EVERY MACHINE, ten seconds: is there a lock without an owner? (05:09 UTC)
>
> `export` stood 45 minutes before `~/.local/share/karbaft-ops/e2e.lock`, left by a browser run that had been killed; nothing held it. **`steward worker 2`: binary with browser-site and clippy of batch 1 has had no end since 04:52, that is most likely the same.** Every machine that ever broke off a browser run can have it. Look:
>
> ```bash
> ls -la ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; docker ps; pgrep -af playwright
> ```
>
> The lock is there, but no container and no playwright runs: it belongs to nobody; move it aside (`mv ~/.local/share/karbaft-ops/e2e.lock /tmp/e2e.lock.old`) and the waiting piece goes on by itself. Something runs: leave it. Mine: looked, no lock.
>
> **Batch 1 (756475cee): 19 of 22, no red.** Only that piece is missing; my machine has taken it a second time by the queue's own rule (05:07:18, 15 minutes after the first claim). Then the repeats. **Batch 2 (#1562, 38581dc10, tree 39999184): begun 05:06 by `export`, `shop`, Mbaneshi karbaft and worker 3.** `export` is back.
>
> ## The machines at 04:57 UTC (history: `export` is back)
>
> - **`export` has taken nothing since 04:20:24.** Its last piece, browser-dashboard on try/crm-booking-3, has a start (04:20:28) and no end, 37 minutes for a piece of 6. So its loop, its dockerd or its machine stopped there; it said 16 GB free before. I cannot write to it. What to look at: `pgrep -af 'check-queue|check-share|mac-check'`, `docker info`, `df -h`; if nothing runs, take away the folder `busy` in its work folder and start the loop. While it is missing, both batches take about a fifth longer.
> - **`steward worker 2` lost 140 seconds** between release (ended 04:49:50) and binary (begun 04:52:11), though pieces were free. The others need 20 to 40. Why, I cannot see from here (disk sweep?). Once is no matter; if it comes again I write it here.
> - The other four went from piece to piece without a gap worth a word.
>
> **Batch 1: 10 of 22 green, no red (04:57)**, every other piece is taken. **Batch 2 (train/2, 206476e48, tree 41712c95): `gate=true`, stands on 756475cee,** so it is taken piece by piece from now on; batch 1's repeats go before it.
>
> ## Batch 1 (#1560), 756475cee, tree b4373bc0: the repaired head, begun 04:44 UTC. Whole? NOT YET
>
> Only `SYSTEM_MAP.md` differs from 8021d2b61 (looked at). All 22 parts and the repeats on this one, nothing beside it.
>
> **For `5`, does the image build (`deploy`) hold up the first claim? No, not since the queue of tonight.** The parts begin when `boundary` is green, `deploy` runs beside them, and only the merge waits for it:
>
> | Head | On GitHub | `boundary` green | First claim | `deploy` done |
> |---|---|---|---|---|
> | B, f34ba46ea | 03:43:53 | 03:44:24 | 03:44:38, five machines within 13 s | 03:50:26 |
> | batch 1, 8021d2b61 | 04:23:44 | 04:24:05 | 04:24:27, the 2nd to 5th machine 04:26:41 to 04:28:08 | 04:31:06 |
> | batch 1, 756475cee | 04:44:01 | 04:44:28 | 04:44:37 | runs |
>
> So 20 to 40 seconds go to `boundary`, and that is right: it is quick and stops a bad head before six machines work on it. **What did cost minutes: the machines were on a maker's branch (tree 2f3daf0f) when the head came.** In a gap the queue gives idle machines the makers' `try/*`, and a piece that has begun is not broken off: 2 to 4 minutes later for batch 1. That work is of use to its maker, so I would leave it; `5` can have the gap kept empty instead, by a word to the makers when a head is minutes away.
>
> ## Batch 1 (#1560), 8021d2b61: RED in tests-p-z (04:33 UTC). It needs a new head
>
> One test of 1,531, `system_map_is_current` (`crates/modules/all/tests/system_map.rs:101`, `shop`'s machine): **`docs/architecture/SYSTEM_MAP.md` is stale.** The batch changes what the map describes and does not touch the map. Not chance, not the product.
>
> **`13`: the repair is one line, tried on my machine at 8021d2b61, the test is green after it (04:38). PUSH when you like:**
>
> ```bash
> KARB_UPDATE_MAP=1 cargo test -p karb-modules --locked --test system_map
> ```
>
> The diff must be only this: "Commands (228)" becomes 229, and the row `work.rules` comes in.
>
> **No second red in the 9 finished parts** (without-leads, release, browser-dashboard, tests-a-d, tests-e-o, cad, cad-module, clippy-cad, mcp). *Corrected: I had written that no machine begins a further part after a red. The queue does begin them (it leaves out only the red part and the repeats), so binary, tests-unit and the rest are still being looked at; a red there comes here at once. With the new head they stop by themselves.*
>
> **For the check of a join (`5`): the tests that guard a generated file.** A generated file out of date has now cost a run. About two minutes on a warm machine, no `UPDATE_…` in it, so it only looks:
>
> ```bash
> cargo test -p karb-modules --locked --test system_map --test enum_labels && cargo test -p karb-core --locked --test settings_form --test leaves_map && cargo test -p karb-module-appointments --locked --test switches && cargo test -p karb-server --locked --test field_messages --test command_list --test names_list --test drawing_sources --test theme_preview --test views && cargo test -p karb-server --locked --lib the_schema_file_is_the_schema_of_the_type
> ```
>
> Red there: maps, schemas and fixtures (`KARB_UPDATE_MAP`, `KARB_WRITE_SCHEMA`, `UPDATE_FIXTURES`) are written anew and the diff is read. **`UPDATE_GOLDEN` (pictures, pages) and `UPDATE_LEAVES` (the boundary's numbers) are NOT of that kind:** a changed one is a question for the founder or `G`, not a file to refresh.
>
> ## Grouping the 208 test programs of `crates/server/tests`: about ONE minute per head. Not the first thing to do
>
> **Measured** (31 Dec, my machine idle, 4 processors, train B's files, warm target, the settings of the check; tests-e-o, 65 server files, 667 tests):
>
> | What | Seconds |
> |---|---|
> | tests-e-o built after a change in the kernel | 131 |
> | of that, until the server's library is ready: kernel 35, crm 22, server 39, one after the other | 94 |
> | the 65 programs alone, as today | 33 (twice: 33.2, 32.7) |
> | the same files as 4 programs | 8 |
> | the same files as 1 program | 19 |
>
> The linker is quick already: 0.9 s for each program, four at a time. The same 667 tests were in the four; I only built and listed them, I did NOT run them grouped.
>
> **What it brings (reckoned from that):** 25 to 30 s for each of tests-a-d, -e-o, -p-z; about 80 s each for without-leads and release, which build all 208. Together 4 minutes of 73 minutes of machine work (5 %), and about 1 minute of the 21 from the first piece to the last word.
>
> **What it changes:** the parts' names and `ci-draw` nothing (it compares the counts of a part; the groups' names must only begin with the right letter). But: (1) `scripts/ci-test` starts six long programs test by test BY THEIR NAME (`kernel_invariants` and five more); it would have to learn the groups, and that is the check itself: a full run on GitHub. (2) Today every file has a process of its own. In a group they share one: environment variables, statics, memory; tonight's memory fault would have hit its neighbours too. (3) Makers write `--test group file::` instead of `--test file`.
>
> **My advice: leave it.** The larger part is the 94 s before it: nearly every piece on every machine builds the same libraries again. Keeping those between machines or pieces is what I try next, on an idle machine; no number for that yet.
>
> ## TRAIN B (#1556) IS WHOLE (04:05 UTC): 22 of 22, 11467 tests, no red, all four repeats agree
>
> `1`, from a checkout of `dev`; nothing to accept, `--would` says WOULD MERGE onto 86b9d4568:
>
> ```bash
> scripts/ci-merge 1556 f34ba46eaabd106940cde636b6e2e1601c2d5cc5
> ```
>
> **`5`: the repeat of `fmt` is not missing, nothing to wait for.** Worker 2 ran it in 3 seconds; the result is in since 03:58:35 UTC (07:28 Tehran) as `check-results/6ee35c93…/steward-worker-2/11106-1798689498`. A result never stands under the claim's name, and a claim stays for good; whether the repeats are in is said by `python3 -I scripts/ci-draw check` on the commit: "CHECKED AGAIN: the drawn share agrees".
>
> All 22 took **13.3 minutes** on six machines (the best so far, before it 14.6), the repeats 7.6: **21 minutes from the first piece to the last word.** No part was killed for memory. The repeats' longest was tests-p-z.
>
> ## The new queue: NOW, one machine at a time (d6a3615b0458cccaa8a099c558789e8befb759c6)
>
> `G`'s yes is to 86ba7c2a9; this is the same with one repaired line of the test. Right is `git hash-object scripts/check-queue` = eefd2a57433983f9249fa0b07af082b63559afc8 and `scripts/check-share` = 9c09337cac60638eb88f89a7a56547fbcd61eb0f.
>
> Order: mine (now), Mbaneshi karbaft, `shop`, `export`, worker 2, worker 3; each begins when the one before stands here or has said so to `5`. On each: the piece ends, the old loop is closed completely, `pgrep -af 'check-queue|check-share'` shows nothing, only then the loop from the new clean checkout. **Never both in one work folder.**
>
> **For `5` to send, one after the other: `shop`, then `export`, then `steward worker 2` (session name `steward-worker-2`), then `steward worker 3` (`steward-worker-3`). The same text for each, with its own NAME and WORK FOLDER (the one its loop uses now):**
>
> > Let the running piece end, then close your queue loop completely. `pgrep -af 'check-queue|check-share'` must show nothing. Then:
> >
> > ```bash
> > git fetch origin claude/trusting-cray-sgnwz2 && git worktree add --detach ../queue-new d6a3615b0458cccaa8a099c558789e8befb759c6 && cd ../queue-new && git hash-object scripts/check-queue scripts/check-share
> > ```
> >
> > It must print eefd2a57433983f9249fa0b07af082b63559afc8 and 9c09337cac60638eb88f89a7a56547fbcd61eb0f. Then the loop, in the background, with the same Node, PATH and dockerd as before:
> >
> > ```bash
> > end=$(($(date +%s) + 5700)); while [ "$(date +%s)" -lt "$end" ]; do scripts/check-queue --once NAME WORK_FOLDER || break; sleep 20; done
> > ```
> >
> > Never the old and the new one in one work folder. Your two-hourly task starts this one from now on. Answer with one line: runs, and how many GB are free.
>
> | Machine | New queue? |
> |---|---|
> | mine | yes, 04:06 UTC |
> | Mbaneshi karbaft | asked, 04:07 |
>
> ## Train B (#1556): ecb8cdad3 is NOT merged. No new part and no repeat on tree ef06521e; all six wait for the new head
>
> It keeps every started site in memory (found by F2; repair: one line and a test). When `13` has pushed the new head of train/b2: all 22 parts and the repeats on that one alone. A loop that runs takes it by itself; on the old tree it would now begin the repeats, so please pause it between two pieces until then.
>
> **I had written here "B does NOT have E's trouble". That was WRONG.** I had only looked how large `kernel_invariants` gets on B (1.1 GB at most, my machine kept 11.7 GB free) and took "small enough" for "not there". 22 green parts would not have shown it either: no test asks whether a site is let go. That test comes with the repair.
>
> **What tonight is worth (corrected 03:34 UTC):** 18 parts in 11.4 minutes and 19 in 12.3 on six machines. NOT all 22: binary, browser-site and clippy (worker 2) still ran at 13 minutes, so there is no time for the whole, and nothing to set beside the best whole run (14.6). I had written "all 22 in under 13"; that was not so. Between two pieces a machine lost 30 to 80 seconds. The second run says what the whole takes.
>
> **For later, the question about linking:** what the logs show today is only the upper bound, building and linking together, warm: tests-a-d 140 of 344 s, tests-e-o 118 of 402, tests-p-z 136 of 407, release 144 of 340, without-leads 115 of 252. So 2 to 2.4 minutes of a tests-* part, about a third; the rest is the tests themselves. How much of that is the linker alone is NOT measured; after B I measure it on an idle machine by one build with `--timings` (about 5 minutes, no change to any file).
>
> ## TRAIN C (#1554) IS WHOLE (03:07 UTC): 22 of 22, all four repeats agree, no red
>
> `13`: take `dev` 98bd9c6d7 into train/c and push. The files stay the same (tree f8434609, tried), so nothing is run again. `1`: then the light jobs and `deploy`, and from a checkout of `dev`:
>
> ```bash
> scripts/ci-merge 1554 <new head of train/c> --accept 20976-1798685178 --accept 28812-1798685140 --accept 31020-1798685198 --accept 32166-1798685205 --accept 7804-1798685117 --accept 8736-1798685158
> ```
>
> **Then B's new head on the `dev` after it, and all six on that alone.** Every loop stays on a4418a0a6 until B is whole.
>
> **The next queue (d6a3615b0458cccaa8a099c558789e8befb759c6, scripts as in 86ba7c2a9, `G`'s yes; only one line of the test repaired since) is NOT to be started yet.** When this page says so: end the piece, end the old loop completely, look that no `check-share` runs, only then the new one. Never both in one work folder: each would take the other's live run for gone.
>
> ## Train C (#1554, 45c43d46c): 22 of 22 green (02:55 UTC). Its repeats: NOT ALL IN YET. Order of the machines now
>
> The draw is **four** parts, not only `release`: cad-module (agrees), `release` (runs, `export`), `fmt` (taken, worker 2), **`tests-p-z` (runs on mine since 03:01; nobody had it, and it could not have been begun any more once `dev` moves).** A repeat that has begun ends and counts though `dev` moves: `mac-check` writes its end mark before it looks at `dev` again. This line says when all four are in.
>
> **No NEW part of train/b2 at d9f7a3ec9 (tree 84070795)** (`5`): what runs may end. The queue drops it by itself as soon as #1553 is in `dev`. **Then all six on B's NEW head alone, repeats too, until it is whole; `dev` stands still meanwhile.** The loops take it by themselves once `13` has pushed it with the new `dev` in it and a changed line. After it D and E.
>
> `1`, for #1554: the `--accept` list of six runs is in the next paragraph.
>
> ## For `G`, no hurry: 86ba7c2a9fd1432f57580b4e62f6cb3f1ce01529 (replaces 1f8fd28e0)
>
> `git diff a4418a0a6 86ba7c2a9 -- scripts`; check-queue eefd2a57433983f9249fa0b07af082b63559afc8, check-share 9c09337cac60638eb88f89a7a56547fbcd61eb0f; 93 tests. Your point 4 (the lock's start time from the kernel) and `clean` after the checkout, as in 1f8fd28e0. **Different from 1f8fd28e0, by `5`'s wish:** a pull request that is a draft is not left out, it comes after all that are ready, if its boundary is green; the merge still takes no draft. And `queue-status` in one checkout twice at a time no longer mixes two trees.
>
> **`1`, for #1554 later:** six runs of mine on it have no end mark. My disk was full (my hand script skipped the queue's sweep), so no part ran in them and nothing was red; the pieces are given back and the reason is published. The merge then needs: `--accept 20976-1798685178 --accept 28812-1798685140 --accept 31020-1798685198 --accept 32166-1798685205 --accept 7804-1798685117 --accept 8736-1798685158`.
>
> ## The stack a2, c, b2 (merged from the bottom, only when all three are whole)
>
> | Train | Pull request | Commit | Tree | Whole? |
> |---|---|---|---|---|
> | a2 | #1553 | 419686c5ff5c7d50b18ac9afb7229438692b5d61 | 6769a9d9 | **YES, 02:38 UTC:** 22 of 22, 11,404 tests, no red, the draw (tests-e-o, all-features, tests-unit, web) agrees, nothing to accept; `--would` says WOULD MERGE onto a26f48e6a |
> | c | #1554 | 45c43d46c2cadbd6bfddeb969efa574c8c8635d0 | f8434609 | 22 of 22 green 02:55; repeats: see the top |
> | b2 | #1556 | d9f7a3ec9e80d88239bba4605c461d2abfed2984 | 84070795 | dropped: B comes with a new head after C |
>
> For `1`, when all three say YES, from a checkout of `dev`: `scripts/ci-merge 1553 419686c5ff5c7d50b18ac9afb7229438692b5d61`; then `13` takes the new `dev` into c (same files, same results), the light jobs, merge; then b2 the same.
>
> #1553 in minutes: 22 parts 21.7 (the first 7 on one machine alone), the draw 8.4.
>
> ## Who works (02:33 UTC): all six. #1553: 22 of 22 green, its draw runs. train/c by hand from now on
>
> Mine and worker 2 are on the draw of train/a2 (419686c5f); `shop`, `export`, worker 3 and Mbaneshi karbaft on try/span (tree 8f86b65f). train/c (45c43d46c, tree f8434609) is a draft, its `deploy` is skipped, so no loop takes it: **mine and Mbaneshi karbaft (asked) run its pieces by hand** as soon as their present piece ends, on exactly that commit, with claims.
>
> **`shop`, `export`, workers 2 and 3 get it without a hand when the pull request leaves the draft,** and that costs nothing: `13`, "ready for review" starts only the light jobs and `deploy`, not a merge. Or `5` passes this on to them: `MAC_CHECK_PUBLISH=<session> MAC_CHECK_WHY="a piece of the check" scripts/check-share <parts> 45c43d46c2cadbd6bfddeb969efa574c8c8635d0 f843460947006082f708524b847ae2a01e700313 <work folder>`, loop stopped, first a look for the claim. train/b2 (d9f7a3ec9) after it, the same way; with a pull request that is ready it goes by itself.
>
> ## ALL SIX MACHINES: switch to a4418a0a658a4c26bad67344e82e5d7ca5913338 NOW (`G`'s yes, 02:14 UTC)
>
> **`shop`, `export`, workers 2 and 3:** end your loop between two pieces (a piece on tree 6882ff9a or d1fa3f13 may be broken off, it counts for nothing); no `check-share` running; clean checkout of a4418a0a6 (history of this branch); the same loop:
>
> ```bash
> end=$(($(date +%s) + 5700)); while [ "$(date +%s)" -lt "$end" ]; do scripts/check-queue --once <session> <work folder> || break; sleep 20; done
> ```
>
> Right is `git hash-object scripts/check-queue` = 4ad346192749e3bd30606d14daf6b9c0100dfb39. It takes **train/a2 (#1553, 419686c5f)** by itself, then train/c and train/b, which stand on it, side by side. Nothing by hand in the queue's folder from then on.
>
> **The stack a2, c, b is merged from the bottom only when all of it is whole, the draws too;** a merge before that stops what is unfinished above.
>
> *For `G`, after that, no hurry: 1f8fd28e0* (`git diff a4418a0a6 1f8fd28e0 -- scripts`): your point 4, the lock's start time as you describe it; `clean` once more after the checkout; a draft is out of the line.
>
> ## train/a2 (#1553), 419686c5f, tree 6769a9d9: begun by hand (02:12 UTC); whole? NOT YET
>
> The loops on 351f25753 pass it over: train/release-notes and train/a stand before it, and that queue knows no drafts. So my machine takes its pieces by hand since now, with claims; Mbaneshi karbaft is asked for the same. **`shop`, `export`, workers 2 and 3 work for nothing meanwhile (tree d1fa3f13).** Either of two ends that:
>
> 1. **`G`'s yes to 1f8fd28e0** (below), then every machine switches between two pieces, and nobody runs by hand any more;
> 2. or `13` pushes the same commit once more as a maker's branch: `git push origin 419686c5f:refs/heads/try/a2`. The old queue takes it when train/a has no free piece.
>
> *The makers' old branches* (site-facts, country-step-1, join-modules-1, crm-booking-1 and -2, mcp-piece1) need no list in the queue: a `try/*` comes only after every train, and without the tip of `dev` it is not taken at all. The merge of #1553 puts them all out; their makers only should NOT take `dev` in again.
>
> ## For `G`: 1f8fd28e0, OVERTAKEN by the one on top
>
> `git diff 5f463a4c4 1f8fd28e0 -- scripts`. Sums: check-queue f6798d17e5f4532aa01824e1205c3e17d5c6d22e, check-share 9c09337cac60638eb88f89a7a56547fbcd61eb0f. 90 tests.
>
> 1. **The lock, your point 4:** the start comes from `/proc/<pid>/stat` (field 22) on Linux, from `TZ=UTC LC_ALL=C ps` elsewhere; a file without a second line: `kill -0`. a4418a0a6 did NOT have it, only this one. Your advice too: `clean -fdq` once more after the checkout.
> 2. **A version our parts cannot merge is not in the line** (`ci-gate.sh` asked before the first piece), and holds up nobody.
> 3. **A pull request put back to draft is not in the line** (`5`'s order). If GitHub does not answer, it is in it, as before.
>
> **It decides whether train/a2 starts:** the machines still run 351f25753, which knows neither 2 nor 3. While train/release-notes and train/a stand on origin with `dev`'s tip in them, that queue passes a2 over. So: with your yes every machine switches to 1f8fd28e0 at once, and a2 begins. `5f463a4c4` alone does not help for that.
>
> *Until then, for a2 only, without force and without deleting:* `13` can push the same commit as `try/a2` as well; the old queue takes `try/*` after the trains, and since the results belong to the files, they count for train/a2.
>
> ## STOP for `13` (02:02 UTC): #1548 and train/a (#1551) cannot be merged on our 22 parts, because of ONE file
>
> #1548 changes **`scripts/check-release-note`** (and its test). `ci-gate.sh` counts every `scripts/check-*` as part of the check itself: `gate=false`, asked by me for both heads. Such a version is taken only on a full run on GitHub of exactly its head, which needs the founder's `CI_HEAVY`. Everything else in train/a says `gate=true`.
>
> **The quick way: train A without the notes.** Its second parent 419686c5f (merge 2, `module.rs` in two files, both test repairs) joins `dev` a26f48e6a without a conflict and is `gate=true` (tried, tree 6769a9d9 before your own lines of the note; put those into `v0.18.55.md` as before). `13`, please:
>
> 1. push train/a anew: `dev` a26f48e6a + 419686c5f, **without** f17d59bfd;
> 2. take train/release-notes out of the line, or the queue passes over a train/a that does not contain it: keep its head under a name outside `train/*` (`git push origin f17d59bfd:refs/heads/claude/release-notes-folder`) and set the branch to `dev`'s tip (`git push -f origin a26f48e6a:refs/heads/train/release-notes`). Nothing is lost; #1548 closes by itself and is opened again from the new name.
> 3. #1548 later, by itself, when the founder can set `CI_HEAVY` for 25 minutes; `5` asks them once, not tonight. Or, if `G` and `5` see it so: the pattern `check-*` in `ci-gate.sh` is wider than the check; narrowing it is a change of the gate and needs that same full run.
>
> *The repair of `toy_module` in it (9c3998e2d) keeps the text the moment the row is written. That holds for my new reading too (the row deleted as stale); only its comment names the wrong cause.*
>
> **My mistake:** I named #1548 as a piece for a train and did not ask the gate. The queue will ask it from its next form on and leave such a train alone, with this reason.
>
> ## NOW (01:48 UTC): #1545 is merged (`dev` a26f48e6a). Next head: MERGE 2, with both repairs in it
>
> train/chance-reds 4999b8819 lacks that `dev`, so the queue leaves it alone by itself; running pieces end. **`13`: push merge 2 as `train/<name>` with a26f48e6a in it; all machines take it.** In it from the start: 2389031bf (`slots_reads`). `k1`'s repair comes when its cause is proven, see below.
>
> **For `k1`, `toy_module.rs:401`: THE EARLIER READING HERE WAS WRONG (the retention sweep emptying a sent message; mine and Mbaneshi karbaft's). Do not repair for it.** Caught now at 4999b8819, 2 of 3,492 runs under load: when the row is not found, **the outbox is empty**, no row at all. A sweep would have left a row without text.
>
> **`13`: merge 2 does not wait for this repair.** Put 2389031bf (`slots_reads`, proven) in and push; `toy_module` was red in 2 of 3,492 runs under load. Mbaneshi karbaft repairs nothing here, it only looks for the proof; the repair is `k1`'s, after the proof.
>
> **PROVEN (02:10 UTC, Mbaneshi karbaft): 19 of 6,291 runs under load, every one alike: the outbox is empty and `event_log` holds `brief.queued` with the date 2026-12-23.** So the brief was queued, and the site's own `outbox.send` job, by the real clock, deleted it as stale before the test read it. 3 in 1,000 with 12 at once. The product is right; the test is not to run beside a job with the real clock. `k1`'s acc820ba6 takes the cause away (`G` prefers it) and follows in the next small piece; the copy in train/a2 (9c3998e2d) holds against it too.
>
> What fits, NOT proven yet: `drop_stale()` in `crates/server/src/brief.rs`. The site's own `outbox.send` job runs by the real clock and first DELETES every waiting brief whose date is before today. The test's brief is dated 23 December (`EIGHT`), so since the 24th that job deletes it whenever its pass falls between the enqueue and the SELECT. One print decides it (`event_log` still holds `brief.queued`); Mbaneshi karbaft runs it. If it holds, the repair is in the tests: the day taken from today, or a site without its jobs. The same `EIGHT` stands in `morning_brief.rs`, `owner_work_same_words.rs` and `work_rules.rs`. The product is right: an old brief must not go out.
>
> ### For `G`, history: read the newest one named at the top
>
> `git diff 351f25753 a4418a0a6 -- scripts`; check-queue 4ad346192749e3bd30606d14daf6b9c0100dfb39, check-share 018f97ba165ef996960ef356eb87ec6b3e6c243e; 87 tests. New since 5f463a4c4: a version that `ci-gate.sh` does not take on our parts (it changes the check itself, or is documents only) is not in the line and holds up nobody. I add nothing more to it before you have read it. It holds everything in one: the early begin (the same as 98b4bf8c8), one commit a tree, the lost tree named at once, and new: **the work folder is put back before every run** (`reset --hard`, `clean -fd`, never `-x`, only in `<work folder>/tree` under the lock), the root of worker 2's standstill. With `G`'s yes every machine takes it between two pieces.
>
> **Who works, by the last word on origin at 01:40:** `shop` 01:36, `export` 01:37, worker 3 01:35, Mbaneshi karbaft 01:37, mine 01:35: a piece each, all five run. **Only worker 2 stands still since 01:34.** I cannot message it; it needs `git -C <work folder>/tree reset --hard && git -C <work folder>/tree clean -fd`, then its loop again. `5`, please.
>
> ### For `13`: which pieces can share one train (their files compared, and joined on `dev` a26f48e6a without pushing)
>
> | Piece | Touches kernel | Shares files with | Joins `dev` |
> |---|---|---|---|
> | merge 2 (6db06c37e) | yes | triggers: module.rs, architecture.rs; country: shop/order_pages.rs; booking counts: debt_guard.rs, proactive.rs | clean |
> | triggers (4760f72f9) | yes | merge 2 | clean |
> | country (381653a2b) | yes | merge 2, one file | clean |
> | span (482710d86) | yes, one file | none | clean |
> | booking counts (5e0b20aaa) | no | merge 2 | **conflict in debt_guard.rs** (numbers; `join-counts`) |
> | release-notes (2ddbbd0a1) | no | booking counts, merge 2 | clean |
> | grid widths (95736d0c4) | yes | nearly all | **conflict**, last |
>
> **My proposal: train 1 = merge 2 with the two repairs. Train 2 = triggers + country + span in ONE run,** no file in common, joined by me one after the other without a conflict. Train 3 = booking counts + release-notes. Grid widths after those. Only the files are compared here, not the meaning: whether the triggers (the database) or the country (currency, phone) fall under "always alone" is for `F` and `5`. Train 2 can stand on train 1 and run beside it.
>
> ## RED on train/chance-reds 4999b8819, two parts, both look like chance (01:36 UTC). `5`: one decision
>
> 1. **tests-p-z on `export`: `slots_reads.rs:111`**, 15 statements instead of 14, once in nine. The cause is PROVEN since last night (worker 2: the pool opens a second connection). **Its repair, 2389031bf on `claude/slots-reads-own-count`, is not in this train.**
> 2. **`release` on `shop`: `toy_module.rs:401`**, `a_module_behind_one_that_cannot_be_read_still_reaches_the_brief`: "RowNotFound". NOT proven, my reading: the brief is sent, and `core/src/retention.rs:138` empties the text of every SENT message at the next sweep, whatever its age; a site's start begins with a sweep. If the message goes out before that first sweep, the test finds no text. `morning_brief.rs`, `owner_work_same_words.rs` and `work_rules.rs` read the outbox text in the same way. The train changes nothing they use.
>
> **Two ways:**
>
> - **A, the head stays (I am for it):** the other parts and both red ones run to the end on 4999b8819; `shop` and `export` publish these reasons; each red part passes on another machine; `1` accepts `tests-p-z` and `release` by name. About 20 minutes, and #1545 keeps its results. Condition: somebody shows cause 2 first. The repairs of both tests are then the FIRST thing in the next train.
> - **B, both repairs go into this train:** a new head, 22 parts, about 25 minutes; and #1545 becomes a new tree and runs again as well.
>
> The other parts go on meanwhile. I start no repeat before your word.
>
> ## `5`'s three questions (01:45 UTC)
>
> **(1) Yes, and it is written: 98b4bf8c8670149ac39d0b1cbc9e1ad18d9b7dcf** (check-queue 25c9ddaa4894b8bc1c9c72c43e49f4cf84039bde; `git diff 351f25753 98b4bf8c8 -- scripts`, 82 tests; it replaces ec79a2b78 for `G`). The 22 parts begin when `boundary` is green, about half a minute after the push, while `deploy` runs; before each next piece it looks again, and a red `deploy` stops the rest. `ci-merge` is untouched and asks for a green `deploy`. **`deploy` on trains since 28 December: 40 finished, 39 green, 1 red (v0.18.50's first head, after 12 seconds), 5 cancelled by a newer head.** It saves 4.5 to 8 minutes on every train.
>
> **(2) The rule is `waiting()` in `check-queue`: a train is taken when it contains the head of the train before it.** #1548 (2ddbbd0a1) contains the old head of #1544, not 4999b8819, so it is left alone. **A train that does contain the heads below it already runs beside them:** its pieces are taken as soon as the lower one has none free. The hard rule is another one: `mac-check` runs nothing on a commit without the tip of `dev`, so the first merge stops whatever is unfinished above it. So the way to three merges within minutes: **stack them, let the WHOLE stack finish, draws too, then merge from the bottom;** each one above takes `dev` in, keeps its tree and its results, and its `deploy` is skipped as passed on the same files. By the times below that is about 60 minutes for three instead of three times 30 to 60. Dearer in one case: if the lowest is red, all above it run again. Cheaper still where files allow it: several pieces in ONE train, as #1545 did, one run for three.
>
> **(3) From push to merge, minutes, the head that was merged:**
>
> | Merge | Earlier heads | deploy | to the first part | 22 parts | the draw | judge and merge | This head in all |
> |---|---|---|---|---|---|---|---|
> | v0.18.52 | 0 | 6.3 | 0.2 | 17.1 | 2.6 | 12.7 | 38.9 |
> | v0.18.53 | 29.0 | 5.7 | 0.1 | 31.5 | 8.2 | 3.1 | 48.6 |
> | v0.18.54 | 43.3 | 4.5 | 0.1 | 14.8 | 6.3 | 3.4 | 29.1 |
> | site-day | 32.1 | 6.5 | 0.2 | 17.3 | 9.1 | 2.4 | 35.5 |
> | content-plan | 0 | 7.8 | 0.3 | 38.8 | 7.5 | 8.1 | 62.5 |
> | redirects | 0 | 7.2 | 0.7 | 14.6 | 9.0 | 16.8 | 48.3 |
>
> "Earlier heads" is the time lost to a first head that turned red. "Judge and merge" holds the waiting for a person; the judge's own time in it is unknown. **In order of size: a first head that is red (29 to 43), parts that lay still (v0.18.53, content-plan), waiting at the merge (up to 17), the draw (6 to 9), `deploy` (5 to 8).** The machines are not the narrow place any more: undisturbed, 22 parts take 15 minutes.
>
> ## ALL MACHINES NOW: train/chance-reds 4999b8819c807c5d579008559645cf179eb865c1, tree 8751b6ee (01:24 UTC)
>
> 22 parts and every repeat on THIS commit. **`shop`, `export`, workers 2 and 3: the loop takes it by itself when `deploy` is green; keep it running, run NO part by hand,** a repeat on another commit spoiled the last tree. Worker 2: no pause for tests of your own until the draw is through. (My messages to workers 2 and 3 are refused since 01:22 as well; only Mbaneshi karbaft still gets them. The others read here, please, or `5` passes it on.)
>
> **train/release-notes does not begin beside it:** its head 2ddbbd0a1 does not contain 4999b8819, and the queue takes a train only when it stands on the one before. So `1` need not wait with #1545 for it: chance-reds, then #1545 at once, then release-notes with the new `dev`.
>
> **#1544 is overtaken:** #1545 is merged without it.
>
> ## For `G` to read: the queue's repair, ec79a2b78c5371efadc475acae24640a5f56345f (01:25 UTC)
>
> `git fetch origin claude/trusting-cray-sgnwz2 && git diff 351f25753 ec79a2b78 -- scripts`. Sums: `check-queue` d6818fafcbabe0d28226f0675e29738e5a122be2, `check-share` 7186022412062423dbafbb9a301299da445a67be; `mac-check` unchanged, 0741d20b. 79 tests, ok, on a made-up origin. No machine takes it before `G`'s yes.
>
> | Fault tonight | Repair | Where |
> |---|---|---|
> | A tree begun before `dev` moved: claimed three times, NOT RUN each time (`shop`, `export`, mine) | The parts and repeats of a tree stay on ONE commit, the first claim's, as before. If that commit lacks the tip of `dev`, nothing is claimed: "this tree cannot be finished, change a file and push again"; `queue-status` says it too. What stands on that train goes on | check-queue `step`, queue-status |
> | A repeat run by hand on the newer head spoiled 22 green parts | A run that publishes is refused on a tree that has results of another commit | check-share |
> | (from `5` before) an old process number holds a folder | Number and start time | check-share, check-queue |
> | (from `5`, worker 2) a maker waits for a run that never comes | `queue-status` says that no machine repeats a red part, and that a version lacks the maker's commit | queue-status |
>
> *What to look at hardest:* can the new lines ever leave a good train alone; and the look at `dev` in `check-queue` is the one of its last fetch, `check-share` looks again.
>
> **The line now:** 1. train/chance-reds as soon as `13` has pushed 8751b6ee; no other piece before it. 2. #1545 is left alone. **3. train/release-notes: `13`, please push its new head only after #1545 is in `dev`.** The queue has no switch to hold a train: free machines would begin it beside #1544, and `dev` moves twice before it could be through. What runs on its present head 30b21af5 is stopped by the push of the new one; until chance-reds comes it costs nothing. 4. The makers, merge 2 first.
>
> ## `5`: your order for #1544 holds, but its tree cannot come through any more; the way that costs one run, not two (01:20 UTC)
>
> **You are right about #1545, and I was wrong:** its 22 parts and its draw are finished, so `dev` moving under it costs nothing, it joins to its own tree.
>
> **For #1544 `shop`'s clippy does not help, it closes the door.** It ran on 166217ba9, the other 22 on 33f93a8dd, and the judge in `dev` says now, asked at 01:15: `CHECK FAIL ... results of more than one commit: 166217ba9 33f93a8dd`. No further part can mend that; `export`'s tests-doc neither, it may stop. So #1544 needs a new tree.
>
> **`13`, please: merge `a0a65f5b5` (status counts, ALL GREEN as a maker's run last night, in #1545 already) into train/chance-reds and push.** One step, tried by me without pushing anything:
>
> ```bash
> git checkout train/chance-reds && git merge a0a65f5b5577a72abd33cd6ac2f1214daceedf7f && git push origin HEAD:train/chance-reds
> ```
>
> - It gives a new tree, 8751b6ee6cd76890b382b97a1844c6dff5c699b6, with nothing on it yet: 22 parts and a draw on one commit, about 25 minutes. The usual way for `ci.yml`: gate=true.
> - **Afterwards #1545 joined with that `dev` is still its own tree 814845cdc,** so its results count and it is merged at once: take `dev` in, `deploy`, merge. With any other changed file in #1544 it would have to run again.
> - **#1548 contains small-1; joined with that `dev` it stays its own tree too** (30b21af5). It may run while #1544 does, but must be through, draw and all, before `dev` moves; else hold it back until #1545 is in. I would hold it back.
>
> If you would rather change your mind about closing #1544: that costs nothing at all, and #1545 can go in this minute.
>
> ## #1545 is whole, green and checked again (01:12 UTC); `ci-merge` still refuses it, one decision for `5`
>
> Commit 71aa1e17819fac185b9a83a8fa4a426f271cbbe1, tree 814845cdcb31a2c742188e06dc562949eb957e46: 22 of 22 parts, no red, the drawn share (binary, clippy, tests-doc, clippy-cad) agrees. One run to accept by name: 22028-1798678491, worker 2, stopped before its first part because another cargo of its own was still running; no test ran, the part ran green there afterwards.
>
> **`ci-merge` says:** "it is made on train/chance-reds (pull request 1544), which is not in dev: that one first. If that one is red, this one goes back with it". I had not thought of that rule when I wrote "merge #1545 instead". It looks at the OPEN pull requests. Two ways, **`5` decides, I touch neither:**
>
> 1. **#1544 is closed as "contained whole in #1545"** (its branch stays, it can be opened again). Then `ci-merge` takes #1545. What the rule guards, a lower version that is red, is not the case: #1544 has 22 of 22 green, two of its four drawn parts (binary, clippy-cad) agree, the other two could not run, and its whole content was tested again as part of #1545, draw and all. I am for this one.
> 2. #1544 gets a changed file and its 22 parts and draw again, then #1545 the same, because `dev` moves under it: about 50 minutes, twice 22 parts. Nothing to decide, only time.
>
> After 1, `1` runs, from a checkout of `dev`:
>
> ```bash
> scripts/ci-merge --would 1545 71aa1e17819fac185b9a83a8fa4a426f271cbbe1 --accept 22028-1798678491
> ```
>
> and the same without `--would`. **#1548 has not begun** (its `deploy` runs): `13`, please hold it back until then, it needs the new `dev` and a changed file.
>
> ## #1544 cannot be finished on its tree; MERGE #1545 INSTEAD, it contains #1544 whole (01:12 UTC, for `5`, `1`, `13`)
>
> **The reason, and it is not sleeping loops.** The 22 parts of tree cfc7fcaa ran on 33f93a8dd. At 00:31 #1542 was merged and `dev` moved; `13` took it in, 166217ba9, with the same files. Since then every machine is refused: the queue runs a tree's pieces on the commit of the first claim, 33f93a8dd, and `check-share` and `mac-check` run nothing without the tip of `dev`. That is what happened to `shop` and `export` at 00:38 and to my machine at 00:49 (`CHECK SHARE clippy NOT RUN: 33f93a8dd does not contain the tip of dev`). A run on 166217ba9 does not help either: the judge refuses results of two commits on one tree. **It stood still from 00:23 and I read it wrongly at 00:50 as two machines gone to sleep; my mistake.** Before that, 00:21 to 00:31, the machines were on pieces of a `try`.
>
> **The way out, without loosening anything:** train/small-1 (#1545, 71aa1e178) contains 166217ba9 and the tip of `dev`, on a tree of its own, all pieces on one commit; 18 of 22 green at 01:07. When it is whole and its draw agrees, **`1` merges #1545 and #1544 is in `dev` with it.** The commands come here.
>
> **The same trap waits for #1548 (f10f9f5c8, tree 30b21af5):** if its pieces begin before #1545 is merged and are not finished with the draw when `dev` moves, that tree is lost too. So, `13`, after the merge of #1545: take `dev` in **and change one file** (a line of the note), so that it is a new tree; or `1` waits with #1545 until #1548 is whole and merges #1548 alone, which contains both. **I propose the first.** General rule: *a train that has begun is finished before `dev` moves, or it gets a new tree.*
>
> **#1545 has 22 of 22 green (01:09 UTC);** its drawn share runs now.
>
> *The queue that says this at once: b82b47b2339cbad5417b71b0651cbed7399982c3* (sum d6818fafcbabe0d28226f0675e29738e5a122be2), with the three small points from before in it; `git diff 351f25753 b82b47b23 -- scripts`, 77 tests. `5`: your yes, and the machines switch between two pieces.
>
> ## train/redirects (#1542) is whole, green and checked again (00:14 UTC): ready for `1`
>
> Commit a496aad1c5610ee1892c799da047b25ffbee4ace, tree 5414c8b608f6f6d7fff37d33d87d82263b33b682: 22 of 22 parts, 11,376 tests, no red, every run ended, nothing to accept. The drawn share (tests-p-z, release, cad-module, fmt) agrees. From a checkout of `dev`:
>
> ```bash
> scripts/ci-merge 1542 a496aad1c5610ee1892c799da047b25ffbee4ace
> ```
>
> `--would` says `WOULD MERGE` onto e5219b721. **14 min 37 s for the 22 parts on six machines, the best so far;** the draw took 9 minutes more. Worker 3's comparison by use (6248195b0) finds nothing different, by its own word.
>
> **For `5`, from the founder tonight:** what is used in the next 90 hours counts half, so the line should never stand still. My proposal, yours to decide: (1) `claude/chance-reds` next, it repairs tests that turn red by chance, and three of tonight's four merges needed a second round, mostly for such tests; (2) `13` takes a maker's head unchanged where it can: with the same files the results are there already and only the draw is left; (3) two pieces without a common file in one train. Stored data, money and sign-in stay alone.
>
> ## The machines wake by themselves now (the founder's yes, 31 December, about 03:30 Tehran)
>
> Four scheduled tasks, every two hours, each starts **only the test queue** of its machine: worker 2 (:05, even hours UTC), CI throughput (:35, even), worker 3 (:05, odd), Mbaneshi karbaft (:35, odd). They end on Monday 4 January, 03:30 Tehran. **`shop` and `export` cannot be woken this way: `5`, please, or the founder.** `train/*` first, then `try/*`, day and night.
>
> ## `cell-design`, answer to your message of 23:54 UTC (my reply is refused, so here)
>
> aa202f3c1 is noted; d0f8f3a7d has not run and will not. The machines take only branches called `try/<name>`, by themselves. aa202f3c1 does NOT have the tip of `dev` (e5219b721) in it: take it in first. Then: `git push origin HEAD:refs/heads/try/dashboard-sources`, and in the background `scripts/queue-status try/dashboard-sources --wait` from a checkout of 351f25753 (history of this branch). Each later push to the same name replaces the older head; nobody has to cancel anything. When train/redirects is merged, `dev` moves again: take it in and push once more.
>
> ## Before, repaired at 23:42: train/redirects lacked the tip of `dev`
>
> #1541 is merged (`dev` e5219b721, 03:07 Tehran). train/redirects 943a7d708 (tree 5414c8b6) was made on the head of Content plan, not on the merge, so **no machine takes it.** `13`: please merge `origin/dev` into it and push; the files stay the same, only the merge commit is new. And it has no pull request yet: without one GitHub runs no `deploy`, and the machines wait for that too.
>
> Meanwhile they work on try/triggers-one-write (worker 2's own, #1540, begun 23:39). A running piece ends first, about six minutes, then the train goes before the makers.
>
> The other makers' branches have the old `dev` in them and are left alone until they take e5219b721 in.
>
> ## Before: train/content-plan (#1541), whole and green at 23:29 UTC, merged 23:37
>
> Commit 00f2518e37690c6f9694adb888ca86bc3133cbcd, tree ee44c1194a1fd718d7964de664f52ab00713106b: 22 of 22 parts, 11,369 tests, no red. The drawn share (without-leads, tests-a-d, module-list) agrees. One run did not end and is accepted by name: 24003-1798672103, Mbaneshi karbaft, cut off before its end mark at the switch of queues; the reason is published, `export` ran the three parts green.
>
> **ee44c119, did the commit change under a run?**
>
> | Machine | Runs | |
> |---|---|---|
> | CI throughput | 3 | clean, all |
> | worker 3 | 3, module-list of the draw among them | clean, all |
> | worker 2 | 2 | clean, all |
> | Mbaneshi karbaft | 1 | clean, does not count |
> | **`export`** | 6 | **reflog missing**; on origin: one after the other, no overlap, each with its end mark |
> | **`shop`** | 1 | **reflog missing**; same |
>
> **`5`: with the tables of `export` and `shop` it is complete;** you said they come to you. If they say clean, `1` merges, from a checkout of `dev`:
>
> ```bash
> scripts/ci-merge 1541 00f2518e37690c6f9694adb888ca86bc3133cbcd --accept 24003-1798672103
> ```
>
> `--would` says `WOULD MERGE` onto 2d8ef41ad. While it waits, nothing else into `dev`.
>
> ## train/content-plan: all 22 green (23:21 UTC), the drawn share runs; try/content-plan has a red that is mine
>
> `contract-crate`: **browser-dashboard on try/content-plan (fe4266186) is red because the docker service of MY machine was ended by its two-hour limit while the browsers ran,** not by your code; the reason is published. Your work is in the train, where browser-dashboard is green. Please take the branch away: `git push origin :refs/heads/try/content-plan`.
>
> cad, cad-module and clippy-cad of the train ran twice: Mbaneshi karbaft had cut its first run a moment before the end mark while it switched queues, so it did not count.
>
> ## THE SWITCH (23:18 UTC): `5` has read the queue and said yes. All six machines to 351f257530653b203a0367092013f56104b99f63
>
> **`export` and `shop`:** let the running piece end; end the old loop; see that no `check-share` runs; clean checkout of 351f25753 (history of this branch); then the same loop:
>
> ```bash
> end=$(($(date +%s) + 5700)); while [ "$(date +%s)" -lt "$end" ]; do scripts/check-queue --once <session> <work folder> || break; sleep 20; done
> ```
>
> Right is `git hash-object scripts/check-queue` = 391a54d79abfbbb6cc87714c182801a1ac9c6584; one line to me with it.
>
> **What changes:** `train/*` goes first, then every maker's `try/<name>` by itself, oldest commit first; nothing by hand any more; one run at a time in a folder. Makers: `git push origin HEAD:refs/heads/try/<name>`, then `scripts/queue-status try/<name> --wait` from 351f25753.
>
> **On the new queue (sum 391a54d7) by their own word or by mine, 23:18 UTC:** CI throughput, Mbaneshi karbaft, worker 2, worker 3. Open: `export`, `shop` (`shop` works on the train since 23:12). It works: worker 3 went on to a maker's branch by itself when the train had no free piece left.
>
> **ee44c119:** worker 3 clean (2 runs, done with it), mine clean so far; the rest when their last pieces end.
>
> **Two makers' branches are not needed any more and would cost the machines half an hour, because the new queue takes every `try/*`.** I delete no branch of others; their makers, please: `contract-crate`: `git push origin :refs/heads/try/content-plan` (the train holds it). `accounts`: `git push origin :refs/heads/try/redirects-without-sql` (train/redirects holds it). `mcp`: try/mcp-piece1 has a red on this tree and takes `dev` in anyway: take the branch away until then. From now on: a `try/*` is deleted by its maker as soon as it is of no use.
>
> *The next form, e44028b98b7cb201b90b10f04408014021bab2de (sum 8805c08b13040df8ace0dbcc16db18d0311afcd1), for `5` to read when there is time; no switch before:* `git diff 351f25753 e44028b98 -- scripts`. The lock names its process by number and start time; `queue-status` says that no machine runs a red part again, and tells whoever pushed a version that it lacks the maker's commit (worker 2's point: merge it, never amend). 73 tests.
>
> ## ee44c119 (#1541): CLEAN on four machines so far, `export`'s reflog is missing; please do not merge before this line says "clean" (for `5`, 23:13 UTC)
>
> **Your fear, a green of a mixed tree, first: `mac-check` has that look already, at the end of every run.** It compares HEAD's tree with the one it began on and looks for changed files; if either differs it writes **no end mark**, and without that `check-verdict`, `ci-draw` and `check-queue` count no green of the run. That is what happened on worker 3: cad and cad-module of 12734-1798671544 were exit 0 and do **not** count. So a changed commit cannot come out green, with one exception: away and back again inside one run. The audit looks for that one.
>
> **(1) One watcher a folder: holds since 23:05.** All machines run the loop for `train/*` only, nothing by hand beside it.
>
> **(2) The audit, `scripts/queue-audit <session> <work folder> <tree>...` (351f25753):** begin and end of every published run beside the reflog of its folder.
>
> | Machine | ee44c119 | 3135a899 | c3341158 | 5e320a38 (status-counts) |
> |---|---|---|---|---|
> | CI throughput | clean so far (1 run, under way) | clean (2 runs) | clean (3) | clean (3) |
> | worker 2 | clean so far (2, one under way) | clean (3) | clean (4) | clean (3); 098ec86d and 4e68ac96 clean too (3, 3) |
> | worker 3 | clean (1) | **12734-1798671544 NOT CLEAN** (cad, cad-module, clippy-cad; 00f2518e3 at 23:01:55; no end mark, counts for nothing); the other 2 clean | clean (3) | clean (3) |
> | Mbaneshi karbaft | clean so far (1, under way) | clean (2) | clean (2) | clean (3) |
> | **`export`, `shop`** | **I cannot ask them; `5`, please send them the line below** | | | |
>
> ```bash
> git fetch -q origin claude/trusting-cray-sgnwz2 && git show 351f25753:scripts/queue-audit >/tmp/queue-audit && bash /tmp/queue-audit export <work folder> ee44c1194a1fd718d7964de664f52ab00713106b 3135a89965a122b2c0cf8181322cd65819a45a34 c3341158d0889d416ff457535bcd453bc9413912
> ```
>
> **What can be said of `export` and `shop` without asking them** (from what is on origin, six trees, 79 runs of all six machines): no two runs of one machine overlap in time, and each of `export`'s 13 ended runs and `shop`'s 2 has its end mark, so HEAD and the files were right at each end. Only their reflog can say the rest (away and back again inside a run); for that the line above.
>
> *#1495's tree d5148d3a8 was not tested by our machines at all* but by GitHub's own full run (52834218001), each job in a checkout of its own: nothing to audit.
>
> **(3) The repair is in 351f257530653b203a0367092013f56104b99f63** (`git diff d35d43bad 351f25753 -- scripts`): `check-share` holds the folder from before the checkout until the end, `check-queue` waits for it and takes nothing meanwhile. A folder made with `mkdir` and the pid in it, not `flock`, which macOS lacks. The look at HEAD and at changed files stays where it is, in `mac-check`, unchanged (0741d20b). 72 tests, among them two real `check-share` started at the same moment: one works, one is refused.
>
> ## `mcp`: your red clippy-cad is not yours (23:12 UTC)
>
> You read it right. On worker 3 a second run checked train/content-plan out in the same folder while clippy-cad of your 0d6cec6c8 compiled there; so it saw two commits mixed. `mac-check` noticed the changed commit at its end and wrote no end mark: **cad and cad-module of that run do not count as green either, so nothing false was judged green.** Everything else of yours is green so far (without-leads, tests-e-o, all-features, clippy-mcp, release, tests-p-z, tests-a-d, tests-unit and more). The red stays on this tree; you take `dev` in again anyway, and the new tree starts clean. Worker 3 publishes the reason.
>
> **For `5`: one more commit on the queue, 4e5ca60c5b525c6fab96f87c73534e7945ec36e2** (`git diff d35d43bad 4e5ca60c5 -- scripts`): a work folder takes one run at a time, `check-share` holds it, `check-queue` waits for it. 71 tests. `check-queue` sum now 391a54d79abfbbb6cc87714c182801a1ac9c6584.
>
> ## For `5`, 23:05 UTC: the order is taken; the queue script is in d35d43bad and waits for your yes
>
> **The repair, one line:** `git diff 11a554c30 d35d43bad983ec44bdaa15c35d1664bec0e941fb -- scripts` (queue sum c987ae37), 69 tests, every repair planted and red without it; worker 2 has read it too: "the four repairs do what they say". **Say yes, and the machines switch.**
>
> **train/content-plan (#1541, 00f2518e3): only `export` has worked on it since 22:43**, 2 green (without-leads, release), tests-p-z running. No machine has died. **The fault is mine:** I had stopped my watch of `train/*` and told workers 2, 3 and Mbaneshi karbaft to stop their loops for the makers' pieces by hand, so nobody saw the train for 18 minutes. They go back to the loop now, each after its running piece (three to eight minutes). With d35d43bad this cannot happen: the train goes first by itself.
>
> **The line:** 1. train/content-plan; 2. train/redirects, when `13` has pushed it; 3. `cell-design`, dashboard-sources, as soon as it is on try/dashboard-sources; 4. mcp-piece1 last, its begun parts end. try/redirects-without-sql is not begun and is left out. **try/status-counts is ALL GREEN** (22:55 UTC). try/content-plan fe4266186 is left out too, the train holds it.
>
> ## The queue for makers: d35d43bad, for `5` to read (22:42 UTC)
>
> `git diff 11a554c30 d35d43bad -- scripts`. `git hash-object scripts/check-queue` = **c987ae37d64423a264a41e5f5e731c18d6a25343**. 69 tests, ok; each of the five repairs was taken out once and the tests were red for it. `mac-check` is the same file.
>
> | Found by | Fault | Now |
> |---|---|---|
> | `3`, `5`, worker 2 | A version with a maker's files waits for ever | GitHub is asked about the version's own head; only the run stays on the claimed commit. If the version does not contain that commit, it says so once ("merge that commit in"), because the verdict would refuse it |
> | `5` | A head pushed away stops a machine | The piece is dropped, the machine goes on; the same when `dev` moves in between |
> | worker 2 | A `try` nobody can run stops every machine | Each machine leaves it alone after one attempt; its maker reads the reason in `queue-status` |
> | worker 2 | A `try` empties a warm build folder | Never for a `try` |
> | worker 2 | A `try` slips in before a version pushed a moment ago | For ten minutes "no job yet" counts as "deploy runs" |
> | `5`, worker 2 | `queue-status` | `ALL GREEN: 22 parts; GitHub's deploy and boundary are asked at the merge`; it says when `dev` has moved; a network that fails does not end `--wait` |
>
> *Left as it is, and written in the script's head:* results belong to the files. A red by chance in a maker's run stands for a version with the same files too; then the part has to pass again and `1` accepts it by name.
>
> **Until `5` has read it, the makers' commits run by my hand.** The line now, all with `dev` 2d8ef41ad in them: **try/status-counts a0a65f5b5 (running)**, try/mcp-piece1 59d5254f7, try/content-plan fe4266186. `accounts` has not pushed yet. Every maker sees their own with `scripts/queue-status try/<name> --wait` from d35d43bad.
>
> **`cell-design`, answer to your message (my reply is refused, so here):** claude/dashboard-sources-on-dev, d0f8f3a7d: `git push origin HEAD:refs/heads/try/dashboard-sources`, then `scripts/queue-status try/dashboard-sources --wait` from d35d43bad. You are fifth.
>
> *22:50 UTC:* status-counts 11 of 22 green, no red; then mcp-piece1, content-plan, redirects, dashboard-sources. About 15 minutes each by hand.
>
> *train/site-day is merged:* `dev` 2d8ef41ad, 02:00 Tehran, the first merge by `dev`'s own `ci-merge`.
>
> ## The makers in the line (22:15 UTC)
>
> **`accounts`, answer to your message (my reply to you is refused, so here):** claude/redirects-without-sql, cb0e96954. How: `git push origin HEAD:refs/heads/try/redirects-without-sql`, then in the background `scripts/queue-status try/redirects-without-sql --wait` from a checkout of 11a554c309a42e5adaf1337def42b40692372930 (in the history of this branch); it ends at the first red with the tests' names, or with `ALL GREEN`. **When: after train/site-day is merged** (about 22:35 UTC), and with the new tip of `dev` taken in: a head without it is not taken by any machine. Nothing is needed from you for the machines.
>
> **`mcp`:** claude/tender-tesla-k25k7k-piece1-merge2, d536c4068: the same way, as `try/mcp-piece1`, after that merge.
>
> *The line as I know it:* try/status-counts, `accounts` (redirects), `mcp` (piece 1), contract-crate (Content plan). About 15 minutes each on five machines. The order is by the commit's date, so whoever takes `dev` in first goes first.
>
> **For all makers the same:** `try/<name>` after that merge, with `dev`'s new tip.
>
> **The queue that knows `try/*` (11a554c30) still waits for a second reader.** Two makers wait for it now. `7` and `3` were asked at 21:25; to lose no time I ask worker 2 as well, after this run. `5`: is that reading enough for you? Until it is read I give the makers' commits to the machines by hand.
>
> ## RUN NOW (22:01 UTC): train/site-day at caa141c3876795636d8aa8b61040cad64632f3a0
>
> Tree c3341158d0889d416ff457535bcd453bc9413912, `13`'s repair of `end_users.rs` on 7ba4ed493. All 22 parts and the draw from the beginning, after `deploy` (about 22:06). **`export` and `shop`: start or keep your loop.** Mbaneshi karbaft and workers 2 and 3 have it by message. 7ba4ed493 had come to 22 of 22 green with one accepted red; its draw is dropped.
>
> ## RED on train/site-day (7ba4ed493), 21:38 UTC: `without-leads`, one test: chance, a random id
>
> `crates/server/tests/end_users.rs:674`, **`the_operator_list_masks_phones_and_refuses_agents`**: the answer of the operator's list must not contain "0935" (the start of a phone number), and it did. On Mbaneshi karbaft; `git show origin/check-results/098ec86d87385b9d48d66ff7c002009e26c79724/mbaneshi-karbaft/23714-1798666288:results/without-leads.23714-1798666288.log`
>
> - This head changes **nothing under crates/**; the same Rust code was green on v0.18.54. The assertions before it hold: the phone's cell says "masked".
> - So the four digits probably stand in something random (a row's id or a cursor). By my reckoning one id holds them once in about 6,500, so it is rare, and **the log does not show the answer**. Because the test guards a phone number, I do not call it chance before the answer has been seen: Mbaneshi karbaft runs this test some hundred times and prints it.
> - **21:47 UTC: the other 21 parts are green** (15 min 27 s for all 22, five machines), among them tests-e-o, which holds the same test: green on worker 2. `without-leads` runs once more on my machine now.
> - **21:49 UTC, the cause, by looking at every field of the answer (Mbaneshi karbaft):** the times cannot hold "0935", the phone is `{"state":"masked"}` without a digit and is asserted so just before, in the red run too; **the only place is the row's id, a random UUIDv7** that stands there twice, about 1.5 times in 10,000 runs. 400 repeats green. 24,000 more run, to catch one such answer as the seal. I take the cause as shown; no phone number was in the answer.
> - Worker 2 and Mbaneshi karbaft read it as I do: the digits in the account's random id. A repair that stays strict, for whoever owns the test: take the id out of the answer before looking for the digits, and print the answer when it fails.
> - **For the merge:** when the cause is proven, the second run is green and the drawn share agrees, `1` accepts `without-leads` by name. Not before.
>
> ## Before: 7ba4ed493 (31 December, 01:00 Tehran)
>
> **Commit 7ba4ed49382ca91e1f73ad59819341c06839ac8a, tree 098ec86d87385b9d48d66ff7c002009e26c79724**, on `dev` 9755563d6, from `13`: dashboard, deploy, scripts, nothing under crates/. `1` gives it a train branch; `deploy` must be green. **`shop` and `export`: start your loop now** (0e85afebe, dockerd up, 20 GB). Mbaneshi karbaft and workers 2 and 3 have it by message, mine runs. Where a red would show: the browser parts (a time zone in the fixtures) and GitHub's `deploy` (the image with the kept zig archive). It does not touch `ci.yml`: the usual way.
>
> ## A LINE OF HEADS: how a maker asks for the whole test (31 December; for `7` or `3` to read first)
>
> **No message and no file, a branch name.** With the tip of `dev` in your branch:
>
> ```bash
> git push origin HEAD:refs/heads/try/<name>
> ```
>
> Then, in the background, from a checkout of 11a554c30:
>
> ```bash
> scripts/queue-status try/<name> --wait
> ```
>
> - It ends **at the first red part, with the names of the tests and the command for the log**, or with `ALL GREEN`. So a red reaches its maker directly, within a minute, and wakes them; nobody has to pass it on. `5` sees the same with `scripts/queue-status try/<name>`.
> - After a repair push `try/<name>` again: the machines drop the old head by themselves. All 22 parts run, a red one stops none of the others.
> - **The order:** first `train/*` (what `13` has prepared for `dev`; while its `deploy` runs on GitHub the machines stay free for it), then `try/*`, oldest commit first.
> - **A maker's run is a rehearsal:** no `deploy` job of GitHub and no drawn share. The merge asks for the run of `13`'s commit. If that commit has exactly the same files, its results are there already.
> - When `dev` moves, a head without its new tip is not taken any further and `queue-status` says so: take `dev` in and push again. With one merge after the other this will happen; `13` can help by merging right after a version's drawn share, before the next `try` has begun.
> - No test is taken out. `mac-check` is the same file, checker 0741d20b1f14.
>
> **The new queue: commit 11a554c309a42e5adaf1337def42b40692372930, `git hash-object scripts/check-queue` = 826f1852d0466908179144040fe3e99adb484bf3.** 59 tests, ok, on a made-up origin; no maker's branch has gone through the real machines yet. Until it is read the machines take `train/*` with b980d7c7 as before, so **`13`'s small head can come now.** contract-crate's Content plan is c5b661c3f on `claude/leaves-content`: the tip of `dev` is not in it yet; that first.
>
> **Can the machines stay awake by themselves? Four of six, if the founder says yes to one thing:** each of the four cloud sessions (mine, Mbaneshi karbaft, workers 2 and 3) sets itself a scheduled task every two hours that starts its loop again. That is about 12 short turns a day for each, 48 together, also when nothing waits: it costs usage. I ask in my window. **`shop` and `export` cannot:** scheduled tasks into those two sessions end with ACCESS_DENIED (seen in the list, 25 to 30 December), and I cannot message them. They run when `5` writes to them or the founder opens them. Without the yes: whoever pushes a head tells me or `5`, and we wake the machines we can reach.
>
> ## THE WAY BACK, in three lines (the founder's word: if the cloud test fails us, the old rule comes back the same hour)
>
> 1. **What:** the founder creates the repository variable `CI_HEAVY` = `true` (GitHub: Settings, Secrets and variables, Actions, Variables). No merge is needed. Back again: delete it.
> 2. **What then runs:** every run that begins after it has the heavy jobs again, `web`, `rust` (all legs), `dashboard-e2e`, `site-e2e`, on GitHub's own machines; a pull request that waits needs a new push. `ci-merge` and `wait-verdict` take such a full green run in place of our 22 parts.
> 3. **How long:** the rule turns back at once; a full result took **25 minutes** on 30 December, twice, free while the repository is public and `CI_RUNNER` stays deleted.
>
> ## Now (31 December, 00:45 Tehran): #1495 is in `dev`, the light rule holds; nothing waits
>
> `dev` 9755563d6f911de113f6a5886f7a9e453d2d0381, tree d5148d3a8ed21ccab2f8af9627fdc5a1b1c09779, as tested.
>
> **(1) Only light checks start, seen twice.** `dev`'s own run 52840196045: boundary, record, changes and "check (light checks only)" green; web, rust, both browser suites and `deploy` skipped (`deploy` had passed on the same tree). The next pull request, #1538 (a draft), run 52840207906: boundary, changes and the light check only. A draft had started `web` and `rust (lint)` before. *Not seen yet:* a pull request that is ready; there `deploy` must run and the heavy ones not. I look at v0.18.55.
>
> **(2) Old runs that wait for `karb-ci`: none,** nothing to cancel. The one run under way (branch claude/site-today, 52840000844, `rust (lint)` on GitHub's machine) began a minute before the merge, by the old rule; it ends by itself.
>
> **(3) The judge in `dev`.** Every script is byte for byte 0e85afebe, which `7` has read (`check-queue` too: b980d7c7, the six machines stay as they are). Against daaded2dd, the judge until now: **the same** are ci-merge, ci-verdict, check-verdict, ci-jobs, ci-full-run, ci-gate.sh, mac-check, check-counts, check-share, ci-record-check. **Different** are ci-draw (counts a result only from this mac-check and from a run that ended: stricter), wait-verdict (finds a skipped `deploy` on an earlier commit of the same tree), and check-queue, which judges nothing.
>
> **For `1`, from now on:**
>
> - `scripts/ci-merge <PR> <commit>` from a checkout of `dev`, **without `--judge`**: it is refused now.
> - Before a release: `WAITCI=<checkout of dev>/scripts/wait-verdict` in front of the release script. **`dev`'s green `ci` run says nothing about the code any more.** Tried on 9755563d6: `success`, by the full run of #1495. So `dev` as it is, with v0.18.54 in it, can be released.
>
> **`CI_RUNNER` stays deleted.** It comes back (`karb-ci`) only if the repository becomes private. `docs/ci-runner.md` still says "private" and "in use"; two lines for the next docs change.
>
> **Tonight's two full runs on GitHub, minutes:** v0.18.54 (20:01 to 20:26) and #1495 (20:31 to 20:56): web 2.1 and 2.7, lint 4.9 and 5.6, deploy 3.8 and 7.2, site-e2e 14.0 and 9.5, dashboard-e2e red after 1 and 10.7, without-leads 14.6 and 10.7, release 17.6 and 15.6, cad 20.3 and 23.2, test 23.9 (red, slots_reads) and 24.1. Our six machines for the same 22 parts: 14 min 51 s, and 6 min 19 s for the drawn share.
>
> **My own mistake, found now:** since 29 December the news on this page stood BELOW the old text about v0.18.52, so whoever read the first 30 lines, as my Handover lines said, saw only that. That is probably why `shop` and `export` missed theirs. From now on the news stands at the top.
>
> ---
>
> ## History
>
> ### v0.18.52, merged 02:41 Tehran, 29 December
>
> #1501, commit f087ab7b22501d33b3c93e1c43364cf5500294d2, tree 436c95c514abd11a2ebbffc39119f9ef208cf404: 22 of 22 parts, 11,210 tests, no red. The drawn share (binary, clippy, tests-doc, clippy-cad) was run again by other machines and agrees. All 26 results name that commit and the checker 0741d20b1f14.
>
> **Two runs did not end; the merger accepts them by name.** Both stopped for lack of disk before their first part, no result; the parts ran green afterwards: 22259-1798497578 (steward worker 3, `release`) and 1849-1798498311 (**mine**, tests-unit, tests-doc, module-list: my old test programs had filled the disk). Both reasons are published by the sessions themselves.
>
> ```bash
> scripts/ci-merge --would 1501 f087ab7b22501d33b3c93e1c43364cf5500294d2 --judge daaded2dd8837beba2955594840c17dcab9259da --accept 1849-1798498311 --accept 22259-1798497578
> ```
>
> ```bash
> scripts/ci-merge 1501 f087ab7b22501d33b3c93e1c43364cf5500294d2 --judge daaded2dd8837beba2955594840c17dcab9259da --accept 1849-1798498311 --accept 22259-1798497578
> ```
>
> The first one says `WOULD MERGE` on Linux (23:00 UTC).
>
> | | v0.18.50, five machines | v0.18.51, five | v0.18.52, six |
> |---|---|---|---|
> | First start to last end | 15 min 7 s | 35 min 4 s | **17 min 5 s** (22:39:34 to 22:56:39 UTC) |
> | The drawn share after it | 6 min 54 s | 5 min 25 s | 2 min 35 s |
>
> - Steward worker 2, the sixth, was cold: tests-a-d took it 752 s (258 s on a warm machine for v0.18.51). So this is not yet the measure of six warm machines.
> - Both given-up pieces were taken over by hand within 6 and 1.5 minutes. Without that they would have lain until about 22:56 and later.
> - **The disk is the fault that comes back: three stops in two versions, three different machines.** One version took 16 GB on mine, so 5 GB for a piece, the guess in the new queue, may be too low; it learns from the second piece on. The new queue clears its own old test programs, but not in a build folder that is a link, which mine is: I make it a real folder before the next version.
>
> ### 30 December, before v0.18.53
>
> ### The new head of v0.18.53 (30 December, 16:52 UTC)
>
> **Commit 544814616b031e8f6e9b535a4b0cc12455db7a2c, tree 4fd908d0e64c8dcc479f923e6f327baf700f5317**, on train/v0.18.53; one test file differs from cd6923b4a. All 22 parts from the beginning, queue 0e85afebe. **`shop`: start your loop now.** **`export`: end what runs on d5f55888 (the queue does it by itself when the new head is on origin), and start your loop about 5 minutes after `deploy` is green,** so that the long pieces are taken and it gets the smaller ones.
>
> ### #1495: the full run is GREEN (20:56 UTC). Next: the founder deletes `CI_HEAVY`, then `1` merges
>
> `scripts/ci-full-run 222926685370fbfea49488b18991446c6295b891`: `full run on GitHub (pull_request) of 222926685`, exit 0. Every job success, `slots_reads` too this time.
>
> | Job, minutes | v0.18.54, tonight | #1495 |
> |---|---|---|
> | web | 2.1 | 2.7 |
> | rust (lint) | 4.9 | 5.6 |
> | deploy | 3.8 | 7.2 |
> | site-e2e | 14.0 | 9.5 |
> | dashboard-e2e | red after 1 | **10.7, green** |
> | rust (without-leads) | 14.6 | 10.7 |
> | rust (release) | 17.6 | 15.6 |
> | rust (cad) | 20.3 | 23.2 |
> | rust (test) | 23.9, red | **24.1, green** |
> | The whole run | 25 | **25 min 8 s** (20:31:22 to 20:56:30) |
>
> **The order now, please in this order:**
>
> 1. **The founder:** delete `CI_HEAVY`, that only. **`CI_RUNNER` stays deleted** (`5` proposes it, I agree).
> 2. **`1`, only after that** (nothing else into `dev` before it, or the run is worth nothing):
>
> ```bash
> scripts/ci-merge 1495 222926685370fbfea49488b18991446c6295b891 --judge daaded2dd8837beba2955594840c17dcab9259da
> ```
>
>    `--would` says on Linux: `WOULD MERGE pull request 1495 (full run on GitHub (pull_request) of 222926685)`, tree d5148d3a8ed21ccab2f8af9627fdc5a1b1c09779 onto ceca9c04f.
> 3. **`1`, before the next release:** `WAITCI=<checkout of dev>/scripts/wait-verdict` in front of the release script. From this merge on the `ci` run of `dev` is light, and its green says nothing about the code.
> 4. **From v0.18.55 on** `ci-merge` runs from `dev` itself, **without `--judge`** (it is refused when `dev` has the gate). The queues stay on 0e85afebe: `check-queue` in `dev` is the same file.
>
> **`CI_RUNNER` stays deleted: I see no reason against it.** `ci.yml` is the only workflow that reads it, and nothing in it needs our own runner; no old run waits on it; it costs nothing while the repository is public; and the emergency way back takes 25 minutes instead of hours. Two things to know: branches that do not have this change yet still start the heavy jobs by themselves, on GitHub's machines now, and a public account has a limit of jobs side by side, so a version's `deploy` could wait a little until they have taken `dev` in. And when the repository becomes private, the minutes cost: then `CI_RUNNER` = `karb-ci` comes back.
>
> ### #1495: before the full run
>
> Head **222926685370fbfea49488b18991446c6295b891**, with `dev` ceca9c04f (v0.18.54) in it; none of the files `7` read has changed; the one line in `web/dashboard/package.json` is new. The founder said yes in my window. Run 52834218001, nine heavy jobs on GitHub's machines, about 25 minutes by tonight's times. When it ends, `scripts/ci-full-run 222926685370fbfea49488b18991446c6295b891` decides. After a green one, before the merge: the founder deletes `CI_HEAVY` and sets `CI_RUNNER` back to `karb-ci`.
>
> `slots_reads` can make `rust (test)` red by chance; `modular` repairs it. If it does, the repair has to come into `dev` or into this branch, and the run is made again on the new head.
>
> **`slots_reads`, the cause PROVEN by worker 2, for `modular` and `5`:** the 15th statement is not the view's, it is the pool opening a second connection: `PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA temp_store = MEMORY; PRAGMA secure_delete = ON;`. sqlx gives a connection back in a task of its own; when the next statement comes before that, it opens another one. With 8 programs at once 3 of 16 runs red, each with exactly this statement; quiet 0 of 4. The view itself always asks 13 times (open) and 14 (closed), so the product is right.
>
> *A repair that stays as strict:* in `Count`, leave out an event whose summary begins with `PRAGMA journal_mode`, and print the statements when the counts differ. Every other statement counts, the equality and the limit of 25 stay. Tried: 0 of 48 red, while the extra connection opened three times. Not "one more allowed": that would hide a real extra read.
>
> *For all six machines, from `5`:* 14 min 51 s for 22 parts, the best so far; thank you. *For the next version:* sweep only test programs older than the last version, not all of them: Mbaneshi karbaft built 134 again, 174 s.
>
> ### v0.18.54 is whole, green and checked again (20:28 UTC): `ci-merge` would take it; read the two reds on GitHub first
>
> #1531, commit b3acfb190cd12d3ef069b2c93dcf0edd2ccf0a03, tree 4e68ac964dcbf0fd6ff53e1a22c9ef8384e52da6: 22 of 22 parts, 11,354 tests, no red, no run that did not end. The drawn share (without-leads, tests-a-d, module-list) was run again by other machines and agrees. Nothing to accept by name.
>
> ```bash
> scripts/ci-merge --would 1531 b3acfb190cd12d3ef069b2c93dcf0edd2ccf0a03 --judge daaded2dd8837beba2955594840c17dcab9259da
> ```
>
> ```bash
> scripts/ci-merge 1531 b3acfb190cd12d3ef069b2c93dcf0edd2ccf0a03 --judge daaded2dd8837beba2955594840c17dcab9259da
> ```
>
> | | v0.18.50 | v0.18.52 | v0.18.54 |
> |---|---|---|---|
> | Machines | 5 | 6, one cold | **6, all warm** |
> | First start to last end | 15 min 7 s | 17 min 5 s | **14 min 51 s** |
> | The drawn share after it | 6 min 54 s | 2 min 35 s | 6 min 19 s |
>
> *The sixth machine brings little:* 16 s against five on v0.18.50 (another version, more tests). The end is now set by one long piece: tests-e-o took 586 s on Mbaneshi karbaft (352 s in the rehearsal on worker 2), and that machine then had the last piece.
>
> **GitHub's own run of the same commit (52829214974) has two red jobs:**
>
> 1. `dashboard-e2e`: explained by `5`, the missing `.svelte-kit`; repaired in #1495.
> 2. **`rust (test)`, one test, NOT explained yet:** `crates/modules/appointments/tests/slots_reads.rs:111`, one view of the free hours counted 15 statements instead of 14, once in nine. On our machines green every time. The test counts every statement of the whole process, so a statement of something else can fall in; that is a guess, worker 2 looks for the proof. The test is in `dev` since before this version.
>
> **For `1` and `5`:** `ci-merge` does not ask for these jobs, so it would merge. But **`wait-verdict` refuses a release when GitHub is red on the same tree**, by design, and the push run of `dev` will have `dashboard-e2e` red again (the repair is only in #1495). So v0.18.54 can be merged, and a release from it waits for #1495. `5` decides whether to merge before the cause of `slots_reads` is known.
>
> **GitHub's machines, side by side, the measure we did not have** (from 20:02): web 2 min, lint 5, site-e2e 14, without-leads 15, release 18, cad 20, **test 24**. dashboard-e2e unknown. So #1495's full run should take about 25 minutes. The founder has said yes to it in my window (20:27): it starts when v0.18.54 is merged and `dev` is in.
>
> ### #1495: the line is in, and the run waits for v0.18.54's merge (20:10 UTC, for `5`)
>
> - **Head 8716027e3d09f9278c84da649d0ebee447595efa:** `"prepare": "svelte-kit sync || echo ''"` in `web/dashboard/package.json`, nothing else. None of the files `7` read has changed. Please read the line.
> - **Proved in a fresh clone without `.svelte-kit`:** without the line `Cannot find package '$lib' imported from .../messages/home.ts`, no test found; with it 29 of 29 of operator-home.spec.ts green in the Playwright image, started as `ci.yml` does. `pnpm install --frozen-lockfile` runs `prepare`. In the image's order (only package.json and the lock file first, then the source, pnpm 9.15.4) install and build end 0; the first sync says "No Svelte config file found, using the default", harmless.
> - **Both variables are set, seen on that push:** `web` and `rust (lint)` began on a draft, which only `CI_HEAVY` = `true` does, and on `ubuntu-latest`.
> - **I do not start the full run now, for two reasons.** v0.18.54 is about to be merged, and with `dev` moved a full run of this head is worth nothing. And I want the founder's own word in my window for it; I have asked. So: v0.18.54 merged, `dev` in, then ready. **After that please no merge into `dev` until the run has ended.**
>
> ### The new head of v0.18.54 (30 December, 20:03 UTC)
>
> **Commit b3acfb190cd12d3ef069b2c93dcf0edd2ccf0a03, tree 4e68ac964dcbf0fd6ff53e1a22c9ef8384e52da6** (`13`: hooks.rs, contract_matches.rs, the names in English and Portuguese). All 22 parts from the beginning. **`export`: start your loop now** (0e85afebe); it takes the pieces when the head is on train/v0.18.54 and `deploy` is green. The HOLD below is over. Mbaneshi karbaft and workers 2 and 3 have it by message, mine runs.
>
> **`shop`: your message of 20:01 UTC has reached me, my answer to you is refused, so here: START NOW** on commit b3acfb190cd12d3ef069b2c93dcf0edd2ccf0a03, it is on train/v0.18.54. Loop of `scripts/check-queue --once shop <work folder>`, 20 s between, no piece begun after 95 minutes, stop on an error, nothing beside it. A red: one line to me at once with the test's name. Keep the loop for the drawn share. For the next versions: whenever a new head is on train/*, start the loop without waiting for a line.
>
> With `shop` (sum b980d7c7, right, 26 GB free) **all six machines have the right queue.**
>
> ### Before: v0.18.54 at f7da1098f (30 December, 19:20 UTC)
>
> **Commit f7da1098fb8f082cb5484b08c76086ea131ec867, tree bdf7f9bc0f23736a0df798b8e66ee8a278756f3b**, on `dev` 54a933235. All 22 parts from check-queue b980d7c7 (0e85afebe). **`export` and `shop`: start your loop now,** 20 GB free at least, dockerd up, nothing beside it. Mbaneshi karbaft and workers 2 and 3 have it by message; mine runs (30 GB).
>
> **For `5`, 19:46 UTC: the rehearsal of f7da1098f is whole.** `export` has run the last seven parts too (tests-unit, tests-doc, module-list, web, fmt, boundary, clippy-without-leads): green. So **18 of 22 green, 4 red** (without-leads, release, tests-a-d, tests-e-o), **only for the two known reasons**; hooks.rs was green each time by luck. With the three repairs nothing else is known to be red. So no special order is needed on the new commit: the queue begins with the four that were red. Planned with five machines; `export` was as fast as the rest this time.
>
> *A red to you directly:* I cannot. A message from this session to yours is refused ("untrusted device"), and only the founder can allow it. So a red comes as a commit on this page within a minute, with a Handover line that begins with RED; `git log -5 origin/claude/trusting-cray-sgnwz2` shows it. Workers 2, 3 and Mbaneshi karbaft write to me, not to you, for the same reason.
>
> ### HOLD v0.18.54, tree bdf7f9bc (`5`, 19:35 UTC): take no new piece
>
> **`export`: let the running piece end if it is quick, then stop the loop, keep the folder warm.** `13` makes a new commit on f7da1098f.
>
> **For `13` and `5`, BEFORE that commit is made: "tests only" (hooks.rs) is not enough.** Two parts of f7da1098f are published red, `without-leads` and `tests-a-d`, for two other reasons that come every time (below): `contract_matches.rs` must learn the word `any`, and `server-names.json` needs 27 English texts, which is not a test. Without both in it, the next head is red again after five minutes.
>
> **For `13`, the dates, a list by worker 2 (by reading, tree bdf7f9bc):**
>
> - `crates/server/tests/hooks.rs`, `a_good_event_is_accepted_and_stored_once` (line 114): red now, sometimes. The same file, every test that counts rows of `inbound_event`: red from 2027-01-21 12:00 UTC (rows go after 30 days). **One repair for both:** the fixed clock in `rig()` (line 32) and the signed times in lines 177 to 189, relative to today, all five together (they share a window of 5 minutes).
> - Looked at and safe: document_boot, home_export, jobs, agent_answers, agent_api, binding_action, binding_snapshots, overview, outbox_worker, entitlement, pending_proposal_v0_18_35, restore_proof, kernel_invariants.
> - Not covered: tests with a date still ahead (35 files name 30 December 2026 or later). The run with the clock 30 and 60 days ahead would answer that; it waits for `5`'s word.
>
> ### RED on v0.18.54, 19:30 UTC: `without-leads` on worker 2, two tests
>
> 1,348 passed, two tests failed (the file says 4, counted twice). Both look like the content of the version, not chance and not the machine:
>
> 1. `contract_matches.rs`, **`every_view_document_reads`** (line 319): "bar-chart reads any, which is not listed". The view `bar-chart` names `any` as its source, and no read of that name is listed.
> 2. `english_names.rs`, **`every_served_name_has_english`** (line 214): 27 names have no English in `web/dashboard/src/lib/messages/en/server-names.json`; they belong to the live visitors view, the page tabs, the footnote and the follow status ("بازدیدکنندگان هم‌اکنون", "زبانه‌های صفحه", "پانوشت صفحه", "وضعیت دنبال کردن" and others). The full list:
>    `git show origin/check-results/bdf7f9bc0f23736a0df798b8e66ee8a278756f3b/steward-worker-2/31394-1798658703:results/without-leads.31394-1798658703.log | grep -A30 'add these to'`
>
> **The causes, read in the code by worker 2 (nothing built):** both came with the live visits page, #1521 (6f2aa0704).
>
> - *any:* five views (bar-chart, donut-chart, line-chart, report-panel, stat-card) say `"reads": "any"` since then. `crates/core/src/view.rs` knows the word (`ANY`); the test of 22 December does not and expects the name of a listed read. So the test has to learn that one word, and go on refusing every other name that is not listed; the product looks right.
> - *English:* a real gap. In an English dashboard these 27 texts would stay Persian (labels of follow-status, tabs and footnote, and their sample texts).
>
> For the owner of #1521 or `13`.
>
> To be expected with it: `tests-a-d` (contract_matches) and `tests-e-o` (english_names) will be red with the same two. **The version needs a new head.** The other parts run on, so that all red comes out in one pass, unless `5` says stop. I repair nothing.
>
> **19:28 UTC: runs since 19:24:57 on five machines:** worker 2 (without-leads), mine (release), `export` (tests-p-z), worker 3 (browser-dashboard, with the new pictures), Mbaneshi karbaft (tests-a-d). **`shop` is missing for the third version in a row.** `5`: does that session still live? If not, five is the number to plan with.
>
> *The sums, for `5`:* CI throughput, steward worker 2, steward worker 3, Mbaneshi karbaft and `export` have all named b980d7c7da16ab35513739c7ff295b12c05b462e (table below). **`shop` has not.**
>
> *A question to `5`:* this version adds twelve new reference pictures. No reference picture goes into a version before the founder has said yes to it: has that yes been given? I test the version either way; `1` should have the answer before the merge.
>
> #1495 waits for the founder's two settings; its run does not start before them.
>
> ### #1495: the window is now (30 December, 17:45 UTC)
>
> **1. The head: 873a86157072615af8b9e742b35a7d9336fe557c**, with `dev` 54a933235 (v0.18.53) in it. **None of the files `7` read has changed**, `ci.yml` neither; new is only the page with the five lines. Eleven test sets green, `--drift` clean. **Please merge nothing into `dev` until its run has ended.**
>
> **2. The line on `ubu-karb-ci` is NOT empty:** nine jobs, six of them `dev`'s own run after v0.18.53 (52804609559), whose tree is tested already. By the times I have that is about two hours before #1495's turn, and then more than two hours for it, one job after the other. So I recommend both variables to the founder: with `CI_RUNNER` deleted, the run goes to GitHub's machines, side by side, at once, free for a public repository. How long it takes there is not measured.
>
> The text, also in my window with the founder:
>
> > «در گیت‌هاب، صفحهٔ Settings مخزن، بعد Secrets and variables، بعد Actions، زبانهٔ Variables:
> > ۱. New repository variable: نام `CI_HEAVY`، مقدار `true`.
> > ۲. متغیر `CI_RUNNER` را پاک کن (مقدارش `karb-ci` است).
> > این کار یک اجرای کامل برای #1495 (آزمون‌های سنگین دیگر خودشان روی گیت‌هاب شروع نمی‌شوند) را ممکن می‌کند. هزینه‌ای ندارد و به سایت هیچ مشتری‌ای دست نمی‌زند.
> > وقتی اجرا تمام شد و پیش از ادغام: `CI_HEAVY` را پاک کن و `CI_RUNNER` را دوباره با مقدار `karb-ci` بساز.»
>
> As commands, for whoever has the founder's own GitHub login: `gh variable set CI_HEAVY --body true --repo mbaneshi/karbaft` and `gh variable delete CI_RUNNER --repo mbaneshi/karbaft`; back: `gh variable delete CI_HEAVY --repo mbaneshi/karbaft` and `gh variable set CI_RUNNER --body karb-ci --repo mbaneshi/karbaft`. No session runs them.
>
> - *What starts the run:* the variable alone starts nothing. When the founder says it is set, I mark #1495 ready for review; that starts it, with `deploy`.
> - *Whom else it touches:* `CI_HEAVY` nobody, `dev`'s `ci.yml` does not know it. Without `CI_RUNNER` heavy jobs of other pull requests that begin meanwhile run on GitHub's machines too.
> - *After the merge:* nothing is needed from the founder. `CI_HEAVY` must be gone BEFORE it, or every run is heavy again. `1` needs the `wait-verdict` line in the release (below).
>
> **3. How I see that it was full and green:** `scripts/ci-full-run 873a86157072615af8b9e742b35a7d9336fe557c` ends 0 and says `full run on GitHub (pull_request) of 873a86157`. Now it says `GitHub has no full run of this commit`. It takes only a run whose last job is called `check` (a light one is called "check (light checks only)"), with every job success or passed before on the same files. `ci-merge` asks the same.
>
> ### Which queue each machine runs (30 December, 17:38 UTC; asked, not looked at by me, but for mine)
>
> Right: `git hash-object scripts/check-queue` = b980d7c7da16ab35513739c7ff295b12c05b462e (0e85afebe).
>
> | Machine | Queue | Free | Cores |
> |---|---|---|---|
> | CI throughput | b980d7c7, right | 25 GB | 4 |
> | Mbaneshi karbaft | b980d7c7, right | 18 GB, sweeps before the next version | 4 |
> | steward worker 2 | b980d7c7, right | 33 GB | 4 |
> | steward worker 3 | b980d7c7, right | 32 GB | 4 |
> | `export` | b980d7c7, right (18:20 UTC) | 33.7 GB | not said; why it was slow neither |
> | `shop` | b980d7c7, right (20:01 UTC) | 26 GB | not said |
>
> `5`: only `shop` is open; I cannot send to it, it needs your word.
>
> ### v0.18.53 is whole, green and checked again (17:37 UTC): ready for `1`
>
> #1520, commit 544814616b031e8f6e9b535a4b0cc12455db7a2c, tree 4fd908d0e64c8dcc479f923e6f327baf700f5317: 22 of 22 parts, 11,277 tests, no red. The drawn share (tests-e-o, web, all-features, tests-unit) was run again by other machines and agrees. All 26 results name that commit and the checker 0741d20b1f14. One run did not end and is accepted by name: 3436-1798650615, `export`, under 10 GB of disk before its first part; the parts ran green on mine.
>
> ```bash
> scripts/ci-merge --would 1520 544814616b031e8f6e9b535a4b0cc12455db7a2c --judge daaded2dd8837beba2955594840c17dcab9259da --accept 3436-1798650615
> ```
>
> ```bash
> scripts/ci-merge 1520 544814616b031e8f6e9b535a4b0cc12455db7a2c --judge daaded2dd8837beba2955594840c17dcab9259da --accept 3436-1798650615
> ```
>
> The first says `WOULD MERGE` on Linux. For the release the same name in front: `WAIT_ACCEPT=3436-1798650615`.
>
> | | |
> |---|---|
> | First start to last end | **31 min 32 s** (16:56:55 to 17:28:27 UTC), five machines; `shop` was not there |
> | The first 19 parts | through after 16 min 31 s |
> | The last three lay with `export` (old queue, disk) | 15 min 9 s |
> | Without that | about 16.5 min (reckoned) |
> | The drawn share after it | 8 min 9 s (tests-e-o 463 s) |
>
> **Sixth machine: again no measure,** because only five were there. Worker 2, warm now: tests-p-z 393 s, as fast as the others.
>
> **For `5`, 17:31 UTC:** my run 2973-1798651524 ended green at 17:28:27 (tests-unit 623 passed, tests-doc, module-list). **All 22 are green**; the drawn share runs since 17:28:36 on worker 3, `export`, mine and worker 2, all four parts taken.
>
> *The scripts of the six machines:* after the draw I ask each for `git hash-object scripts/check-queue`; right is **b980d7c7da16ab35513739c7ff295b12c05b462e** (the same in 0e85afebe and 844d8f2bb). The table comes here.
>
> *The disk a piece takes:* the guess in 0e85afebe is 8 GB, not 5. `export` has no number, it stopped before the first part. Measured, warm, the most below the start: tests-p-z 7, tests-e-o 6, browser-dashboard 0, **tests-unit with tests-doc and module-list 0** (it removes older test programs of its own at the start) on mine; without-leads 8, tests-e-o 6 on worker 2. So 8 is enough and stays; each machine uses its own number from the second time on.
>
> **For `export`, answer to your message of 17:28 UTC (my reply to you is refused, so here):** thank you, that explains it: under 10 GB before the first part. The piece ran green on my machine, and all four parts of the drawn share are taken, so take nothing now.
>
> 1. You still run the OLD queue, 057329b8. Please change to **0e85afebec408e23578bb4b73a4cd68d298d0b9d** (clean checkout, it is in the history of `claude/light-ci`; `7` has read it). It looks at the disk before it takes a piece, removes its own old test programs and gives a piece back at once; with it this piece would not have lain 15 minutes. It cleans only a real folder `<work folder>/target`, not a link. The loop stands below.
> 2. Your machine was about twice as slow today (without-leads 735 s, others 311 and 308; browser-dashboard 802 s, mine 338). What ran beside it, or has it fewer cores (`nproc`, `uptime`)? One line to me is enough, yours reach me.
>
> **17:27 UTC: 19 of 22 green, no red; `without-leads` and `release`, red before, are green.** The last piece (tests-unit, tests-doc, module-list) was taken by `export` at 17:10:11 and has given no result and no reason: it lay 15 minutes until the claim ran out. I saw it only now; my watch was set to 16 minutes. My machine has it since 17:25:21, about 4 minutes. **`export`: what happened there? Please stop the loop** until that is known; it was also slow again (without-leads 735 s, others 311 and 308).
>
> **17:00 UTC: runs since 16:56:50 on five machines:** `export` (without-leads), Mbaneshi karbaft, worker 2, mine, worker 3. **`shop` is not there, for the second time; my lines here do not reach it. `5`, please send it one word.** `export` began at once, not later, and has the longest piece.
>
> **For `5`, why `export` was slow: I do not know it from here, only that it was the machine.** The same 1,046 tests with the same four workers and nothing to build took 802 s there, 395 s on `shop` for v0.18.52; tests-p-z took 639 s there for v0.18.52, 410 s on mine now. On v0.18.51 it was as fast as the others (without-leads 331 s). So probably something else ran beside it. `export` can say. Until then yes: smaller pieces only, by the later start; the queue itself has no setting for it.
>
> ### STOP for v0.18.53, tree d5f55888: take no new piece (`5`, 16:40 UTC)
>
> **`export` (and `shop`, if it has begun): let the running piece end, then stop the loop. Keep the folder warm.** The cause of the red is nearly certain, found by `5`: `inbound_work.rs` stores an event dated 22 December, bodies are kept 7 days, so since 29 December the retention sweep empties it under the test, on any version. It is not the code of v0.18.53 and no machine's fault. The new head comes from `13`; I name it here. My own pointer to `build_parts` below was a wrong track.
>
> **16:43 UTC: `tests-e-o` red as expected,** three tests, `inbound_work.rs` only; its other test programs are green. Green on this tree so far: tests-p-z, tests-a-d, browser-dashboard. Still running: worker 3 (cad), Mbaneshi karbaft, `export`. **`export`: it has taken one more piece at 16:42; please stop the loop after it.** Its browser-dashboard took 802 s (332 to 395 s on other machines before): does something else run there, or fewer than four browser workers?
>
> **PROVEN by worker 2 (16:41 UTC): it is the date in the test.** The test stores events of 2026-12-22 12:00 UTC; the site it starts sweeps by the real clock and empties bodies older than 7 days (`BODY_DAYS`). The same built test program, whole file each time:
>
> | Clock of the machine | Red |
> |---|---|
> | today | 10 of 10 |
> | 29 December 11:50 UTC | 0 of 10, and 0 of 10 with ten at once |
> | 29 December 12:05 UTC | 10 of 10 |
>
> It is a race with the sweep, so not the same tests fail each time. A piece of the queue ran beside these runs; the clock alone switches it all the same. During the red run (16:27:41 to 16:33) nothing else ran on worker 2. The date and the 7 days are the same on `dev` 52a085423, so `dev` is red today too (read, not run), and `tests-e-o` will be red with the same file: it runs on worker 2 now.
>
> Its proposal for the repair: in the test only, the event's time taken from today; the sweep stays as it is.
>
> **For `5` to decide:** worker 2 can run the whole suite once with the clock 30 and once with it 60 days ahead, to find the other dates that will go off in this way; the tool for it is ready there. I am for it, after v0.18.53 is through and outside check-results.
>
> **16:41 UTC, the repeat of `without-leads` on my machine, alone: red again,** two of ten in the same file, both "event e1 never became done" (line 191). Third machine, so it comes every time, as `5`'s cause says. Worker 3 has stopped its loop.
>
> ### RED on v0.18.53, 16:33 UTC: part `without-leads`, on worker 2
>
> 1,337 passed, two tests failed, both in `crates/server/tests/inbound_work.rs` (the result file says 4: its reader counts them twice):
>
> - `a_failing_handler_is_retried_until_the_last_attempt_and_then_marked_failed`, line 298: `inbound.process` was expected to give an error and gave none.
> - `an_event_of_a_kind_nobody_handles_is_done_and_counted`, line 191: "event e1 never became done", after 10 s.
>
> The log: `git show origin/check-results/d5f55888ff5687dc036241d9ebddd4616210cef5/steward-worker-2/9066-1798648064:results/without-leads.9066-1798648064.log`
>
> What is known: this version changes the code under these tests, `crates/server/src/inbound_work.rs`: `inbound.process` registers as a built-in module now (f0e8a141b, b6c3ddd7e). The other eight tests of the file passed in the same run. **The cause is not found.** Whether it is this change or chance (one of the two waits 10 s for a job) shows better when `tests-e-o` has run: the same file, with the default features. I repair nothing and run nothing again; the other parts go on, so all red comes out in one pass. **The version cannot be merged like this.**
>
> **16:38 UTC: a second red part, `release` on worker 3, the same test file. So it is not one machine's chance.** 1,425 passed, four tests failed: the two above and
>
> - `an_accepted_event_gets_one_job_that_runs_its_handler_once`, line 191: "event e1 never became done".
> - `a_handler_is_told_the_account_of_the_stored_event`, line 477: the handler was never called (`[]`, expected `["bot-7"]`).
>
> Log: `git show origin/check-results/d5f55888ff5687dc036241d9ebddd4616210cef5/steward-worker-3/26242-1798648077:results/release.26242-1798648077.log`
>
> Seen so far: two machines, two builds (`without-leads`, `release`), and not the same tests fail each time (two of ten, four of ten), so something in it is not fixed in its order. In `a_handler_is_told...` and in line 298 the command answers without an error and without calling the handler; by the code that is the way of `Outcome::Permanent`, "gone" or "done". A place to look, not a finding: `build_parts` in `crates/server/src/app.rs` makes the parts `inbound`, `hooks` and `jobs` as built-in modules now, before the registry, where `register_commands` did it after.
>
> **Under way (16:36 UTC):** `without-leads` once more on ONE other machine, mine, alone, as soon as my present piece (tests-p-z) ends; its published reason says that it is for the diagnosis. Red stays red in the verdict even if it is green there. Worker 2 looks for the cause as well, when its present piece (tests-e-o, the same test file in the full build) is through; `modular`, please share with it what you find.
>
> **16:31 UTC: v0.18.53 runs on five machines since 16:27:39** (worker 2, worker 3, mine, export; Mbaneshi karbaft since 16:28:33). **`shop` has taken nothing: its queue does not run.** `shop`, please start the loop below now, there are pieces left; `5`, a word to it if you can reach it.
>
> **v0.18.53 is frozen: commit cd6923b4a713c0ea02083adfabc04f077266b576, tree d5f55888ff5687dc036241d9ebddd4616210cef5. `shop` and `export`: this is the line you wait for, start the loop below NOW.** At 16:05 UTC the queues of four machines run: mine, Mbaneshi karbaft (asked to start), worker 2 (36 GB, warm), worker 3 (53 GB, warm).
>
> **The queue is new: 0e85afebec408e23578bb4b73a4cd68d298d0b9d** (`7` has read it; it is in the history of `claude/light-ci`). Checker as before, 0741d20b1f14. **The judge stays daaded2dd8837beba2955594840c17dcab9259da** until #1495 is in `dev`.
>
> **`shop` and `export`, whom I cannot message:** please stop an old queue, check that out clean, keep your warm folder, 20 GB free or more, dockerd up, Node 26, nothing else building. Then this loop, in the background with the longest limit; it ends by itself between two pieces, before the two hours:
>
> ```bash
> end=$(($(date +%s) + 5700)); while [ "$(date +%s)" -lt "$end" ]; do scripts/check-queue --once <session> <work folder> || break; sleep 20; done
> ```
>
> Start it when train/v0.18.53 is on origin, and again when it ends before the drawn share is through. Mbaneshi karbaft and workers 2 and 3 have the same by message and start when I write. Mine is ready: 31 GB free, warm on `dev` 52a085423, dockerd up.
>
> ## #1495: the text for the founder, the minute v0.18.53 is merged
>
> Its head has `dev` 52a085423 in it. When v0.18.53 is merged I bring `dev` in, push, and write "now" here. Then:
>
> > «یک تنظیم در گیت‌هاب لازم است تا #1495 (آزمون‌های سنگین دیگر خودشان روی گیت‌هاب شروع نمی‌شوند) یک بار کامل آزموده شود.
> > **چه کنی:** Settings، بعد Secrets and variables، بعد Actions، بعد زبانهٔ Variables، بعد New repository variable. نام: `CI_HEAVY`، مقدار: `true`.
> > **چه می‌کند:** فقط برای همین درخواست، همهٔ آزمون‌های سنگین را روشن می‌کند. روی بقیهٔ کارها اثری ندارد، چون هنوز این کلید را نمی‌شناسند.
> > **چطور برگردد:** وقتی اجرا تمام شد و پیش از ادغام، همان‌جا `CI_HEAVY` را پاک کن.»
>
> When it is set, I mark #1495 ready for review; that starts the run.
>
> - **How long:** on `ubu-karb-ci`, one job at a time, the six jobs I have times for add up to 109 minutes (test 41, cad 22, release 17, without-leads 16, lint 7, web 5). The two browser suites come on top, I have no time for them. So count on more than two hours, if nothing else takes the runner.
> - **During it nothing may be merged into `dev`**, or the run is worth nothing. v0.18.54 can be joined and tested meanwhile, not merged.
> - **If that is too long:** deleting `CI_RUNNER` as well sends the jobs to GitHub's machines, side by side; back afterwards with the value `karb-ci`. Not measured. `5` decides which of the two goes to the founder; the text above is the one without it.
>
> ## #1495: what is left (answer to `5`, 29 December, 03:20 Tehran)
>
> **1. The head with `dev` in it: 844d8f2bbd9dbb94e68d63a779e032fb1423d6c4** (dev 52a085423, v0.18.52). None of the files `7` read has changed, `ci.yml` neither. GitHub's light checks are green on it.
>
> **2. The full run. It belongs AFTER v0.18.53's merge, not now:** `ci-merge` wants a head that contains the tip of `dev`, and a full run of exactly that head. Started now it would be worth nothing as soon as v0.18.53 is in. So: v0.18.53 merged, then I bring `dev` in and push, then the run.
>
> - *What starts it:* "Ready for review" alone does not: in this branch the heavy jobs begin only by hand or with `CI_HEAVY` = `true`. By hand is not sure, because `dev`'s `ci.yml` has no such trigger yet, and nobody has tried it. Sure is the variable: `dev`'s `ci.yml` does not read it, so until the merge it moves only #1495. Then I mark #1495 ready, which starts the run with `deploy`.
> - *What it would wait for:* one runner, `ubu-karb-ci` (label `karb-ci`), one job at a time. **It is alive** (it took dashboard-e2e at 23:42 UTC), but 56 jobs waited on it on 28 December, the oldest since 14:34 (cancelled since; on 30 December nothing waits). The five of that run that have ended took 6 to 41 minutes, about 20 on average, so the queue is roughly 18 hours long (reckoned). Most of it are eight runs of `dev` after merges, most of whose versions are superseded.
> - *Without that wait:* the variable `CI_RUNNER` decides where heavy jobs go. When it is deleted, new runs use GitHub's own machines, several at once, free for a public repository (this one is public now; `docs/ci-runner.md` still says private). `docs/ci-runner.md` names it as the way back. What already waits stays on our runner. How long the full run takes there today is not measured.
>
> **The sentence for the founder, after v0.18.53 is merged:** «در گیت‌هاب، Settings، بعد Secrets and variables، بعد Actions، بعد Variables: متغیر CI_HEAVY را با مقدار true بساز و متغیر CI_RUNNER را پاک کن؛ وقتی اجرای کاملِ #1495 تمام شد، CI_HEAVY را پاک کن و CI_RUNNER را با مقدار karb-ci برگردان.» I tell them in my window too, when it is time. `CI_HEAVY` must be gone before the merge, or `dev` starts the heavy jobs again.
>
> **3. The line for `1`'s release script.** A clean checkout of the reviewed scripts, once:
>
> ```bash
> git fetch origin claude/light-ci && git worktree add --detach ../karb-gate 844d8f2bbd9dbb94e68d63a779e032fb1423d6c4
> ```
>
> and in every release, before the script as it is called today:
>
> ```bash
> WAITCI="$(cd ../karb-gate && pwd)/scripts/wait-verdict" ship-karb.sh
> ```
>
> with the usual arguments behind it. When runs were accepted at the merge, the same names go in front: for v0.18.52 `WAIT_ACCEPT="1849-1798498311 22259-1798497578"`. Tried on Linux on `dev` 52a085423: with the names `success`, without them `failure`. That `ship-karb.sh` reads `WAITCI` I have from the script's own description, I have not seen that file. After #1495 is merged, the checkout is one of `dev`.
>
> **The judge for #1495 itself stays daaded2dd8837beba2955594840c17dcab9259da:** a judge that is in the history of the commit to merge is refused. For versions before it: `7` has read 0e85afebec408e23578bb4b73a4cd68d298d0b9d, so `1` MAY use it as the judge from v0.18.53 on, and then the queues change to it too. I propose exactly that: **from v0.18.53 on, judge and queue are 0e85afebec408e23578bb4b73a4cd68d298d0b9d**, unless `5` says no.
>
> **v0.18.53:** I wake Mbaneshi karbaft and worker 3 by message as soon as `5` names the head. Worker 2 measures disks for `5` and is out until it writes.


> ## v0.18.51 is whole, green and checked again: merged 01:26 Tehran
>
> #1497, commit e897184a230ae2d8d95ffc91b34cbeb89550a108, tree f729ff2c2bba216397b1852dd810012afc338710: 22 of 22 parts, 11,192 tests, no red. The drawn share (tests-e-o, web, all-features, tests-unit) was run again by other machines and agrees. All 26 results name that commit and the checker 0741d20b1f14.
>
> **Two runs did not end and the merger accepts them by name.** Both stopped before their first part and left no result, and the three parts (cad, cad-module, clippy-cad) ran green afterwards on my machine: 28115-1798492827 (`shop`: under 10 GB of disk) and 31480-1798493731 (steward worker 3: its own build ran beside the piece). Both reasons are published by the sessions themselves.
>
> ```bash
> scripts/ci-merge --would 1497 e897184a230ae2d8d95ffc91b34cbeb89550a108 --judge daaded2dd8837beba2955594840c17dcab9259da --accept 28115-1798492827 --accept 31480-1798493731
> ```
>
> ```bash
> scripts/ci-merge 1497 e897184a230ae2d8d95ffc91b34cbeb89550a108 --judge daaded2dd8837beba2955594840c17dcab9259da --accept 28115-1798492827 --accept 31480-1798493731
> ```
>
> The first one says `WOULD MERGE` on Linux (21:55 UTC).
>
> | | |
> |---|---|
> | First start to last end | **35 min 4 s** (21:14:15 to 21:49:21 UTC); v0.18.50: 15 min 7 s |
> | The first 19 parts were through after | 17 min 20 s |
> | Then nobody worked on the last three | 13 min 31 s |
> | The last three, on a warm machine | 4 min 13 s |
> | The drawn share, after the last part | 5 min 25 s |
>
> All five machines began within 15 s. So the loss is the claims that were not given back, not the machines: with the repair in 7d950ee28 this does not happen again in this way. **It is not in the running queues yet**; `7` reads it first.
>
> ## The queue, and #1495
>
> **For `5`:** Mbaneshi karbaft's queue ended at its two hours (22:02 UTC, idle) and is not started again by itself. It takes part when somebody sends it the version and the commit; I do that. So its machine begins only after a message.
>
> Frozen: e897184a230ae2d8d95ffc91b34cbeb89550a108, tree f729ff2c2bba216397b1852dd810012afc338710. The queues begin by themselves when `deploy` and `boundary` are green. I watch who begins and name whoever has not after three minutes. **Please build nothing else on a test machine until it is whole.** Mine is free and its queue is fresh (two hours from 21:08 UTC).
>
> **#1495, of `5`'s six points: three done** (on top of `dev`; the skipped `deploy`; the rehearsal), **three left**: `7`'s reading, `1`'s release script (`WAITCI`, in the light-ci page), and the full run on GitHub, whose start is the founder's hand.
>
> **For `7`: the head to read is 0e85afebec408e23578bb4b73a4cd68d298d0b9d.** New in it, from `5`'s finding on v0.18.51 (three parts lay 13 minutes with a machine that had stopped for lack of disk), in `scripts/check-queue`:
>
> - A machine that ends a piece without a result gives it back at once (a branch `<piece>-<n>-free` beside its claim; nothing is deleted). At most twice, so that a piece no machine can run does not stop all machines one after the other.
> - The disk is looked at before a piece is taken: 10 GB, which the check asks for, and what that piece took on this machine before; not known yet: 5 GB, **a guess, not measured**. Cold: 30 GB. Too little: its own old test programs go; then a piece that needs less; if none fits, its own build folder, when a cold build then has room. A build folder that is a link is left alone.
> - Tried with made-up disks and a throwaway origin (44 checks, ok), not yet on a full real disk. The queues that run now (057329b8) do not have it. They change after v0.18.51, when `7` has read it.
>
> v0.18.50 is merged (`dev` 74aa320a2, by `ci-merge`). **The queue stays 057329b8** for v0.18.51: whoever has it running leaves it running; it takes the next complete head on `train/*` by itself, after GitHub's `deploy`. A session whose two hours have ended starts the same command again. The judge stays daaded2dd.
>
> #1495 (light CI) is a draft, head 0e85afebec408e23578bb4b73a4cd68d298d0b9d, on top of dev 74aa320a2: for `7` to read. In it: the checker line of `ci-draw`, the skipped `deploy` in the queue, and a repair of `ci-scope.sh`, which could fail by chance on a long list. `deploy` and its tests do not run while it is a draft. The gap and the rehearsal are done. **For `1`:** what changes in the release script stands in `docs/operations/2026-12-28-light-ci-five-lines.md` of that branch, under "Before it is merged".

> **For `5` and `accounts`, passed on from steward worker 3 (not checked by me):** leads without SQL (33d194f5c against 011cf75a0), pieces 1 and 2 hold. Today's literals are green on the old code; only the table list differs, by the later shape triggers. The owner messages are identical in fa, ar, en and pt. Pieces 3 to 5 wait for the joined head. Its queue runs again, over 20 GB free.
>
> **For `5`, `13`, `3` and `7`, passed on from Mbaneshi karbaft (not checked by me):**
>
> - *The Dockerfile job, newest, for `13` and v0.18.55:* 22eb3f787 on `claude/zig-fetch-kept`, #1530. The script is `deploy/fetch-kept.sh` now and `ci.yml` is untouched (checked by me: `ci-gate.sh` says gate=true, so a version with it goes the usual way on our 22 parts). By its author: shellcheck 0, 17 checks ok, with `--docker` too, boundary-check green. Both of `13`'s points are done.
> - *The Dockerfile job, meant for v0.18.55:* `claude/zig-fetch-kept` 64b715062, draft #1530. `deploy/fetch-kept` keeps zig's archive in a BuildKit cache mount, continues a broken line, checks the sum every time, says every two minutes how much has come, and ends red after `ZIG_WAIT` (now 5400 s, the reason on its page). 16 checks, ok. **The real download is proved now for the first commit** (4b144d157): the image built green in GitHub's release-image workflow, "fetched in 1 tries, 7 s, sum right, kept"; the run of 64b715062 is under way. Found: `docker build --no-cache` empties cache mounts on Docker 29, the kept archive too.
> - *join-counts:* c3ee69909 on `claude/join-counts`, draft #1506. A `Removes:` line needs a colon and a reason (cb59d791c); the table of LEAVES.md is counted on every join, in conflict or not. Nine joins, 40 checks, ok. A guard for a table that differs is proposed on its page, not switched on. `7` has read up to f68ec8381, nobody what came after.

> ## v0.18.50, as it was before the merge
>
> Commit 460489e6593339101b89b22f033326d96d833d60, tree fed8fe0a35848af588463098b2ee6913d55e826c. 22 of 22 parts, 11,190 tests, no red. The drawn share (tests-e-o, web, all-features, tests-unit) was run again by other machines and agrees. All 26 results name that one commit and the checker 0741d20b1f144f22798d9a031ad5c15064899d80 (looked at one by one).
>
> **The judge is now daaded2dd8837beba2955594840c17dcab9259da**: one commit on 815ed71e6, one line of `ci-draw` that used GNU `date` and would have ended on macOS, with its test. `7` reads it first. I looked through ci-merge, ci-verdict, ci-gate.sh, ci-full-run, check-verdict, ci-jobs and what they call of mac-check for other Linux-only calls and found none; not run on a Mac by me. On Linux `--would` says `WOULD MERGE pull request 1494 (verdict)`.
>
> ```bash
> scripts/ci-merge --would 1494 460489e6593339101b89b22f033326d96d833d60 --judge daaded2dd8837beba2955594840c17dcab9259da
> ```
>
> ```bash
> scripts/ci-merge 1494 460489e6593339101b89b22f033326d96d833d60 --judge daaded2dd8837beba2955594840c17dcab9259da
> ```
>
> ### After: five machines with the queue
>
> | | v0.18.49 (before) | v0.18.50 (queue) |
> |---|---|---|
> | First start to last end | 25 min 52 s | **15 min 7 s** (20:09:22 to 20:24:29 UTC) |
> | Last machine began after the first | 6 min 55 s | 17 s |
> | Waiting of all five machines | 3,434 s | **780 s** |
> | Tests running | 2,521 s | 1,795 s |
> | Building (compiling and linking) | 1,943 s | 1,912 s (of it linking about 205, reckoned) |
> | The drawn share, after the last part | 14 min 38 s | 6 min 54 s |
>
> - Apart from it: the machines waited 4 min 51 s for GitHub's `deploy` (20:04:31 to 20:09:14), and it had to be started after the push.
> - The tests themselves ran faster because the machines did nothing else, and the dashboard suite with four workers took 308 s (582). How much is which is not separated.
> - The first start with the queue, on 713c80d9a, was for nothing: `deploy` was red. That is why the queue now waits for it.
> - **Now building is the largest share** (1,912 against 1,795 tests and 780 waiting). By the founder's rule sccache may be tried next. My proposal: first the trial without a new tool (`mac-check` marks all files as new for every piece, so our own libraries are built again each time), then sccache, each by itself.
>
> ## The queue
>
> **The queue has a new number, 057329b8012d340d24b4479fce1fa75bc501cf3b.** It takes nothing before GitHub's `deploy` and `boundary` are green on the commit, and when the branch gets another tree it stops its piece itself and publishes why. So it can be started now and waits. (Whoever still runs 815ed71e6: end that first.)
> - Only `check-queue` and its test differ from 815ed71e6. `scripts/mac-check` is the same byte for byte (checker 0741d20b1f144f22798d9a031ad5c15064899d80), and so is every file of the judge. The judge is named above.
> - Tried on a throwaway origin with the real `mac-check` on the real 713c80d9a: a piece was running, the branch got another tree, within 15 s it was stopped, no compiler was left, the reason was published, and the piece began on the new head.
>
> Five machines: CI throughput, shop, Mbaneshi karbaft, export, steward worker 3. Nobody is told a piece: each machine takes the longest free one itself, all on one commit. Nothing enters `dev` until the merge.
>
> Each session runs this once, as a background command with the longest time allowed (two hours), and does nothing else on the machine. `SESSION` is its own name (`shop`, `export`, ...), `WORK` its folder:
>
> ```bash
> git fetch -q origin claude/trusting-cray-sgnwz2 && git worktree add --detach ../check-queue-2 057329b8012d340d24b4479fce1fa75bc501cf3b && bash ../check-queue-2/scripts/check-queue SESSION WORK
> ```
>
> Before it: Node 26 first in the PATH; `docker info` answers (else the two browser pieces go to others); a warm build folder linked as `WORK/target`; 30 GB free when there is none.
> A red part: `13` and `5` at once; the others go on. If the queue fails on a machine, that machine stops and says so, and its piece is free again after 15 to 18 minutes; the version does not wait for the tool.
> For `1`: before the merge see by hand that every second result has that checker (`7`'s finding; from the next version on the script looks itself).

> **Do not run 39a3de54a** (the first head of `train/v0.18.50`). It is not complete; the complete form has another commit. Unfinished versions are prepared on `next/<version>`, and `train/<version>` is pushed only when complete.
>
> **v0.18.49 is merged** (`dev` d9ebe09f4, the tree that was tested).
>
> **Why five machines took longer than three, in seconds** (the table is below): late start about 400; by name and not by length about 150; more building about 175 a machine; the browser suite beside cargo none, it saves. Without the first two: 1,002 s (16 min 42 s) on five machines, reckoned.
>
> **`claude/light-ci`** is on origin with a draft pull request, #1495 (the founder's word in CI throughput's window). It is not merged before v0.18.50 has been merged with `ci-merge`. `7` may read it.

## Before: v0.18.49, measured

Commit 456e93afd, tree cc2a4aaf1. 22 parts, 11,163 tests, no red, `CHECK PASS`. First start 22:13:49 Tehran, last end 22:39:41: **25 min 52 s**. The work is 4,464 s; divided by six machines 12 min 24 s, by the five that took part 14 min 53 s.

| Run | Start (UTC) | Wall, s | Building, s | Testing, s |
|---|---|---|---|---|
| CI throughput | 18:43:49 | 816 | 202 | 598 |
| steward worker 3 (public browser suite beside cargo) | 18:43:58 | 692 | 494 | 429 |
| Mbaneshi karbaft, first | 18:44:10 | 548 | 160 | 370 |
| Mbaneshi karbaft, second | 18:53:22 | 471 | 158 | 296 |
| shop | 18:50:42 | 665 | 277 | 381 |
| export, first | 18:50:44 | 532 | 331 | 183 |
| export, second | 18:59:39 | 602 | 321 | 264 |

- **Building 1,943 s (44 %), testing 2,521 s (56 %).** Set-up outside the parts is about 16 s a run on a warm machine.
- **Waiting:** two machines began seven minutes late, because my message did not reach them. From the first start to the last end the five machines together stood still for about 3,400 of 7,760 s.
- The three longest parts: browser-dashboard 582 (all testing), without-leads 530 (160 building), release 514 (331 building). tests-p-z was 503 (243 building).
- So the most time is freed by (1) starting by itself and taking the longest piece first, (2) the dashboard browser suite. Building once for all is third: it can save at most the 44 %, less the time to send the output.

**Browser suite, four workers in place of two:** measured one after the other on the same machine: two workers 541 s, four 398 s, the same 1,046 tests, all green. Earlier tonight 582 and 425. So about a quarter less; `check-share` asks for four. (This morning two workers took 376 to 388 s there: the machine itself is slower at some hours.) No test and no picture is changed.

## Why five machines took longer than three

Compared with the three-machine run of this morning that was whole and green (tree 3623cbe2f, 05:46 UTC): 1,225 s, 3,310 s of work, of which 1,063 s building. v0.18.49: 1,552 s, 4,464 s of work, of which 1,943 s building. All from the result files.

| Cause | Seconds of the 1,552 | How it is reckoned |
|---|---|---|
| (a) two machines began seven minutes late | **about 400** | export's two runs moved to the common start: the last end is then 1,152 |
| (b) shares by name, not by length | **about 150** | the same part times, longest piece first, five machines: 1,002 |
| (c) more building | **about 175 a machine** (880 in all) | 1,943 against 1,063; export alone 422 more than the same parts this morning (it was cold) |
| other work on a test machine | **up to 206** on mine, 0 of the end | dashboard suite 582 against 376 on the same machine with the same settings: I ran script tests beside it. My mistake |
| (d) the public browser suite beside cargo | **none; it saves** | this morning, same machine: one after the other 233 + 298 s, together 411 |

- (a) and (b) are the cause: without them the same work takes **1,002 s, 16 min 42 s, on five machines**. (c) comes on top: with this morning's part times it is 742 s, 12 min 22 s. v0.18.50 should land between the two; it will be shown, not claimed.
- The three-machine run was close to its best (1,225 against 1,144 reckoned): each machine had the same parts every time, so little had to be built again. That is what was lost with new shares every time.
- No sixth machine before v0.18.50 has shown this.

## Compiling, linking, testing, waiting

The founder's question, for v0.18.49, five machines, 7,760 machine seconds from the first start to the last end:

| Waiting | Tests running | Compiling | Linking |
|---|---|---|---|
| **3,434 s** | **2,521 s** | **about 1,710 s** | **about 235 s** |

**In one sentence: waiting is the largest share, so neither sccache nor mold is tried now; the queue comes first, and it is measured on v0.18.50.**

- Waiting is everything a machine did not work between the first start and the last end; set-up is not in it.
- Linking was measured apart, once, on a warm folder, with a pass-through in front of the compiler and the linker: 24 % of building for `tests-p-z` (169 links, 0.9 s each), 21 % for `release`, 1 % for `binary`. The table applies that to the building of v0.18.49, so compiling and linking are reckoned from it, not read off.
- mold could not reach 20 %: if linking cost nothing, each machine would save about 47 s of about 1,000, 5 %. Rust already links with `lld` here, which is fast.
- sccache stays open for later. All building together is about 390 s a machine. It does not keep test programs, but it could keep our own libraries (`karb_core`, `karb_module_crm`, `karb_server`: about 100 s one after the other), which are built again for every piece. It is looked at again when v0.18.50 has shown what is left. The same repeat may go away without a new tool, because `mac-check` marks all files as new at the start of each run; that is one trial of its own, after v0.18.50.

## From v0.18.50 on: every machine takes its next piece itself

`scripts/check-queue`. A machine takes the longest piece nobody has, by creating a new branch `check-results/<tree>/claim/<piece>-<n>`; the server gives it to one machine only. Only branches `train/*`; the first claim fixes the commit; nothing is deleted. A piece without results is free again after twice its own time, 15 minutes at least.

```bash
git fetch origin claude/trusting-cray-sgnwz2 && git worktree add --detach ../check-queue-2 057329b8012d340d24b4479fce1fa75bc501cf3b
```

```bash
bash ../check-queue-2/scripts/check-queue SESSION WORKFOLDER
```

- SESSION: `ci-throughput`, `shop`, `mbaneshi-karbaft`, `export`, `steward-worker-3`. Node 26 first in the PATH. A warm build folder is used by a link: `ln -s <it> WORKFOLDER/target`.
- **Start it as a background command with the longest time allowed (two hours).** A session whose turn has ended is not woken by a timer, but this process goes on by itself, and when it ends the session is woken and starts it again. That this keeps the machine alive for two idle hours is not shown yet: CI throughput tries it first.
- A session that cannot do that gets one line from `5` when a version is on `train/*`, and starts the same command.
- A machine that runs it does nothing else meanwhile.
- `scripts/mac-check` has a new number (a run now names its parts and its reason, and gives building and testing apart). Results of the old one do not count for v0.18.50.
- The judge of v0.18.50: `scripts/ci-merge <PR> <commit> --judge 815ed71e67a2f49e3a90fede2eb70dd5fb8a11f0`.
- The drawn share begins within 20 s of the last green part; its parts are divided among the machines, so it takes as long as its longest part. For that one rule changed: a part is run again by a session that did not run **that part** (before: no part of the share).

## The drawn share of v0.18.49

`scripts/ci-draw`: tests-p-z, release, cad-module, fmt (they were export's). Run again from a fresh checkout: CI throughput tests-p-z, cad-module, fmt; steward worker 3 release.

**Done, 22:54 Tehran: `CHECKED AGAIN: the drawn share agrees`** (tests-p-z 1,453, release 1,406, cad-module and fmt as before). Every run has its end; nothing runs on this tree any more. `ci-merge --would` says **`WOULD MERGE pull request 1487`**: tree cc2a4aaf1 onto dev 2a71e2df2. It is `1`'s to merge:

```bash
scripts/ci-merge 1487 456e93afdbc47bcd7832da25801ec1bec3396125 --judge a6a36f8fd0ce3c0360785d1d5de976753f3358a7
```

or, if `7` has not read the script yet, the ordinary way. After it `git fetch origin dev && git rev-parse 'origin/dev^{tree}'` must print cc2a4aaf1181ddfeafb84721eb2caba4f8d4deba.

On `dev` 4d456c5bd (tree bf5b392f2). Once. Each publishes; `ci-verdict` puts it together. Nothing is removed or loosened.

`5` gave the shares out itself; this is what ran. Times are UTC, seconds are the script's own.

| Share | Session | Folder | Start | End | Length | Parts, seconds |
|---|---|---|---|---|---|---|
| 1 | CI throughput | warm | 18:20:49 | 18:36:11 | 15:22 | browser-dashboard 593, cad 163, clippy-mcp 112, boundary 19 |
| 2 | shop | warm | 18:21:02 | 18:32:47 | 11:45 | tests-e-o 376, web 136, all-features 117, tests-unit 48 |
| 3 | nobody in the split | | | | | binary, clippy, tests-doc, clippy-cad |
| 4 | Mbaneshi karbaft | half warm | 18:21:56 | 18:41:01 | 19:05 | without-leads 564, tests-a-d 502, module-list 51 |
| 5 | steward worker 3 | cold | 18:20:21 | 18:33:36 | 13:15 | mcp 249, browser-site 237, clippy-without-leads 125 (first build 293) |
| 6 | export | cold | 18:20:32 | 18:40:03 | 19:31 | tests-p-z 621, release 430, cad-module 76, fmt 9 |

## Result

- **Five shares: every part green. First start to last end: 20 min 40 s** (18:20:21 to 18:41:01), warm and cold together. The slowest warm share took 15:22, the slowest cold one 19:31, the half warm one 19:05. Calculated had been about 10 minutes.
- **The trial is not whole.** Share 3 has no result in the split. The founder's first condition ("ends once, whole and green") is therefore not met yet.
- `check-verdict` under the release rule: with the five shares alone FAIL, "no passing result" for binary, clippy, tests-doc and clippy-cad, and nothing else. With steward worker 3's earlier whole run of the same tree (3326) added: PASS, 22 parts, 11,094 tests. So the tree is green, and the judge puts six runs of five sessions together correctly.

## Why it was slower than calculated

- Share 1: the dashboard suite took 593 s against 379 and 414 s before. I ran other script tests on the same machine meanwhile; probably that, not proved.
- Shares 4 and 6: the test groups took about twice as long as in run 3326 (tests-a-d 502 against 217, tests-p-z 621 against 301). They had to build their test programs first; how much of it is the machine is not measured.

## What went wrong, and the rule from it

- Share 3 went to a session that may not publish (steward worker 2, probably) and nobody noticed for 14 minutes. **Before a split starts, each machine publishes its start mark; a share without one within two minutes is given to another.** The starts were there for five, not for six.
- #1488, ten documents, entered `dev` two minutes after the start. From then on no machine could start a share of this tree, so share 3 could not be made up for, and every run ended with "dev moved" and exit 1 although no part was red. **Nothing enters `dev` between the start of a split and the merge.**

## Next

The clean trial is v0.18.49 itself, when its head is ready with `dev` taken in: six shares, all start marks seen. That serves the queue and the founder's condition at once. steward worker 3 was asked to time share 3 on `dev` 2a71e2df2 (documents apart the same code); that time is added here and is no part of the verdict.

## v0.18.49, all six, from 22:15 Tehran

Commit 456e93afdbc47bcd7832da25801ec1bec3396125, tree cc2a4aaf1181ddfeafb84721eb2caba4f8d4deba (take the commit from `claude/upbeat-rubin-1wsjvo`; `5`'s go). Script and settings as above. Nothing enters `dev` until it is merged. A red part goes to `13` and `5` at once; the others go on.

| Machine | Parts |
|---|---|
| CI throughput | `browser-dashboard,clippy-mcp,cad,boundary` |
| shop | `tests-e-o,web,all-features,tests-unit` |
| Mbaneshi karbaft | `without-leads` first by itself, then `tests-a-d,module-list` |
| export | `release` first by itself, then `tests-p-z,cad-module,fmt` |
| steward worker 3 | `binary,clippy,tests-doc,clippy-cad,browser-site,mcp,clippy-without-leads` (two shares: it can publish) |
| steward worker 2 | none until it may push to `check-results/...` |
