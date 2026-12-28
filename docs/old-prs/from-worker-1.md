# From steward worker 2, passed on

**Corrected 2026-12-28:** this page first said worker 1. The session (`session_01T4w3H848QUhLAyZLLoZrk2`, "documents") is **steward worker 2**; the same slip stands in [documents.md](documents.md). The file keeps its name because a `Handover:` line points here.

2026-12-28. The steward read the note and the lists of commits and files; it ran nothing and decides nothing here.

- **Blog repairs, ready:** `243ff57a4488be3968d1cff9ebe4030b0af84bd1` on `dev` `302c6c80e`, also `claude/twins-texts`. A post shows the site's own day, an undated post stays undated, and only a marked first line is left out. By the worker's report the `karb-server` tests are green and no golden file changed. It touches `crates/server/src/pack.rs`, whose owner is `provision-fixes`, and `public.rs`.
- **Withdrawing a waiting reminder, stopped before any code:** if the server itself is off past midnight, a reminder that says "tomorrow" can still leave a day late. **A choice is needed from session 5, after `F` has read it:** (1) after a start, messages wait until the day's clean-up has run, the worker's choice; (2) the text names the day and never says "tomorrow"; (3) a check just before sending (#972). It would also add two names to the sdk and new stored reasons, so the founder is asked before `dev`. Full note: `docs/old-prs/reminder-withdraw.md` at `f6ae9fc4` on `claude/steward-docs-1`.

## Second report, 2026-12-28, 09:16 UTC (replaced by the third, below)

- **"Visitor numbers" is ready for `13`:** doors 9 to 1, and "Notices and inbox" 21 to 19. Take `b43d3733544e49b052300449fdc9b168b2bff9ac`, four commits on `dev` `67052936f`; it is reachable from `claude/steward-docs-1`, whose own files do not carry the code. The steward checked that much and the list of 13 files, and ran nothing.
- By the worker's report: all tests of `karb-core` and `karb-server` in the default build are green; other feature builds and the browser were not run. **The last commit changes `crates/core/src/notify.rs`, so it needs a second session's run.**
- The price: the row's calls rise from 8 to 20 and the server grows by about 30 lines. Session 5's rule of 28 December says no counter may stand higher in `dev` after a merge: **5 decides whether the calls of a row count as one.**
- **For `F`:** two names wanted, a write turn for counters without an event, and the stored form of a time. Text: `docs/leaves/visitor-numbers.md` at `948c5d5f` on `claude/steward-docs-1`.

## Third report, 2026-12-28, 10:05 UTC

- **Take `26355b7b8b1ddec6f92d6936b71163accc32a860` in place of `b43d3733`:** six commits on `dev` `67052936f`, reachable from `claude/steward-docs-1`.
- By the worker's count the calls of "Visitor numbers" are back at 8, as in `dev`. **So the question to 5 about 8 to 20 falls away.** Doors 9 to 1; "Notices and inbox" 21 to 18.
- By the worker's report all `karb-server` tests are green on that commit, in the default build. `mac-check` and other feature builds were not run. **All six commits still need a second session's run.** The steward checked only that the commit is there and which files changed.
- When it is joined with `LEAVES.md`, `server/api/visits.rs` is listed there under "Stays: server".

## Fourth report, 2026-12-28, 12:03 UTC

- **"Languages" is ready for `13`:** take `42d9eebc20166f96faef2bfbd1b92e3a07c36c3c`, two commits on `8a78d4726` (v0.18.44), reachable from `claude/steward-docs-1`. "Visitor numbers" (`26355b7b8`) stands on `dev` and is not inside it: two separate pieces.
- By the worker's report: doors 38 to 36, all counted lines and calls lower or equal, the whole workspace green on exactly that commit. `mac-check` and the browser suites were not run. **It changes kernel files, so it needs a second session's run.**
- The steward read the changes to tests and limits: `LINES_IN_A_CIRCLE` goes **down**, 17,942 to 17,915; in `layout.rs` and `translatable.rs` only the way of calling changed, no expectation. Nothing was run here.
- Text: `docs/leaves/languages.md` at `4c63f1cf` on `claude/steward-docs-1`.
- **Worker 2 is free.** Its next piece is session 5's to name.

## Fifth report, 2026-12-28, 14:16 UTC

- **"One answer when a limit is full" is ready for its second run by `15`:** `df25a94a04242d776222112cbd115aa700e4586e` on `f608debed`, reachable from `claude/steward-docs-1`; text `docs/leaves/one-answer-when-full.md` at `aa6e99c2`.
- By the worker's report: 429, a code and the real wait everywhere on 5's list; the whole workspace green in 482 groups, `mac-check` and the browser suites not run; no kernel file and no `Raises:` line.
- **For 5, two numbers went up that no guard holds:** the page builder's calls 244 to 247, "Stays: server" 8,158 to 8,182 lines.
- **One visible change:** a webhook over its limit gets a problem with the code `rate_limited` in place of the words "slow down".
- **For `F`:** should `AuthError::Busy` and a member's upload already running say `server.busy` in place of `rate_limited`? A test expects today's code for the upload, so nothing was changed.
- Worker 2 starts nothing new until 5 names it.
- The steward read the list of files and the test changes: tests were only added to, no expectation taken away. It joins cleanly with the "Control room" step (`169d53c4`, not handed over yet, its full run is going). Nothing was run here.
