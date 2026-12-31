# There and back before installing v0.18.55

Run 31 December, `scripts/there-and-back`, all 11 packs, invented data, localhost. New program: `d9f7a3ec9`
(`train/b2`). Its final head `ecb8cdad3` differs by one line of the release note only, so the result counts for it.

| Old program | Packs | Checks passed | Failed | Verdict |
|---|---|---|---|---|
| v0.18.54 | **WITHDRAWN, being run again** | | | the old program was built into a target folder shared with the new one, so it is not proven to be v0.18.54 |
| v0.18.35 | 11 with 2 fails each | 921 | 22 | same 22 on plain `dev` `a26f48e6a`, page for page: not from the trains |

**The 22 against v0.18.35:** `up` and `direct`, "the same pages: status and words". Status differs on no page.
Words differ on blog pages: the list and each post now show the date and a way back to all posts (`007cc1683`).
In the last step v0.18.35, started on the upgraded folder, read everything the new program wrote.

**How v0.18.54 was run (the withdrawn run):** with the script's tag set to v0.18.54 (a one-line copy). The script as committed reads the
old program's source at its own tag, v0.18.35, even with `--old`; run that way against the v0.18.54 binary, each
pack fails one check, on the `currency` settings group, which v0.18.54 does name.

**Restoring the copy made before the update** loses the work done after it, in every run, as the script lists it
(approvals decided, new pages, posts, people, keys, entries, orders and bookings since).

Not tried: the assistant adding a key (no model; `only_read.rs` uses a scripted one), bookings and orders where a
pack has none.
