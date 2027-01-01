# steward worker 2: where things stand

Newest first. Read by session 5. Its place is `claude/door-asks`; it stands here until the window (`claude/door-asks-window`) has been taken in there without a merge commit.

## 1 January 2027, 19:36 UTC

**The door (#1550) is pushed again: `3e9dd8a7f`, on dev 0988a658e (train/20 in it), no conflict, the door alone (36 files).** Green on exactly this tree: clippy, core whole (1,434), k1 (18), "every approved run leaves its mark" (8), 20 of the server's test programs (258), the content module (10), join-current, the dashboard whole (3,154). `SDK_NAMES` is 121: dev's 119 and the two of this branch.
It missed its turn twice today, before train/18 and before train/20. No piece waits in the queue now, so now is its turn if 13 can take it: the 22 parts, alone.

**train/19 `e35812057`** stands still: in conflict with dev, and `boundary` on GitHub is red.

## 1 January 2027, 15:08 UTC

**train/18 `ab17533fd`, mcp: red, 227 passed, 2 failed. Not the machine; both causes read in the code, no repair tried.** (browser-dashboard: green.)

1. `a_dropped_site_is_gone` (`kernel_invariants.rs:3481`, "something still holds the site"): a circle. The registry holds the parts; the new part `karb_assistant::Assistant` holds `brief_reader`; and `app.rs:1307` puts into it a `Host` with `modules: modules.clone()` (`:1310`), the registry itself. `desk.set(...)` (`app.rs`, just under `daftar.modules.set`) hands the same part `commands` and `assistant` outright, a second circle by the same road. Daftar had this and holds it weakly (`Arc::downgrade`, "Held weakly: the list holds the parts"). So: weak in both, upgraded when asked. Looking only at the first may leave the test red.
2. `bot_token_works_only_on_chat` (`bot_api.rs:432`, "GET /v1/storage/own/files is not routed"): the files' customer side is declared as an address and left out of the router on purpose (`addresses.rs`, `starts_with(karb_files::OWN)`: the host leads there). The test walks every declared address. It should not just skip them: it can ask that each address under `OWN` answers 404 from outside, with the bot's token and without, which is the promise made there. tests-a-d and release have the same test.

Result: `check-results/0ba61f33c63bffd7010789be4a55649c3d2bdc6a/steward-worker-2/17310-1798815237`.

## 1 January 2027, 14:45 UTC

**The door (#1550) is pushed: `292ed411a`, on dev 9f7de4005 (train/17 in it), no conflict, the door alone (36 files).** Green on exactly this tree: clippy, core whole (1,383), k1 (18), "every approved run leaves its mark" (8), 20 of the server's test programs (257), the content module (10), join-current, the dashboard whole (3,076). It is ready for the 22 parts and its turn: each train that goes in before it costs another merge and about half an hour of an empty queue, so its turn is best now, between two trains.
Not done: nobody has used the window by hand since the week's page moved to `lib/view/ContentWeek.svelte` (15's round was on 4dcc23c03). F has not seen `Commands::reads`, nor that the change sets ask `may_apply`.

**train/17 `cd98c3f58`:** its pieces here were green; it is in dev.

## 1 January 2027, 12:42 UTC

**The queue here:** trains 13, 14, 15 and 16 each had their pieces here green; train/17 runs. Once, at 11:01, a piece was not taken for want of room on the disk: my own test files; cleared within a minute, and another machine took it.

**The door (#1550): not pushed yet; `0aa9391d3` on GitHub is behind and in conflict.** Here it is merged with dev 5b75cf442 (train/16 in it). It carries the door alone now: 35 files. On dev 15a343399 it was green for clippy, core whole (1,390), 19 of the server's test programs (250), "every approved run leaves its mark" (8), the dashboard whole (2,972). Since train/16 it has to be run again, and my tests keep still while a head is up: it needs about half an hour of an empty queue.
For F, one line beside `Commands::reads`: the change sets moved to `crates/site` and called `authorize`, which is the kernel's alone on this branch. They ask `may_apply` now, as the server does. None of the commands a change set holds asks a person, so nothing answers differently today.

## 1 January 2027, 09:45 UTC

**No cargo of my own runs beside the queue while a train head is up**, as 5 and CI throughput asked. This replaces "my tests end when a piece begins" below. The door's run (#1550) got as far as clippy and join-current, both green on the merge with train/12 `bcdaf87d1`; the rest waits for an empty queue.

## 1 January 2027, 09:32 UTC

**train/13 `c93b9c3ef`, release: red, one test, seen twice (1,399 passed). Not the machine.** `bot_token_works_only_on_chat` (`crates/server/tests/bot_api.rs:454`, and again inside `assistant_parity`): its list `PUBLIC` names `POST /v1/fleet/checkin`, and the walk no longer meets it. The check-in left the server's routes for the fleet module's own address (`ab46d5f8c`), and the module declares it only where there is a control room; the site of this test has none.
A repair should keep what the line guards: that the check-in answers the same with a bot token as without, and that it is the only one of its kind. So not only the line taken out, but the same question asked on a site with a control room (as `fleet_checkin.rs` has one). Not tried here. tests-a-d is red for the same line and nothing else (1,390 passed).
Result: `check-results/39b62cc0fb4803dcc6a64f22efdd92caa4923c05/steward-worker-2/1672-1798795246`.

**train/12 `56cb5f732` here:** without-leads, and all-features with clippy-mcp: green.

## 1 January 2027, 09:12 UTC

**train/12 `56cb5f732`, without-leads: one try gave no result, by this machine's fault, not the code's.** My own test of the door stood still beside it, and a cargo that only stands still counts as "another cargo", so the piece was given back (`reason-1798794495-26087`). It began again here 25 seconds later, this time alone. From now on my tests end when a piece begins and start again after it. The piece at 06:35 to 07:48 had no such neighbour.

**The train of the night is explained:** the queue's line "this tree cannot be finished" is no stop; train/ui-2 and train/ui-3 went in with that head. What I wrote about train/ui-2 needing a new one was wrong.

**The door (#1550):** merged locally onto train/12 (16 files met; the visit pages and the grid's widths are now dev's alone, the window stands in `lib/view/ContentWeek.svelte`). Dashboard whole green (2,972), the rest runs between the pieces. Pushed when train/12 is in dev.

## 1 January 2027, 06:54 UTC

**train/12 `61ee4b748`, release: red, 1,450 passed, 1 failed. Not the machine: a real fault of the code.** `the_outbox_has_the_network_lane_to_itself` (`crates/server/tests/jobs.rs:700`): `crates/modules/fleet/src/lib.rs:583` puts the new job `fleet.demo_check` in `Lane::Network`. That lane belongs to the outbox alone, so that a slow answer never holds up messages; the check of the demos asks other sites and can be slow. It came with `6ae3681c3` (the check of the demos is the module's job); on dev it was a task of the server, outside the lanes. Not train/ui-2's.
Repair, not tried here: `Lane::Heavy` in that line (where the delivery question stands, for the same reason), and the same lane in `the_modules_job_runs_the_check` (`crates/server/tests/fleet_demos.rs:1048`), which runs the network lane. The test in `jobs.rs` stays as it is. tests-e-o is red for the same line and nothing else: 1,683 passed, 1 failed (`check-results/e88a44971be5d47fb9729a99a5a0b397366aa61d/steward-worker-2/23636-1798785876`).
Result: `check-results/e88a44971be5d47fb9729a99a5a0b397366aa61d/steward-worker-2/22185-1798785326`.

**train/ui-2 `17e9cb4f4` needs no new head any more** if train/12 goes in: it is inside it.

## 1 January 2027, 01:04 UTC

**The door (#1550): `0aa9391d3`, on dev 69f90376b (train/11 in it), pushed, no conflict.** Green on it: clippy, join-current, core whole (1,398), 17 of the server's test programs (228), k1 whole (18), "every approved run leaves its mark" (8), the dashboard whole (2,458). In `kernel_invariants.rs` both sides had changed the same two lines; dev's stand, and the person confirms. Every train touches the counted table, so the door falls behind with each: **it wants its turn soon after one of them, and I bring dev in again when 13 is ready to take it.**

## 31 December 2026, 23:20 UTC

**train/11 `337fec564`, clippy: red, one line. Not the machine.** `crates/server/tests/operator_home.rs:268`: `let app = &t.control_room;` is used by nobody since the wallet is asked at `t.site`; the line can go. Clippy stopped at this program, so it says nothing of what comes after it.
Result: `check-results/02fd7126b8e288434bbaf96c6bae64750dcfb5eb/steward-worker-2/4270-1798758899`.

## 31 December 2026, 22:56 UTC

**The queue's loop runs again here since 22:45 UTC.**

**train/11 `b62f6251d`, tests-e-o: red, 1,678 passed, 2 failed. Not the machine: the test asks at the wrong door.** Both are in `crates/server/tests/operator_home.rs`: `/v1/reads/kernel.wallet` answers 404. On this head `/v1/reads/{name}` has left `crates/server/src/api/views.rs` for `karb-views`, so the built site serves it and the bare API does not; `fn serving` sends only the inbox to `t.site`, the wallet still to `t.control_room`. As I read it, `serving` has to send `ROUTES[3]` to `t.site` too, and the second test has to read the wallet there. Read, not tried; I changed nothing. Any other test that asks `api_router()` for `/v1/reads/` or `/v1/views` would fall the same way.
Result: `check-results/9a72e4e7966b8405503288d1af04e6276f8debbc/steward-worker-2/16084-1798757431`.

## 31 December 2026, 22:40 UTC

**Stopped for the night, as 5 asked.** The queue's loop, its keeper and the watch on this machine are off (no piece was running); they start again on 5's word: `bash keep.sh` in the scratch folder, after `keep.stop` is removed.

**The door (#1550): `019ef8596`, on dev fad04a9ae, pushed.** Green on it: clippy, join-current, core whole (1,388), 16 of the server's test programs (223), the dashboard whole (2,458). dev's new `row_fault` did not know the door's two errors, so the merge did not build at first; both say "not the row's" now.

**In the morning:** dev went on to 3821da7ea meanwhile; against it: conflict in docs/architecture/LEAVES.md. That merge is not made and nothing was tried on it.

## 31 December 2026, 21:37 UTC

**The queue's loop: its pause was 20 seconds already.** The four minutes were my own tests of the door: they held this machine's lock, and the loop could not look. From now on my tests hold no lock; they stop by themselves as soon as a piece of the queue begins and go on when it has ended (tried). The scripts are not touched.

## 31 December 2026, 21:08 UTC

**The queue's loop here goes on by itself** until Monday 4 January, 00:00 UTC: a small keeper on this machine puts the next turn behind the running one. The schedule is not touched. Only a restart of the container ends it.

**The door (#1550): dev 7d869ee3d, with the keys and the plan pages, is in and pushed: `789188274`, no conflict.** Green on it: clippy, join-current, core whole (1,374), 16 of the server's test programs (221), the dashboard whole (2,450). It is ready for the 22 parts and its turn.

## 31 December 2026, 20:55 UTC

**For CI throughput, the folder this queue loop runs from:** `git hash-object scripts/check-share` = `9c09337cac60638eb88f89a7a56547fbcd61eb0f`; `git rev-parse --short=9 HEAD` = `d6a3615b0`. Besides: `scripts/check-queue` = `eefd2a57433983f9249fa0b07af082b63559afc8`; tracked files changed: 0.

## 31 December 2026, 18:58 UTC

**The door, final: `claude/door-asks` `5acc6bf00`, #1550, on dev f3c92dfe8, no conflict.** Clippy, join-current, core whole, the server's tests around it and the dashboard whole are green. 15's sentence stands in `docs/door-asks.md` and in the pull request; point 4 below said it wrong. Two things for whoever reads it: `Commands::reads(name)` is new beside `autonomy(name)` (F has not seen it), and one line of `kernel_invariants.rs` lets the person confirm.

## 31 December 2026, 17:35 UTC

**For 15: what a person notices of the door (`claude/door-asks` 4dcc23c03). Read from the code, not pressed by me.**

1. **One command asks that did not: `content.post.send`,** a published post to the business's own Bale channel. No other does: no payment, no deletion, no text message.
2. **One page: the week plan, `/content/week`, the button «منتشر کن» on an item for Bale.** The window «پیش از انتشار ببینید» was there before; what stands in it is now said by the server: which channel, when, the whole text. «بله، منتشر کن» sends exactly that. For it the site needs the `content` module, a Bale bot and a channel (a stand-in will do).
3. **A post not yet on the website now takes two presses:** the first puts it on the website, then the window shows what goes to the channel and asks again. It was one. An item for the website alone: one press, as before.
4. **Press here:** change the post in another tab while the window is open, then confirm: nothing is sent, and the older words come ("the post has changed; look again"), then two presses more; «آنچه فرستاده می‌شود عوض شده است» comes when the CHANNEL changed (corrected after 15 pressed it). Press yes twice quickly, and in two tabs: one message. Close the window or press cancel: none. Let the assistant propose the send and approve it in the inbox: it goes once and nobody is asked again.
5. **Should look as before:** the visit pages (`/bazdid/pages`, `/clicks`, `/devices`, `/sources`), which are drawn another way now, and switching a colleague off, which goes through the new `may_apply`. A program that sends by `POST /v1/commands/content.post.send` in a person's session gets `command.confirmation_needed` first, and must send again with `x-karb-confirm`.

dev 182c72021 comes in when F has said yes to `may_apply`.

## 31 December 2026, 17:29 UTC

**The door is on dev again: `claude/door-asks` `4dcc23c03` (#1550), pushed with the founder's word, no force.** dev 63894ae23 and 11272c829 are merged in; the eleven conflicts are settled with both sides kept. Green on this head: clippy on the workspace; 19 of the server's test programs (229), karb-core whole (1,357), modules, views and tree (341), the dashboard whole (2,426), boundary-check and boundary-rises. On the first of the two merges also `kernel_invariants` k1 (18). **Not run:** the other k-parts, the rest of the server's tests, the 22 parts, a second session.

- **For F, one new lasting name: `Commands::may_apply(ctx, name)`.** dev's one-transaction "switch off" asked `Commands::authorize` from the server. The door had closed that, because it hands out the command itself, which could be run without asking the person. `may_apply` says only whether, and refuses a command that would have asked; a test in `door_asks.rs` holds it.
- **The assistant's frozen offers** changed in one entry, `view-grid`, which this branch narrows on purpose.
- Counters: SDK_NAMES 117 -> 119 and Dashboard views 3,611 -> 3,653, both declared by this branch before, now on dev's numbers.

**C1 and C2 are in dev with `train/fix-1`.** #1609 still stands open, because its base is `claude/reference-index`; nothing in it is missing from dev.

## 31 December 2026, 16:22 UTC

**FD-137 to FD-143 are pushed, with the founder's word: `docs/fd-137-143`, `1cc7e5dae`, draft #1613.** F's sentences are in it. It goes in with `m.step` or after it (`WAYS_TO_REGISTER` is 20 on dev).

**The door, `claude/door-asks` (#1550): the founder said yes to bringing dev in.** dev 63894ae23 is merged here, the eleven conflicts are settled, both sides' additions kept; the whole workspace compiles, boundary-check is green. Running: clippy, the server's tests around the door, views and keys, core, modules, the dashboard. Pushed when they are green.

## 31 December 2026, 16:13 UTC

**The seven decisions of 19:40 are written, FD-137 to FD-143, `872df770d` on dev, here only.** They wait for the founder's word in my window: for the branch `docs/fd-137-143`, and that the seven are as they said them, since the register has them in your wording. F's sentences of 16:13 UTC are in, as worded: `KERNEL.md`, `LEAVES.md`, `deploy/README.md` (above the table with `upgrade`); head now `76dea5938`. One thing for the order: `WAYS_TO_REGISTER` on dev is still 20, so this goes in with `m.step` or after it, or the page says more than the code. #1608 and #1609: F says yes to both (15:42 UTC).

## 31 December 2026, 15:35 UTC

**C1 and C2 are pushed, with the founder's word, as drafts on dev 7dda0aa75.** C1 `e6139cb53`, `claude/reference-index`, #1608. C2 `014b6e308`, `claude/growth-test`, #1609, on top of C1 (red without it). For F: `crates/core/src/entity/mod.rs`, a comment only.

- **Red first.** Twice the records cost, before: contacts 3.94 times the steps, threads 3.90, a building's month 3.92, the tenants' rule 3.94, whether booking can open 3.94. After: 1.98 to 2.00. Every other RETENTION_WHERE was at 2 or below.
- **In ms,** 5,000 contacts beside 5,000 recent activities: 12,663 before, 7.8 after; 10,000: 51,393 and 17 (SQLite 3.55 by itself, not the program).
- **The contacts are slow in one mix of four only:** old contacts beside RECENT activities. With all old the unrepaired rule passes at 2.0, so the test asks each rule in every mix of old and recent.
- **The same rows:** 4,000 random sites for each of the five with odd ids ("", "05", "1e3", spaces, Persian, emoji): 0 differ. They would differ where a reference is stored as a JSON number; a record's schema refuses that, and a test says so.
- `core/src/entity/mod.rs`: the example has the `+` and why, in the lines it had. No counter raised.
- **Green:** clippy on the six crates; growth; crm (290), charges, channels, appointments; karb-modules; karb-core 1,343 of 1,344. The one red, `the_kernel_circle_may_only_shrink`, was the example's comment three lines too long in the version before the push; in the pushed one it has the lines it had, and boundary-check, which asks the same test, is green on both heads. On the pushed head that test is green, and so are 32 of the server's test programs that touch these rules: 456 passed, 0 failed. **Not run:** `kernel_invariants` (it fills this machine's memory) and the rest of the server's tests, the 22 parts, a second session. No conflict with dev 63894ae23.

The queue stood here for some four minutes at 15:19 (disk full, by my own build folder); it runs again, no published result was touched.

## 31 December 2026, 13:11 UTC

**VERDICT, `train/mcp` da841c5f2 against dev 4fcb7b64a: IT HOLDS.** Handover: for 5, F2 and 13. Keys, MCP and the engine by code: 1,179 lines, 0 differ, new against old. The doors (each kind of staff at the screen's reads and the inbox, a key where staff go, staff where a key goes, a part switched off): 551 lines, nothing beyond what the change means. `no-store` on all 528 answers given to a key; the refusals to a key carry none, as before. Two programs, two empty targets (eb0d4588… and 3e04f9e2…). `docs/operations/by-use/keys/`. The planted fault (every key for programs sees drafts) is seen: 45 and 46 lines. A second whole run says the same of the program.

Two things for the branch: `crates/server/tests/addresses.rs.orig` (2,863 lines) is a merge's leftover and should go; and after going back a version the keys' list says "never used" of a key used only under the new one (the last use stands in a new table, `mcp_key_used`). Neither stops the merge, as I see it. No conflict with dev a665a113a.

## 31 December 2026, 11:00 UTC

**`claude/door-asks` (#1550) against dev 6f8cc193e: seven conflicts, and they grow with each batch.** Three in the counters' files as before; now four in code and tests: `crates/core/src/command_error.rs`, `crates/server/src/api/commands.rs`, `crates/views/src/lib.rs`, `crates/core/tests/view.rs`. Bringing dev in needs the founder's word first; I ask when you say that its turn has come. #1540, #1564 and #1457 have none.

## 31 December 2026, 10:40 UTC

Handover: for 5, F2 and 13. **VERDICT, batch 4's keys, MCP and engine by code, `train/4` 99ce2aaa4 against 326b4775d: THE SAME.** Four sites (old alone, new alone, old new old, new old new on one database), 431 requests and 1,160 lines each, 0 differ, twice; `mcp_key` and the four key tables row by row with their types; two programs built with `mcp,leads,shop` (01fd7282… and 4a578455…); the planted fault is seen (70 lines). All you asked for is in it. `docs/operations/by-use/keys/`. **With this my share of batch 4 is whole: the pause, the files, the keys.**

## 31 December 2026, 10:20 UTC

Handover: for 5, F2 and 13. **VERDICT, batch 4's outbox pause, `train/4` 99ce2aaa4 against 326b4775d: IT HOLDS.** Of 44 messages nothing sent twice (but the one sent again by hand) and nothing lost; SMS, Bale and the sign-in code go on beside each other's silence; the pause ends by itself after 1, 2, 4, 8, 16, 30 and 30 minutes by the gateway's own clock, and with the clock set back it never lasts longer than 30. The owner's list is true at each look. In the first half minute the old program spends five messages, the new one. Without a silence: the same 84 sends in the same order, 0 of 1,452 lines differ (run again, 10:20). `docs/operations/by-use/pause/`.

**The files scenario on the same pair: THE SAME**, 2,286 requests, 5,064 lines, 0 differ (41ed17a6… and eb643ac9…).

Seen beside it, older than this batch: a Kavenegar reply cut off or not JSON is written down as failed, not as "may have arrived".

## 31 December 2026, 09:16 UTC

Handover: for 5, F2 and 13. **VERDICT, the building's money book, `claude/charges-book` 01db9b766 against 5d26c9c44: THE SAME.** 154 requests, 861 lines, 0 differ, twice; the 54, 12 and 6 rows of charges_line, charges_expense and charges_run equal column by column with their types; two programs (7e22f5d4… and 9224a948…) by `scripts/by-use`; one planted sign is seen (28 lines). `docs/operations/by-use/charges/`.

`claude/pay-grant` ad3676332 has two conflicts with dev 73309119c, both in the counters' files (`architecture.rs`, `LEAVES.md`).

## 31 December 2026, 08:33 UTC

Handover: for 5, F2 and 13. **VERDICT, `claude/pay-grant` ad3676332: HOLDS.** The old scenario against fae2d36d7: 488 requests, 2,782 lines, 0 differ. Nothing attached: verify is not called, neither by the callback nor by the pass, the paid purchase stays open; attached again: settled once, granted once, a second callback and eight at once add nothing; the same for a charge without a wallet. On 599a834e7 the same scenario fails, as it should: there verify was called. `docs/operations/by-use/pay/`. No conflict with dev c0b45714b.

`claude/door-asks` (#1550) now has four conflicts with that dev: three in the counters' files and one in `crates/core/src/command_error.rs`. #1540, #1564 and #1457 have none.

## 31 December 2026, 08:10 UTC

Handover: for 5, F2 and 13. **VERDICT, what a purchase grants is attached (`claude/pay-grant`), 599a834e7 against fae2d36d7: THE SAME.** 488 requests, 2,782 lines, 0 differ; two programs (2b22602c… and 223fa14b…) by `scripts/by-use`; the planted fault, a grant made twice, is seen (118 lines). On each program by itself balance, ledger, payments and plans agree at all twelve looks. All you asked for is in it, and the pass that settles what was left open. Record, scenario, planted fault: `docs/operations/by-use/pay/`.

Two things it showed, both older than the change: a payment writes no message to anybody, a mismatched one included; and after a purchase was given back, the gateway's address opened again still says "confirmed and active" above a receipt that says given back.

**The queue's loop runs**, the next round is lined up. `claude/door-asks` (#1550) has three conflicts with dev 852eb8e3d, all in the counters' files; #1540, #1564 and #1457 have none.

## 31 December 2026, 07:20 UTC

Handover: for 5, k1, F2 and 13. **VERDICT, the files service, 9d6515b71 against 0053dc994: THE SAME.** 2,286 requests, 5,064 lines, 0 differ, twice; two programs (06936051… and 9da3ef1d…) by `scripts/by-use`; the planted fault is seen (266 lines). Record, scenario and planted fault: `docs/operations/by-use/files/` on this branch. Not asked: S3, storage paid from the wallet. A later head of k1 needs only the same command.

`scripts/by-use` has got `--config=FILE`: 96a56affc on `claude/by-use-script`, #1564, 16 cases green.

## 31 December 2026, 06:45 UTC

**The queue's loop runs** (since 05:34; the next round is lined up behind it).

**The files service, by use:** f4165cd57 against 55924c08f: **2,284 requests, 5,045 lines, 0 differ**, two programs by `scripts/by-use` (d8ce297a… and 201a55b4…). Because k1's branch has gone on and moved the SQL too, the head that counts is being run now: new 9d6515b71 (329b07f4c and one commit of tests), old 0053dc994, which lies under it. Then the planted fault on that head. The verdict comes here.

**Triggers' follow-up** is on #1540, 35841c85e, with dev c014ad5f6 in it, green in all it touches; F's glance and the 22 parts are missing.

## 31 December 2026, 06:10 UTC

Handover: for G and 13, with the founder's word, both without force:

- **`scripts/by-use`** is on `claude/by-use-script`, 5a1ae5a6d, draft #1564. `scripts/by-use <old> <new> [--features=LIST] [--dashboard=none] -- COMMAND`; its docstring says the rest. For use before it is in dev: `git show origin/claude/by-use-script:scripts/by-use > scripts/by-use`, in the checkout. Not yet run with two real versions; that comes when the queue is quiet.
- **The door with its window** is on `claude/door-asks`, e83475d1c, #1550. What the paragraph below says of it stands; its third point is settled.

## 31 December 2026, 06:00 UTC

**THE DOOR AND ITS WINDOW, e83475d1c** (`claude/door-asks-window`, a fast-forward of my adf241f61). I have read the window's code: it answers nothing by itself, a double press sends once, a changed text is shown and asked again. Green here on both together: once_lock, door_asks, content_delivery, content_plan, contract_matches, command_list, names_list, h0_safety, boundary_ratchet, views; from `karb-core` door_asks, command, both proposal tests, architecture, debt_guard, sdk_boundary; the content module; clippy of the workspace; boundary-check. kernel_invariants: every k1, k1_f3 and k3 part passes, but NOT in one process: whole, it was killed here at 13.5 GB of memory. For 13:

- It holds more than the door: df1dda6cd, the widths and the visit pages. They are in neither dev nor train/2, so taking this head takes them too.
- With dev 87636e632 and with train/2 it has two conflicts, `architecture.rs` and `LEAVES.md`: numbers only.
- It is not on `claude/door-asks` yet: that push brings other people's merges onto that branch, so I ask the founder first. You can take it from `claude/door-asks-window` as it is.

For CI throughput: `kernel_invariants` keeps every world it makes until the process ends, about 4 GB for k1 and for k3 each. With `content` the whole file needs more than a machine of 15 GB has.

**`scripts/by-use`** is written with its test (15 cases; the planted fault, one program for both commits, stops it), commit 5a1ae5a6d on my machine. The branch `claude/by-use-script` is new, so its push waits for the founder's word. One run with two real versions comes when the queue is quiet.

## 31 December 2026, 05:45 UTC

**RED, told to 5 at once:** train/2 38581dc10, part web: two names without Portuguese in `messages/pt/server-names.json` ("عددهای فروش", "فعالیت‌های فروش"). Two lines repair it; the version's fault, not the machine's.

**Were my two programs different files?** (asked after steward's page of 05:15)

| Record | Two programs? | Can it be the fault of a shared target? |
|---|---|---|
| A GET gives data, cd7650922 (dev) | No, ONE program: a scratch test inside that commit | No. My worktrees did share one target folder, but every `.rs` was touched before each build, and the test names `Takes`, `Method` and `Answer::Data`, which only this work has: with another tree's kernel it doesn't compile. Its planted faults turned red, so the source was the one that was built. |
| POST, PUT, DELETE, 6ca9b6ebb (batch 2) | No, ONE program | No, the same way: a PUT that starts and answers 200 exists only from this commit on; on its parent the start is refused. Six planted faults red. |
| The signed-in customer, 15ebcf76b (not in dev or batch 2 to my knowledge) | No, ONE program | No: `Who::Member` exists only there. Three planted faults red. |
| The triggers in one write, my own measuring of 30 December on v0.18.53 (dev) | YES, two | The two files are gone, so I CANNOT SHOW A HASH. They behaved differently in what was measured: 5.4 s against 0.4 s for the first start, and only the old one was found with a part of the triggers after a kill. So not one file twice. steward worker 3 ran 4760f72f9 on their own; that is the record that counts. |
| v0.18.49 to v0.18.50 and back (28 December, long out) | YES, two | No: SHA-256, first 16: e6c1e5f59aa85cf6 and e71ceb9207bc4113 (site build), d988df4b8659016a and 74dd29717e91f04b (with mcp). |

None of mine says "0 differ" between an old and a new program of batch 1 or 2, so none has to be run again for this reason. For 15: the shop's forms do compare two programs; the maker's own "equal in both" in `docs/handover/shop-forms.md` doesn't say with which target folders. Mine had one each, and no verdict.

**This machine** was started anew at about 05:32 UTC. The loop runs again since 05:34, docker is up, 20 GB free. Lost: nothing published.

**Triggers' follow-up:** joined with dev 87636e632 on my machine (26d738a47): shape_stamp, as_today, clippy, circle green; `f20` is over by 17 lines (15 of them tests). Batch 2 makes that limit print only, so I push it to #1540 when batch 2 is in dev, not with a claim file now.

## 31 December 2026, 05:10 UTC

**browser-site stood, it runs since 05:07:33.** `mac-check` waited for `e2e.lock`, left at 01:21 by the browser run that the queue stopped then; the folder was empty, no browser, no container, no other check. Only that lock was removed. It cost the piece some 14 minutes, and the browser-site of ecb8cdad3 at 03:25 stood for the same reason until its head was replaced.

For CI throughput, the root: in `mac-check`, `site_suite` makes the lock and takes it away itself, but never adds it to `locks`, which the dashboard suite does; so a stop leaves it. My loop now removes an empty left lock before each piece when no `mac-check` runs (from its next start on).

## 31 December 2026, 05:00 UTC

Handover: for session 15, **the shop's three forms, 175ca0c2d against dev f47975323**. NO VERDICT: nothing has been compared yet. What stands:

- The walk is written: `docs/handover/shop-forms-run/scratch_shop.rs.txt` on this branch. One file for both trees; each test writes every answer (status, headers, page, and the page a redirect leads to) and then every stored order, request, note, event and notice to a log. Ids, keys and times get names in the order they are seen, so `diff` of the two logs is the whole comparison.
- It compiles in both trees. It has not gone through once: the first try stopped at my made-up product without a price, which is repaired; the reads of `event_log` and `outbox` and the cancel are corrected since and not tried.
- Two things to do before it runs. In both trees `crates/core/src/clock.rs` needs `pub static OFFSET_MS: AtomicI64` added to what `SystemClock` answers, in milliseconds (for the ten minutes). And each test is started as its own program, since that clock is shared; `SHOP_LOG` names an empty folder per tree.
- In it: the way in (origins, `null`, types, sizes, methods, honeypot, queries), some 90 single wrong or missing fields, a made-up key, one form at another's address, the same order twice, back and again, eight at the same moment, sold out, dearer, unpublished and no way to pay in between, all limits with IPv6 and the window, 100 buyers, a proxy's header, closed sample, shop off and on, refusals read later and elsewhere, English and Arabic, languages not ready and gone, Portugal, a busy database, a restart.
- Not in it: a real browser with JavaScript off (the walk sends plain forms, which is the same request), a 500.
- Read in the code, to look at first: the key is now made before `payment_method` is filled in, so an order sent without that field gets another key than before (it is refused either way); `subjects` and `purchases` are now asked together.

**The queue here** since 04:20, all pass: tests-p-z of `try/crm-booking-3` 17a03809f (1523), tests-a-d of train/1 8021d2b61 (1324), binary and clippy; release of train/1 756475cee (1428); its binary, browser-site, clippy run now. Nothing of mine runs beside or between them from here on.

**Handed in:** `move-only` 7320f99d6 is with G. **Waiting for:** the smaller head of the window (still eb6003c05). **Needed:** nothing.

## 31 December 2026, 04:30 UTC

**The queue here:** runs, 23 GB free. Since 04:19 with `check-queue` eefd2a57 and `check-share` 9c09337c (d6a3615b0), alone in the folder of today; old and new never ran in it together.

Handover: for G and 13, **`move-only` (#1457)**. Pushed with the founder's word as 7320f99d6 on `claude/lane-f-move-only`, the fix alone, without dev: the suite needs dev's tree beside it, so run it on the merge with dev.

- Hole 1, both halves: a fall in `boundary_ratchet` counts only when the lines are fewer over every `.rs` file of the program, by at least as many; and only the kernel, the server and the modules are counted places. Server SQL that moves to `crates/public` is now NOT, for both reasons. A write that goes from the server to a module doesn't count as a fall either: that is what G's sentence says; such a move still passes by a fall of its LEAVES row.
- Hole 2: whatever enters `crates/core/src` is NOT, also when the kernel takes in another crate's file by `#[path]`.
- Its suite on dev f47975323: all 106 cases behave, run in parts (whole, it needs more than two minutes). The four repairs are in. Its "honest move" went into the kernel; it is now the first case that must be refused, for that reason alone, and every fault is still planted in it.
- Each of the three rules taken out: its own cases turn red.
- A limit: when somebody lets the guards search `crates/public` too, `counted_place` in `move-only` needs that name as well.

**dev f47975323:** #1550 (the door asks) now has a conflict in one number of `debt_guard.rs`. I take dev in when it is its turn in the line, with the founder's word for that merge commit. The window (eb6003c05) has no smaller head yet.

**Needed:** nothing that holds me.

## 31 December 2026, 04:00 UTC

**VERDICT, POST, PUT and DELETE, 6ca9b6ebb** (its GET part was run before): IT DOES WHAT IT SAYS, nothing red. It can go in as far as this run goes.

How: a scratch module on a real server, 127 requests over the wire, invented data, and 16 starts.

- Order: signed in, right, then the body. Someone without the right is answered in a millisecond while the body has not been sent; too big a body from nobody is a 401, not a 413.
- Size to the byte: exactly the size passes, one more is 413, with a length and chunked. 6 MB passes where the address says so. GET, POST, PUT and DELETE on one path each keep their own size and their own `private()`. A body cut off half way runs nothing.
- Kind: no type, a form at a JSON address, text/plain, multipart: 415. A body that doesn't fit: 422.
- Another site: a foreign origin, `null`, cross-site and same-site are refused for POST, PUT and DELETE, under `/v1/` and outside, for a visitor's address too, and the module's code did not run.
- POST, PUT and DELETE write; the GET and HEAD beside them on the same path do not, also with a method-override header.
- Module off: 404, JSON under `/v1/`.
- The start is refused for: one method twice, two modules on one path, a path of the server's own (under any method), the same path with another parameter name, a GET with a body, anyone with POST or DELETE.
- Own tests green: address, architecture, debt_guard, sdk_boundary, addresses, h0_safety. Six planted faults, all six caught.

Small, none holds it: a body cut off half way is told 413 ("too large or was cut off"); 400 would be truer. The words of a 422 at a form are the parser's, in English; the first form that visitors use needs its own.

**The queue here**, all pass: on train/b2 ecb8cdad3 without-leads (1353), binary, clippy; that head was replaced and its browser-site was stopped by the queue. On f34ba46ea: tests-a-d (1319), tests-e-o (1552).

**Next:** the queue; the window when its smaller head comes. **Needed:** nothing.

## 31 December 2026, 03:20 UTC

**The queue here** runs with a4418a0a6, and starts again by itself when its 95 minutes are over. Since 02:20, all pass: ten parts of train/a2 and `try/span` from 02:24 to 02:40, tests-p-z of train/c 45c43d46c (1509), and of train/b2 d9f7a3ec9 without-leads (1353), release (1445), fmt, tests-e-o (1551).

`dev` is 86b9d4568 since 03:15.

**VERDICT, the signed-in customer, 15ebcf76b** (0265b5046 and its line claim): IT DOES WHAT IT SAYS. I found no way from one customer to another's data.

How: a scratch module on a real server, asked with curl, 69 calls, two made-up customers who sign in through `/u/verify` with a code.

- The id is the session's, whatever the caller writes into the path, the query or a header. Another customer's record and one that doesn't exist get the same answer.
- 401 before the module's code: nobody, an empty or made-up cookie, the customer's id as a cookie, a staff session, a staff token put into the customer's cookie, a customer's token as a bearer. The other way round too: a customer's token opens no staff address, no `/v1/commands`.
- After sign-out only that browser is out; expired at this very moment: 401; after erasing the account: 401, and the same phone gets a new id that doesn't see the old record.
- The owner can't run the customer's command in a customer's name: 403. A write on a GET: refused. Module off: 404. At a visitor's and at anyone's address `member()` is empty although the cookie is sent.
- Every answer of a customer's address was private, refusals and 405 too.
- Own tests green: address, architecture, debt_guard, sdk_boundary, addresses, h0_safety. Planted faults: caught are "not private", "the id from the query" and "an expired session counts".

Found, small, none holds it:

1. No test sees it when the refusal of a page for a customer (`a page for a signed-in customer is not built yet`) is taken out.
2. Outside `/v1/` a command's "record not found" is the site's error page with 500, not its "not found" page. The page of names says another customer's record answers "not there": either the server turns `EntityNotFound` into the not-found page there, or the page says that a module outside `/v1/` answers `Refuse::NotFound` itself. It was so before this piece, for every caller.

## 31 December 2026, 02:25 UTC

**Done**

- **The queue here** runs since 02:20 with `check-queue` 4ad346192 (a4418a0a6). Before that, on train/release-notes f17d59bfd: tests-p-z and mcp pass; on train/a d47b6d80a: release and mcp ended with 0.
- **Triggers, the two points of steward worker 3:** the table `record_shape` is made before the modules' setup, a write only when it is missing; two tests, and each turned red when its fault was planted. On top of 4760f72f9, not pushed there, because `13` has not taken 2c747e40d yet: `docs/operations/patches/2026-12-31-triggers-table-first.patch` on this branch (`git am`). Green: the library tests of `karb-core`, architecture, write_rule, debt_guard, shape_stamp, as_today, clippy. For F's glance: one line in the start, `crates/core/src/module.rs`; on the cut its place is where `collected` is walked. The circle stays at 18,035.
- **Second run of cd7650922** (a GET gives data): it does what it says, nothing red. One small repair proposed: 204 goes out with a `content-length`, which HTTP forbids. One test missing: an address that takes data stops the start. Two planted faults (module off, right not asked) were not run.

**Next, in this order**

1. The queue: train/a2, train/c, train/b2.
2. The window: when its smaller head is there, into `claude/door-asks`, then the server tests on both together.
3. When the queue has nothing: the signed-in customer (a22b9c7b9), then POST on train/b2.

**Needed:** nothing.
