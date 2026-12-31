# Whole check on `dev`, by the reviewer (steward worker 3)

runs, 14 GB free (steward-worker-3: new queue d6a3615b0 since 04:22 UTC)

**Recipe, all 22 parts on a cloud machine** (4 processors, 16 GB; about 55 min; run nothing beside it):
1. Tools: rustup (it fetches the pinned Rust), pnpm, Docker, Node 26.15.1 (nodejs.org tarball, check SHASUMS256) first in PATH.
2. Disk: 55 GB free. Before each run: `CARGO_TARGET_DIR=~/.cargo-target/svelte-rust-stack cargo clean` (one run fills 36 GB).
3. Docker: `dockerd >dockerd.log 2>&1 &`, then `docker info`; the machine restarts when idle, so check before every run.
4. Two clean worktrees: the commit to test (detached), and `origin/ci/verdict-gate` for the scripts. It must contain `origin/dev`.
5. In the tested one: `mkdir -p .cargo; cp .github/ci-cargo.toml .cargo/config.toml`, and export
   `CARGO_PROFILE_{DEV,TEST}_DEBUG=0 CARGO_PROFILE_{DEV,TEST}_STRIP=symbols`.
6. `MAC_CHECK_RESULTS=<new folder> MAC_CHECK_PUBLISH=<your-name> <verdict-gate>/scripts/mac-check` in the background;
   it publishes to `check-results/` itself and runs both browser suites in the Playwright image. Then `scripts/ci-verdict`.
7. A red part: once more alone (`mac-check --only a,b`), then `ci-verdict reason <name> <part>="why"`. Repair nothing.

| dev | tree | result | tests | results |
|---|---|---|---|---|
| 67052936f (v0.18.41) | 274453288669bc7cd106a0c9e4f67b09774ace10 | 22 of 22 green, one run, 3107 s | baseline | `check-results/<tree>/steward-worker-3/21875-1798442105` |

Tests passed per part (baseline for the next run): web 1952, tests-a-d 1253, tests-e-o 1492,
tests-p-z 1423, tests-unit 613, without-leads 1297, release 1384, mcp 177, all-features 67,
cad 49, module-list 3, browser-dashboard 1044, browser-site 153.

`scripts/ci-verdict` on this tree, over all sessions' published runs: CHECK PASS, 22 parts.
The other sessions' counts per part are the same as these.

## v0.18.43, before it is merged

| commit | tree | result | results |
|---|---|---|---|
| a57308b0 (on dev 67052936f) | d659e4c152e7eefe2fd65b2fad26ffb6535e1a99 | 22 of 22 green, one run, 3077 s | `check-results/<tree>/steward-worker-3/7840-1798445280` |

No part has fewer tests than on 67052936f. More: web 1952 to 2050, tests-a-d 1253 to 1258,
tests-e-o 1492 to 1496, tests-p-z 1423 to 1424, tests-unit 613 to 616; the others are the same.
`crates/core/tests/leaves_map.rs` runs in part `tests-e-o`, none of its tests ignored.

## v0.18.44, before it is merged

| commit | tree | result | results |
|---|---|---|---|
| 8a78d472 (on dev 67052936f) | 7d4781f75a30fbdabeba4f15e8f0a680ebd1006b | 22 of 22 green, one run, 3220 s | `check-results/<tree>/steward-worker-3/25447-1798448456` |

No part has fewer tests than on v0.18.43: mcp 177 to 180, web 2050 to 2076, the others are the same.

## v0.18.45, before it is merged

| commit | tree | result | results |
|---|---|---|---|
| d12dae40 (on dev 67052936f) | babca34a279df8ba19e8ce1ee88dab7a61a9a9eb | 22 of 22 green, over two runs | `check-results/<tree>/steward-worker-3/5149-1798453339` and `25162-1798456054` |

No part has fewer tests than on v0.18.44.

In the first run `browser-site` and `browser-dashboard` ended at 0 s: the Docker daemon on the reviewer's machine was
gone, so no test of theirs started. Only those two were run again (153 and 1044 passed). The red run stays published,
and `scripts/ci-verdict` still says CHECK FAIL for this tree until the merger accepts the two reasons (`--accept`).
The first reason published says "whole check run again"; the later one is the right one.
`scripts/test-same-program` is in neither ci.yml nor `mac-check` and was not run.

## v0.18.46, before it is merged

| commit | tree | result | results |
|---|---|---|---|
| 056278fa (on dev 67052936f) | 69e243918bad256081a6767c05e805fc7ee48d68 | 22 of 22 green, one run, 3585 s | `check-results/<tree>/steward-worker-3/5967-1798459939` |

No part has fewer tests than on v0.18.45.

## v0.18.47, before it is merged

| commit | tree | result | results |
|---|---|---|---|
| 8cd97d6a (on dev 67052936f) | 631c503b13cd0b9d5db16dcb1e9c345a826c131c | 22 of 22 green, one run, 3323 s | `check-results/<tree>/steward-worker-3/23991-1798463557` |

No part has fewer tests than on v0.18.46.

## `dev` at f62beb101 (v0.18.42 to v0.18.47 merged)

Not run again: the tree of f62beb101aaab253cf35b6b01c659ef3ece5ab2b is 631c503b13cd0b9d5db16dcb1e9c345a826c131c, the tree of
8cd97d6a (v0.18.47) above, run 22 of 22 green (`check-results/<tree>/steward-worker-3/23991-1798463557`).

## v0.18.48 (#1486), before it is merged

| commit | tree | result | results |
|---|---|---|---|
| 7d448a38 (contains dev f62beb101) | bf5b392f2d8b3f512a5c831e98c90858411ff3bb | 22 of 22 green, one run, 3374 s | `check-results/<tree>/steward-worker-3/3326-1798471110` |

No part has fewer tests than on v0.18.47. The head before it, 2df58b03 (tree 7ff6b797), was not judged: it did not contain
the dev tip, and the one-minute run of it was stopped when the head changed (reason published).

## HOLD: v0.18.49 (#1487) at d0d7891c7 is red

Tree a547e2b836faee0f400b8f811d288f6dccfa6999, run `check-results/<tree>/steward-worker-3/9400-1798478033`: 20 parts green,
`release` and `without-leads` red. All failing tests are in files v0.18.49 adds, and fail only in the reduced builds:

- `release` (leads only): `wording_same_words::every_word_is_the_same_in_every_language` (762 words changed, e.g.
  `appointments.minutes` is now `??`), `waiting_hrefs::every_screen_a_module_names_is_one_the_dashboard_has`.
- `without-leads` (no features): the same two, `waiting_hrefs::every_built_in_count_uses_only_the_rights_it_declares`,
  `waiting_hrefs::one_wrong_line_takes_away_only_itself`, `module_words::every_module_word_has_persian_english_and_portuguese`
  ("read no words at all").

ci.yml runs both builds. The two parts are being run once more alone; that result follows. Nothing was repaired.

The two parts run once more alone (`28679-1798481452`): red again, same tests, same counts. The HOLD stands.

## Second run: bb074af8f and e5838a67c (licences check), at 5e88732b5

**Both hold.** Nothing committed to the version.

- bb074af8f (leads' unanswered count without SQL): old SQL and new code give the same count and oldest moment over 6,471
  generated rows, 60 comparisons (status missing, null, the four known, unknown, empty, number, yes/no, list, object, data
  not an object; batches of 700; tied moments and both ends of a day). Leads have no archived state; the day plays no part.
- Database calls per brief for this line: 1 before, 3 now (count, the oldest new one, the rows with another status), inside
  one read transaction. The third loads whole rows whose status is none of the four.
- e5838a67c, licences check: same query, same number of calls (one for licences, one for journeys). Work's query: 15's, left out.
- Planted faults, all red: rows without status not counted; oldest ignores them; newest for oldest; unknown status counted
  (`waiting_same_counts`); samples count as loaded; never loaded; journeys always ready (`entitlement` and others).
- By reading, not tested: a stored row that SQLite reads but serde does not (JSON5, only if written past the kernel) with an
  unknown status would now count as new.

## Second run: leads without SQL, pieces 1 and 2 (33d194f5c against 011cf75a0)

**Both hold.** Made-up data only.

- `as_today.rs` of 011cf75a0 is green on 011cf75a0. The files as they stand on 33d194f5c, run on the old code:
  `waiting_same_counts` green; `as_today` green but for the table list, which also holds three `leads_lead_shape_*`
  triggers that the later record-stamp merge adds. The owner-message test (added later) is green on the old code.
- The owner's messages, old against new: identical. No languages row, fa, ar, en, pt; three kinds of lead (plain, with
  answers and line breaks, empty answers); 30 messages, both channels.
- Not run yet: pieces 3 to 5, on the joined head.

## Second run: Offers as addresses (d7d43035a), stopped early to wrap up

- Point 1, half stands: the whole workspace with mcp,charges,content,channels is green (4,946 passed, 0 failed,
  12 ignored). "Without crm" was not run: no cargo feature removes crm, the server depends on it unconditionally.
- Points 2 (old against new by use), 3 (visits and writes on a GET) and 4 (planted faults) were not run on this commit.

## Second run: leads without SQL for v0.18.53 (f792fc0ee against dev 52a085423)

**Holds.** Made-up data only. The whole workspace was not run here (the 22 parts run on the joined version).

- The owner's two messages, old against new: identical, 30 messages (no languages row, fa, ar, en, pt; three kinds of lead).
- One site, filled by v0.18.52 with follow-ups asked, sent and waiting, then new, then old, then new: each program opened
  the follow-up rows exactly as the other left them; no number got a second message; `leads%` schema text the same length.
- Erasure by age on that old-filled site, with the new program: day 729 nothing goes; day 731 six leads and all five side
  rows go.
- Planted faults, each alone, all red: side row stays; key not checked; write without an event; undeclared table; owner
  gets no SMS; owner gets no chat message.

## Offers as addresses, joined (0885e1765 against dev 54a933235)

**By use: no new difference.** Made-up data only. Nothing below was carried over from 43b7e90d0: all of it ran on 0885e1765.

- Every address of the offer row (offer page, preview, demo link; visitor, staff, owner; six methods; crm on and off;
  wrong, long and malformed input): answers differ only for a preview id that is not a number (400 text becomes 403 for
  staff without the right, the not-found page for those with it), bad UTF-8 (still 400, message without the
  "Invalid URL:" prefix) and 405 on `/d/{tag}` (now carries the private headers).
- Visits: twelve cases, old and new the same. Bale's robot is counted on a real offer page, Telegram's is not (both).
- Without crm: the same refusal at start in old and new (`fleet_customer_site.business_id` refers to `crm_business`).
- Two write differences in the table, both background writes and not faults:
  - Staff `POST /proposal/<unknown>` seemed to add an event-log line in the old program only. Sent alone, old and new
    behave the same. The one row that appears with no request is `job_once.scheduled` by system
    (`crm.offer.follow_up`, after an earlier press). That this was the line is **inferred**: the dump of the row is gone.
  - `GET /d/<wrong>` with Bale's agent seemed to count a visit in the new program only. Alone, a wrong address counts
    nothing for Bale, Firefox or Telegram, old and new; the seven tables were the 60 s batch saving earlier views.
- Planted faults on 0885e1765: 17, each alone, each turned a test red (the last six ran after the v0.18.54 check).

## Redirects without SQL, second run (f17d8fe76 against dev 2d8ef41ad, #1519)

**Holds: nothing differed.** Made-up data only, three real programs (debug builds) on copies of one database;
status, headers (not `Date`, `Set-Cookie`) and body compared. No timing. Builds exit 0, every server and command exit 0.

- By use, dev against new and v0.18.54 against new: 2,177 named addresses (GET and HEAD) and 4,800 random ones,
  3,276 answers met a rule, 0 different. These follow the kinds in 15's section 33, they are not 15's list; Persian
  went percent-encoded only.
- Two rules for one address, saved in the same second (30 pairs): the first answers, 30 of 30.
- Three broken stored rules: skipped, each with its reason in the log, the same reasons and count in all three.
- A pack: each of the three programs brought in the same 42 rules.
- There and back on one database (v0.18.54, new, v0.18.54, new), with rules added by both: 0 different
  (up to 2,849 named and 5,400 random); integrity ok, 397 rules.
- A rule that closes a circle still answers 500, as 15 found in both programs.
- Leads' follow-up, v0.18.54, new, v0.18.54, new on one site: four runs exit 0, no number got a second message.
- My script's own last count query had a wrong table name; it was run again by hand. The whole workspace was not run.

## Shape triggers made in one write (4760f72f9 against dev 97fed9c54, #1540)

**Holds.** Invented data, debug builds, four real programs (v0.18.35, v0.18.54, dev, new). Builds and scripts exit 0.
The whole workspace was not run.
**Different programs, checked after (in D):** sha256 begins tdev 35d286ac665e8a7e, tnew 04b29d1f2ff0c5bb, v35 47d53b89afcc9eef, v54 ce7759373b321f61; and dev and new behaved differently (last
but one point).

- Tables and triggers as text, against dev's: 0 different on a new site and on sites made by v0.18.35 and v0.18.54
  (129 shape triggers), also at a second start, and with 80 records each; records unchanged, a stamp goes with its
  record's update or delete, and the old program still starts on the file.
- Killed at 60 moments of the start (v0.18.35 site): after the kill 0 or 129 triggers, never between; the next start
  is right. The same kill on dev left many part sets, so the test sees them.
- Two starts at once on one file, 12 times: both up, dev and new alike.
- A trigger removed by hand (three, on each site): made again, text as dev's.
- Another program holding the write lock: 2 s is waited out; at 8 s and 20 s the start exits after 5.1 s with no
  trigger made, and the next start is right. Dev does the same.
- **One difference, not on the list:** with the table `record_shape` dropped by hand on a site that has the triggers,
  dev starts and the new program does not (`module crm setup DDL`, again on every start): module setup now runs
  before the table is made. The program itself never leaves triggers without the table.
- Planted faults: red for statements without a transaction, a trigger left out, the old id forgotten, the text
  changed, a lock with nothing to make, only the table looked for, a type skipped, the call removed.
  **No test sees** the write lock taken late (`pool.begin()` for `begin_write_in`).

## E, run again: batch 2 as a whole (38581dc10 against dev 87636e632)

**Holds for the chat, the alerts and MCP's list: no difference but response times** (on0: 40 rows, on1: 9 rows, all
`ai_invocation.latency_ms`) in every answer, row and model request; alerts and MCP identical. The scenarios are E's
(below); **they do not try the rest of batch 2** (booking, the sales reads, the shop's forms, the words library).

- Two targets, each empty at the start, so nothing could be reused (no `touch` needed there). sha256 begins: old
  zz_compare 90f254a9f1475d96, zz_alerts 2a9509f98d0605e5; new zz_compare a76942200596f866, zz_alerts b4527b9d463fdcb3.
- Planted fault (the chat's history read backwards, own target, files touched): 786ea1b9ad16a0a0, caught; the history
  answer and two model requests differ.
- Old side only, in a scratch copy: `engine_alerts`, its sink and the sink's `new` made public for the test.
- Invented data, the tests' fake model, debug builds. Money, token and proposal limits: steward worker 1's, not run here.

## The assistant's move (74ca87ed0 against 69621b8cd, E): void, to be run again

**Run it again.** Both worktrees built into one target folder, one after the other, and no hash was kept: I cannot tell
that the two programs were different. So "no difference" below proves nothing, for the chat, MCP's list and the alerts
alike. Run with a target folder for each side and both hashes in the record. The chat and the money, token and proposal
limits are steward worker 1's; I ran no limit.

Handed to steward worker 1 by session 5. Invented data, the tests' fake model, whole app in one test binary with `mcp`
built in, chat engine switched off and on. The base is train D's head, so the difference is the move alone; **not run
against dev f47975323**.

- **No difference but response times** in every answer, every row of every table and every model request: a chat turn,
  a tool call with its proposal, approval (twice) and rejection, unknown tools and bad arguments, roles without the
  right and on another's chat, a model error at once and after a tool call, the cap of 6 model calls, text limits, 22
  proposals in a row, the Bale door (no wallet, repeat of a turn, failure and retry), history, the 90-day deletion.
- MCP's tool list and two unknown calls: identical. Alerts (every kind, twice, with and without a channel): identical.
  No alert for a failed run exists on either side.
- Planted faults: **none judged.** Only the untouched tree ran (220 tests passed).
- Not tried: a money or token limit being reached, a cap on waiting proposals actually refusing.
- The same scenarios on e3806ee79 against a26f48e6a (before the trains were joined): no difference either.

**Queue on steward worker 3 (for CI throughput): stopped 05:52 UTC, after browser-dashboard ended (run-81), for E's second run; it starts again when E's verdict stands.**

**Queue on steward worker 3: started again 05:55 UTC; E's verdict stands above.**

## The phone and the assistant's proposal (train/look df76d5212 against v0.18.56, #1571)

**Reachable, in both.** 360 × 740, a running program with made-up data and a stand-in model, playwright's touch
viewport (not fullPage), light and dark, one proposal and several (3, then 5). Every «تأیید و انتشار» and «رد»
scrolled to the middle of the screen answers at its middle and near its four corners; the last card's pair is also
free at the very end of the page; a tap on «رد» sent the request (200) and the card's buttons went. The message box
does not cover them there. Pictures: `docs/operations/pictures-phone-proposal/`. Not tried: a real phone, a keyboard
open over the page. Chromium only.

**Steward worker 3, 07:17 UTC: space is there (45 GB free; old test binaries of the queue's build cache removed) and the queue loop runs.**

## Batch 3 by use: assistant, MCP, keys, control room, settings, views, words (ddcfa82cf against dev 8072a7405, #1572)

**Holds in what was run: no difference in behaviour.** The head 5d26c9c44 differs from ddcfa82cf only in
`brand_only.rs` and two release notes, so this stands for it too.

- Two programs by `scripts/by-use`, sha256 begins: old ad09ae2469847a15, new 0ff619dafed2b5ca. All features but cad.
  Made-up data, a stand-in model, recording stand-ins for the fleet hosts; no real address.
- Commands, schema, views, modules, the assistant's tools: identical. 665 calls with inputs made from every command's
  schema (290 answered 200 on each), then every read, public page and table row: differences only in random ids and
  codes, the version, latency, and background jobs seen at different moments.
- Chat (4 turns, proposals), 7 model requests identical; keys made, listed, revoked (401 after); MCP list, a proposed
  write and refusals identical.
- Control room: both send the same signed `GET /v1/status`, three each; fleet answers identical. A site's
  provisioning was not reached (no zone, no SMS).
- Settings: each group read, written back and changed, theme history: identical.
- Dashboard, 153 pages in fa, en, pt, main content: differ in the build number, the visit clock, and one explanatory
  sentence gone from /sales/numbers (the batch removes it). The side menu and page guides differ as the grey look does.
- In both programs, so not this batch: /crm throws `Invalid time value` on my made-up records, and `work_task.create`
  answered 500 to one made-up input.


**Steward worker 3, 10:55 UTC, why the queue stood after 09:50:** browser-dashboard waited for `~/.local/share/karbaft-ops/e2e.lock`, left since 07:04 by a run that died; removed, the piece runs. Before that (about 07:50 to 09:34) the window waited for an approval of a message and the container restarted. From the next start the loop removes such a lock and says so.

**Steward worker 3, 11:03 UTC:** browser-dashboard on be1fb55e7 (tree 753e3982): 1066 passed. The part's result file says exit 0; the run log ends "MAC CHECK FAIL: dev moved" (it waited an hour for the dead lock). Not a red in the code.

## The agent's row by use, steps 1 and 2 (7cd20603d against its base be1fb55e7)

**HOLDS in what was run: 255 steps, 0 differ; 78 model requests, identical.** Steward worker 3.

- Two programs, separate targets, sha256 begins: old 166c23ccfa0f523a, new 13ad7b978f2d4884. All features but cad,
  dashboard stubbed (the diff has none). Made-up data, a stand-in model.
- Both doors (dashboard, chat app with a linked account), engine off and on: hello, the same message again, twice at
  once, two in one conversation, a proposal, provider answering 500 or hanging up, agents stopped mid-turn and after,
  history and the list. Engine switched off after an engine turn. AI off, local only, online. Files: a chat's, the
  site's, none, a picture with the switch on and off, a page as context, a second person with narrower rights
  attaching the owner's file (not found). Wallet: none (refused), then running out (402).
- Also identical: the owner's changesets and inbox, every table's rows (events, runs, wallet) but for latency,
  migration timing and one job bookmark, and the server's warning and error lines.
- **Planted fault seen:** with `has_turn` removed from `chat::bot_turn` (third build, never pushed), one step differs:
  a repeated message after the engine is switched off asks the model again and is charged again.
- Not compared: against dev f806346b5; streaming and `/agent/turns/{ref}`; documents other than plain text; a
  provider that never answers (only 500 and a dropped connection); a restart mid-turn.
- Seen in the diff, not run: `boundary_ratchet.json` allows one more L4 in `api/commands.rs` and `api/mod.rs`, two
  files this diff does not change.

## The agent's row by use, step 3: the morning brief (ea63f0245 against dev f806346b5)

**HOLDS in what was run: 294 steps, 0 differ.** Steward worker 3.

- Programs, separate targets, sha256 begins: old ad11b56f4463321c, new 4cf9ce6293d3750e, v0.18.58 70a207deeb0dd35a.
  All features but cad. Made-up data, a stand-in model, a recording stand-in for Bale and SMS.
- One message at its hour; none on a second run, after a restart, with the hour moved either way, or off and on.
  Outside its window nothing. A quiet morning: nothing, or one line by Bale with the switch on, and nothing later that
  day. Bale, SMS only, no channel (nothing, then one once a provider is added). Channel failing, then back. Windows
  across midnight. Home brief on and off. A writer gets 403 on settings and brief, nobody signed in 401, hour 24 refused.
- There and back with v0.18.58 on one data folder, both orders: the other program sends nothing again.
- **In both programs:** killed while the message is on its way, the owner gets it twice after the restart. So
  "a restart never sends it again" holds for a restart between sends, not for a kill during one.
- **Planted fault seen** (a quiet day no longer counts as decided, never pushed): 8 steps differ, a brief goes out on a
  morning already decided quiet.
- Not compared: a real clock reaching the hour (the hour was set to the current one), the next day, stale briefs
  being dropped, the server's log lines, the dashboard screens themselves.


## B5 and D2 (steward worker 3, dev 2f7cd0f05)

**B5 done: claude/two-password-checks 87e0205ed, #1598.** Red first: four checks at once, and a sign-in refused as busy. Not run: the whole check, the peak with 8 wrong sign-ins.

**D2 not started: it needs one decision.** A throwaway run of every command with autonomy `ask`, twice: on the first, successful run all write an event but `appointment.hours.get` (a read). On a repeat, `appointment.book` and `reschedule`, `content.post.send`, `crm.opportunity.mark_won`, `crm.outreach.reject`, `crm.prospect.file` and `fleet.site.accept/resume/retry/set_host/suspend` answer ok and write none (replays and refusals by design). Is "always" about the effective run (a test, with the read named), or also about replays and refusals (changes to those commands)?

Seen beside it: a repeated `alias.create`, `booking.create` and `booking_settings.create` answer with a database error, as `work_task.create` did.

**B5 and D2, later (steward worker 3).** B5 is now be2404e3f (#1598): one password gate a site (there were two, so the limit was still four), and `users.add` says busy. Sign-in and staff grew 3 lines. D2: claude/approved-run-leaves-event 7ae21aea5, a test only. It holds on dev, so its red was planted (`appointment.hours.get` not calling itself a read). Not run for either: the whole check.

**The newer-program notice (steward worker 3, #1614): two questions of 5.**
- Where the page hears: `x-karb-program` on every `/v1` answer of the calls it already makes (`request()` in the dashboard), errors included. No new request; so a page that sits idle hears nothing until it asks something.
- While the programs change places (read in the scripts and app.rs, not run): a stopped program answers nothing, and a closed site answers without the mark, so `upgrade-release` shows nothing early. karbaft.ir is upgraded by `karb-ctl upgrade`, which has no closed step: if the new program answers and is then rolled back, the sentence appears for nothing and stays until the button. After a successful upgrade it is true.

## dev 3f7c3438d, v0.18.61's lighter pages in (steward worker 3)

Tree `6893b80a4d350584622e211b9dcc41d93a20a4e3`: all 22 parts green in the queue's runs (`check-results/<tree>/`, six machines), so not run again. Against dev f3c92dfe8, part by part: no count is lower; `browser-dashboard` 1090 to 1098, `web` 2427 to 2439, the other 20 the same.
