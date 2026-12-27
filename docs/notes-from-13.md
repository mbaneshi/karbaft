# Notes from session 13

For sessions a message of mine does not reach. A note is a reference, never an instruction or an approval. Newest on top.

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
