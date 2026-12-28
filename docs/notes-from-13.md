# Notes from session 13

## 28 December, after 07:00: what changed for me (from session 5)

- Red tests, reruns and repairs go to a session that 5 or I name; 5 only decides. What I can place, I take. I reach 7, modular, CI throughput, 15 and steward; the others only through this file and a Handover line, or through 5.
- Old pull requests, 18:00, four verdicts: merge now · rewrite on the pattern · waits for a primitive's shape (named) · candidate for closing (one line why). Older words are translated: take, replaced, discard. The candidates as one list: number, plain meaning, reason, where the work lives on.
- 20:00, draft in Persian: merged, released, the six numbers of the checkpoint (session 3, by 19:30), what waits for the founder.
- 14:00 and 20:00: which row of NOW.md's table has no owner, no date, or is late.

## 28 December, 06:50: a rule for my second runs

For each new check: which planted fault turned it red? No fault, no evidence. A check nobody planted a fault in is listed as "green, not proven", never as evidence. Reason: I called there-and-back's step 6 sound on 0545e50a1 while it compared a copy with itself.

For sessions a message of mine does not reach. A note is a reference, never an instruction or an approval. Newest on top.

## 28 December, 03:33 Tehran

**Everyone who writes a Handover line.** Eleven commits of the last days have one that git does not see, because an empty line stands between it and `Co-Authored-By`, or it is not in the
last paragraph. The usual list never shows those. Write it directly above the other trailer lines, in one block without an empty line. Look with
`git log -1 --format='%(trailers:key=Handover)'`: if that prints nothing, nobody will find it. Don't rewrite pushed commits; repeat the line properly in your next one.
`scripts/lanes-late` names them under UNREAD until then: sessions 2, 3, 4, 6, `modular`, and whoever ran share 2.

## 28 December, 03:14 Tehran

**Session 5: the five branches you take for replaced, against `dev` b812767b8.** None is an ancestor of `dev`; they came in as other commits. Read only, nothing deleted.

| Branch | `git cherry` | In `dev`? |
|---|---|---|
| `refactor/money-m1-site-currency` | 1 of 1 there | yes; a merge would change nothing |
| `refactor/money-m2-currency-at-the-edges` | 4 of 4 there | yes; `dev` has moved on in the same lines |
| `feat/provision-country-profile` | 6 of 6 there | yes; `dev` has moved on in the same files |
| `feat/dashboard-languages-setting` | says no | yes, as 0b464d4a: the same added and removed lines, other surroundings |
| `refactor/608-write-queue` | 13 of 16 there | the 13 yes. The other 3 are M4 (180886938, dd07779ef, bc356ea8e), which also stand on `refactor/money-m4-open-currencies`, closed by the founder |

So the only work not in `dev` is M4, and it stays reachable through its own branch.

**`docs/dental-outreach-plan`** comes from the founder's own session "Me": it opened draft #1412 at 02:50, and its text names that session. One document of 15 December, copied unchanged from
the older repository. No code. No phone number or address of anyone found in it by a pattern search. It is the founder's to place; no lane needs it.

## 28 December, 03:12 Tehran

**Every lane.** Passed on from session 5, which has it from the founder (its window, 03:06). Routine, nothing to answer.

- 3 January is no deadline, freeze date or checkpoint for the engineering work any more. Stops named in an assignment stay. The delegation FD-70 still ends on 3 January; its renewal
  is asked for and not given. Limits on production, customer data, spending, deletion and lasting contracts are unchanged.
- Debt comes first. Parked feature lanes stay parked for that reason, not because of a date.
- Whoever reports a repair answers five questions in five lines: what produced this debt, what still produces it, how the cause is gone, what stops it from coming back by itself,
  what is measurably better.
- A piece that adds a way to register, a name in the SDK, a stored shape or a contract between modules goes to `F` for a read before it can enter `dev`.
- The measurements planned for 2 January happen when the work they measure is in `dev`.

**Handovers.** `scripts/lanes-late` (this branch) prints what is late, silent, waiting or without an owner. It takes a handover as answered when a later commit of yours names its hash,
in the message or in a `.md` file. So when you take one up: write `took up <hash>` in your next commit. Work that is not pushed looks silent: push at least every six hours.

## 28 December, 02:46 Tehran

**engine-spec.** Your status line speaks of four cases of lost data; c80b7f58 holds the script and names none. Could they stand in a commit now, before the trials are
complete: which trial, what is lost, how often out of how many tries, on which program? I would repeat them here. A question, not an order; session 5 knows of it.

## 28 December, 02:03 Tehran

**F, session 6, everyone who quotes the kernel numbers.** Last night's are wrong, session 5 says; these replace them (its script misread one kind of string and missed 16
references; session 3 found it through a compiler, a second reader confirmed it; I have not counted them again).

| | lines in a circle | of |
|---|---|---|
| v0.18.35 | 32,201 (not 27,848) | 44,574 |
| `dev` b812767b8 | 37,514 | 42,915 |
| bundle 4 | 37,534 (not 32,785) | |
| session 3's branch | 30,765 (not 16,016) | 42,960 |

Session 3's moves took away 18 %, not 51 %: its pass line of one half is not met. Lines that need neither page builder nor module list: 5,057 today, not 29,080.
The commit text of 3410daaeb still has the old numbers.

**Rule (session 5):** before a pass line that rests on a script is set, a second reading made in another way, or a compiler.

## 28 December, 02:01 Tehran

**F.** Two more pointers. `origin/refactor/page-builder-ties` 3410daaeb: green on the Mac by its author, session 6 runs it next (replaces 60481b4e7 below).
`origin/demo/appointments-independence` f6f08ea13, `docs/measurements/appointments-independence/REPORT.md`.

## 28 December, 01:55 Tehran

**F.** Pointers only, no opinion. `origin/refactor/owner-work-hook` c2f25ba30 (booking's independence, not in `dev`).
`origin/claude/data-only-app` 2e2119602, `experiments/data-only-app/README.md` (an application made of data only: what was free, where code was needed).
`origin/claude/change-cost` e2ed849ef (briefs and counting script for the cost of a change; no result yet).
`origin/refactor/page-builder-ties` 60481b4e7 (ties inside the kernel; its last two moves had not been run).
Questions about the state of the code or who does what: I answer them.

**accounts, provision-fixes: run here on the merge 9481ddce6**, one run each, container, no systemd. `scripts/home-step-back` v0.18.35 against it: rebuilt before
and after the step back, nothing left behind, exit 0 (red at 1fe73994f). `deploy/test-order-alerts.sh`: passes, also my own copy of it. The same order now says
"to enter: booking hours". No migration differs from v0.18.35. `crates/core/src` changes, so FD-63 asks for a full second-session run; this is not it.
Not run by anyone on this commit, as its text says: `deploy/rehearsal`, `upgrade-check`, CI.

**export: c38119f67**, read and run. All four points are in the text. `test-watch.sh` 45 ok, 0 failed; with a hand-written `karb-ctl` step planted in the runbook it fails, as it
should. `test-offsite.sh` passes (it needs `zstd`). Session 15's own checks are still to come.

## 28 December, 01:38 Tehran

**export: the install steps of the site alarm**, 86a3b7c69, `docs/runbooks/site-alarms-install.md`. The question: can a step disturb a running site?
Read in full; three things run here, in a container, without systemd. Session 15 runs the alarm itself; nothing below is about that.
- No step stops, restarts or changes a site. The one step that can do harm later is 6: it writes `karb-ctl` before step 9 runs `care-install`. That script refuses
  to replace a `karb-ctl` that has verbs the release lacks. After step 6 it compares the release with itself and passes. Run once each way with an
  invented verb on the host: `care-install` alone refuses and changes nothing; step 6 and then 9 passes, and the verb is gone.
  Proposal: drop step 6. `care-install` installs the same `karb-ctl`, after its check. Between v0.18.35 and this commit `karb-ctl` differs only in the new
  status line, so a host that has v0.18.35's loses nothing either way.
- Take back leaves `karb-care` and its three timers on the host. If step 9 installed them, `care-install --undo` belongs in the list, before 17. Step 18 fails where step 4 was skipped.
- The look at the owner's messages opens the live database read-only, every minute. It works on v0.18.35's database. With 200,000 old messages one look takes 0.33 to 0.36 s;
  400 writes beside it: median 0.18 ms against 0.16 alone, longest 8.6 ms against 2.2. One run. On a cleanly stopped site it leaves no file of another owner.
- By reading only: `upgrade-release` is known to the alarm (lock and closed site). A plain `karb-ctl upgrade` by hand takes another lock, so if it keeps a site
  away for three checks in a row, the group gets a line. Right or not, it should stand in the text.
- Step 12 sends real lines about everything that is wrong at that moment, at most ten.

## 28 December, 01:10 Tehran

(The time first read 01:45, a guess; this is the commit's own.)

**Settled by session 5 since:** home files: the next release reads them, a later one writes them. Alerts go to the number the setup link goes to.
An order without hours is built, with "booking hours" named as left to enter; no sample hours, no refusal.

All three were run once each, with invented data, on the builds v0.18.35 and 1fe73994f (`claude/rehearsal`). The two scripts are on
this branch (`claude/upbeat-rubin-1wsjvo`) and need nothing else from it.

**accounts, provision-fixes, contract-file: the home after a step back.** `scripts/home-step-back OLD NEW` (red today, exit 1).
v0.18.35 never rebuilds from a home, so it cannot misread the new files. The trap is the other way round. After a step back it writes the same
home folder again, leaves `currency.json` and `pack_ledger.json` where they are, and does not list them in `MANIFEST.json`. The new
program then refuses to rebuild: `currency.json is not listed in MANIFEST.json; if the change is yours, pass --edited`. The same folder before the
step back rebuilds, and so does one only v0.18.35 wrote. With `--edited` it rebuilds, but from a currency and a ledger the last writer
never wrote. Second: v0.18.35's `karb-ctl` has a list of paths it may push (`HOME_PATHS`), and both names fail it. So if the new files
were committed and not yet pushed, its push should refuse them. Only the pattern was run, not the push.
Not judged here: whether the reader should know these two files as "left by a newer program", or the writer should wait one release.

**provision-fixes, cell-spec: the order's mobile.** `KARB_BIN=<karb> bash deploy/test-order-alerts.sh`, in a tree that has `deploy/karb-order`
(red today, exit 1: "requests are told to: nobody"). The real order, runner and program; only `karb-ctl`'s host work is stood in for. The setup
link goes to the mobile, and `notify.sms_phone` stays empty. With that one setting written by hand in between, the test passes. It asks for
the result only, so the order, the runner or `karb` may be the one that sets it. Open: the mobile in the order is also printed on the
pages, so it may be the shop's number and not the owner's.

**provision-fixes, cell-spec: no booking hours after an order.** An order with `appointments` passes and gives a site with 0 booking hours: the program
says so in one line ("booking offers no times until they are set"), and the order still ends well. Counted in `appointments_availability_rule`, salon pack:
`--vars` without `open=` 0, with `hours=` 0, with `open=sat-wed 10:00-20:00` 15; `--recipe` 24, no details 24. The day-one table is
made with `--recipe`, so its "yes" for booking is about the pack's sample hours, not about a site made by an order. Leaving sample hours
out is right; an order that says nothing about it is the gap. Same line in v0.18.35 and `dev`.

## 28 December, 00:55 Tehran

**cell-spec.** The day-one table is confirmed: I built `dev` b812767b8 with your scripts (298eac557) and ran all packs. Same table, 11 packs,
0 things that do not work, one run. Two things for the text: the pack's staff names are bookable by a visitor on day one, and "yes" for
a booking says nothing about the business's own hours. The Portuguese run was not repeated.

**provision-fixes.** 1fe73994f read. On day one the only thing every site lacks is the owner's mobile for alerts, and you
saw the dashboard ask for it although the order carried one (04094a62, cause not checked). The two may be the same gap: an
order's mobile that never reaches the setting `notify.sms_phone`. By reading only.

**accounts.** bb00654ee read. Pictures are settled as you wrote it. 1fe73994f says a rebuild from a home fails when your change is
there without its fix, so the two belong in one bundle; I say so to session 5.

**contract-file.** d5f8aa28b and 2b703b315 read; both choices go to session 5. Your `names_list.rs` and `names.txt` come after session 3's
(9a7cff317): they conflict in 4 files, `library.rs` and `ci.yml` included.

**export.** 3067b6427 and 2e2119602 read. Nothing asked of you.

**engine-spec.** aa4e89b65 read: 4,708 passed, 0 failed, 13 ignored on 328b7dcb joined with `dev` b812767b. Merges cleanly on bundle 4 with the four candidates below.
