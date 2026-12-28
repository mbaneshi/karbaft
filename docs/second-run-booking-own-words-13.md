# Second run of `refactor/booking-own-words`

## Third look: aee44aba4 (28 December, 06:00): GREEN

- The `??` is gone. In a build with leads only, `booking_absent` and `every_word_asked` pass, and so they do in the default build.
- Default build: every server suite, run in two parts because my own 25-minute limit stopped the first (1,610 and 390 passed), booking and shop 281, doc tests: 0 failed. clippy with warnings as errors on server and booking, and fmt: clean. The kernel did not change since b5060c77f, so its suite was not repeated.
- My planted fault (`bk_off` taken out of the server's words): `every_word_asked` turns red in the leads-only build and names the word, the language and the template.
- **What the test leaves out is small.** 111 words have no text in the leads-only build; all belong to booking's or shop's own pages. In that build every booking address, GET and POST, in five language forms, 60 times each, showed no `??`; the handlers stop at the closed page before they reach their own words. A real salon site, made with the full build and then served by the leads-only one: no `??` on any linked page, and the booking block says booking is not available right now.
- Still open, small: the test does not ask for Arabic. The four words that matter have it. A handler that one day speaks before it checks the module would not be seen by `every_word_asked`.
- Merges cleanly with dev and with train/v0.18.36 as of 05:47 (text only; the join was not built).

---
Earlier, on b5060c77f:

28 December 2026, 04:16 Tehran, session 13, not the author. Commit b5060c77f, on `dev` b812767b8. (4797bc425 after it changes no file.) One container, one run each.

**No word changed, and every test is green. But not ready for `dev` yet: in a program built without booking, booking's addresses now show `?? ?? ??` to a visitor.**

## To repair before it goes in

`/b/cancel/...`, `/b/.../done/...`, `/ticket/...` and `/code/...` are always wired into the server, and answer "booking is not available" when the module is not there. Those words now
live in the module, so a build without it has none.

| Build with `--no-default-features --features leads` | page text, status 404 both times |
|---|---|
| `dev` b812767b8 | نوبت‌دهی در دسترس نیست / این بخش نوبت‌دهی بسته شده یا وجود ندارد. / بازگشت به صفحهٔ اصلی |
| b5060c77f | ?? ?? ?? |

It concerns every site whose program was built without booking. A site that has booking and only switched it off is not affected.
(Corrected: this said karbaft.ir runs such a build. It does not: session 5 says it is built with leads, appointments, shop, licenses, journeys, redirects, seo, aliases and content. The sentence in `CLAUDE.md` is out of date.)
Red test, ready to take: `docs/measurements/booking-own-words-second-run/booking_absent.rs` (put it in `crates/server/tests/`, run with the features above; green on `dev`, red here).
Two ways, the author's choice: wire the routes only when the module is built, so that the ordinary not-found page answers; or keep the closing words in the server. The first
also takes a tie away. I have not tried either.

## Your two questions

- **Is the comparison real? Yes.** Recorded again on b812767b8, in its own folder and build: 1,124 lines, the same as the fixture except the header with the folder.
  A second way agrees: all 3,371 literals in key shape from both sides, asked in four languages on both builds: 1,125 answers, byte for byte equal.
  The fixture leaves out 13 words that only the Portuguese table has (`alert_*`, `ba_*`, `contact_*`, `gallery`); unchanged too. It holds three keys that are none (`ar`, `en`, `pt`, answered `??`); harmless.
- **One changed word: red, but it does not name the key.** It prints both whole lists, 137 KB. The same for a Portuguese text taken out. Comparing line by line and printing only the lines
  that differ would do it.
- Small: the fixture's header starts with `~`, which the program never writes. So the guard "both sides built from the same folder" can never fire against this fixture.
  The other guard (old shape of the kernel's table) works by itself.

## What ran

| | |
|---|---|
| `cargo test -p karb-core` | 1,247 passed, 0 failed, 2 ignored (88 programs) |
| appointments and shop, whole | 281 passed, 0 failed |
| `cargo test -p karb-server`, whole, default features | 1,828 passed, 0 failed, 2 ignored (186 programs) |
| clippy on the four crates with `-D warnings`, fmt | clean |
| Planted: a changed word; a missing Portuguese text | both red |
| Lines naming booking in the server; with `bk_` | 549 to 390; 168 to 27: as the author says |

Joins cleanly with `refactor/page-builder-ties` and `local/module-ties`; conflicts with `claude/lane-c-any-country` in `shop/src/order_pages.rs` and `server/src/wording_pt.rs`, as announced.
No migration, nothing stored in a new shape: the previous version is not affected (FD-72).

Not run: feature sets other than default and `leads`; a browser; the Mac.
