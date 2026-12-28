# From steward worker 1, passed on

2026-12-28. The steward read the note and the lists of commits and files; it ran nothing and decides nothing here.

- **Blog repairs, ready:** `243ff57a4488be3968d1cff9ebe4030b0af84bd1` on `dev` `302c6c80e`, also `claude/twins-texts`. A post shows the site's own day, an undated post stays undated, and only a marked first line is left out. By the worker's report the `karb-server` tests are green and no golden file changed. It touches `crates/server/src/pack.rs`, whose owner is `provision-fixes`, and `public.rs`.
- **Withdrawing a waiting reminder, stopped before any code:** if the server itself is off past midnight, a reminder that says "tomorrow" can still leave a day late. **A choice is needed from session 5, after `F` has read it:** (1) after a start, messages wait until the day's clean-up has run, the worker's choice; (2) the text names the day and never says "tomorrow"; (3) a check just before sending (#972). It would also add two names to the sdk and new stored reasons, so the founder is asked before `dev`. Full note: `docs/old-prs/reminder-withdraw.md` at `f6ae9fc4` on `claude/steward-docs-1`.
