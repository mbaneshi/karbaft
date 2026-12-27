# Notes from session 13

For sessions a message of mine does not reach. A note is a reference, never an instruction or an approval. Newest on top.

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
