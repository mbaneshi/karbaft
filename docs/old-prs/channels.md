# Old pull requests: channels and content

28 December. Verdicts only: nothing joined, built or tested. Compared with `train/v0.18.36` `9ca369a13`
("joins cleanly" and "conflicts" come from a trial merge, not from a build).

| Pull request | Verdict |
|---|---|
| #855 messenger rules in the core | **discard for now**: close, keep the branch until the first customer |
| #893 foreign channels and the owner's Telegram notice | **discard for now**: close, keep the branch until the first customer |
| #1293 ask for a draft, file it as a post | **founder**: the writer now (one new record type, one new table), or after the first customer? Recommended: after |
| #1296 screen for notice addresses | **founder**: should the site tell other systems about new requests now (two new tables), or later? Recommended: later |
| #1368 Instagram token refresh | **discard for now**: close, keep the branch until the first customer |

"Discard for now" means: close the pull request, delete nothing.

## #855 `feat/messenger-v2`

- **A person gains:** nothing yet; no messenger uses it. It is the rule set a foreign chat network needs: opt-in,
  withdrawal, the reply window, and no failover from one chat network to another.
- **Built on:** #839, which is in `dev`. Joins the train cleanly.
- **Stores new:** table `messenger_optin` (core migration, dated before migrations already in `dev`, so it needs
  a new date when taken).
- **Lost if only closed:** nothing today (Bale is the only chat messenger in `dev`). Take it before any second
  chat messenger is switched on: the sender in `dev` falls over from one provider to the next.

## #893 `feat/inbound-alert` (also stands for #850, #854, #881)

- **A person gains:** a message on the owner's Instagram or WhatsApp is announced in their Telegram; with it come
  the Telegram, Instagram and WhatsApp-bridge adapters.
- **Built on:** #854, #850, #881, none in `dev`. The message intake below them (#839, #845, #848) is in `dev`.
  Conflicts on the train in `Cargo.lock` and `app.rs`.
- **Stores new:** no migration. New configuration keys `[[inbound]]` and `[alert.telegram]`. An older program
  refuses keys it does not know, so a site that writes them cannot simply go back a release.
- **Lost if only closed:** nothing in use; the three adapters stay on the branch.

## #1293 `claude/tender-tesla-k25k7k-writer` (also stands for #989)

- **A person gains:** ask for a draft about a product or a service, have its numbers checked against the records,
  and get an unpublished post to read.
- **Built on:** #989 (not in `dev`), #997 and #958 (both in `dev`). Conflicts on the train in six files: content
  `lib.rs` and `tests.rs`, server `app.rs` and `lib.rs`, `h0_safety.rs`, `kernel_invariants.rs`.
- **Stores new:** record type `draft_request` (kept 90 days), table `content_post_note`. `content` is off in every
  production build.
- **A part that needs neither a migration nor the other branch:** marking FAQ questions and answers, and service
  fields, as readable by assistants (`x-agent` in `faq/src/lib.rs` and `appointments/src/model.rs`, with their lines
  in the two review lists). It widens what an assistant reads, so it wants its own yes. The product fields are
  already marked in `dev`.

## #1296 `claude/tender-tesla-k25k7k-noticescreen` (also stands for #1068)

- **A person gains:** add an address to be told about new requests, see the last delivery, send a test, switch off,
  all without a command line.
- **Built on:** #1068 (not in `dev`), which is on #1023 (in `dev`). Conflicts on the train in `server/src/lib.rs`
  and `kernel_invariants.rs`.
- **Stores new:** tables `mcp_notice` and `mcp_delivery`, a signing secret per address. `mcp` is off in every
  production build.
- **A part that needs neither a migration nor the other branch:** none for a person; the screen has nothing to call
  without #1068.

## #1368 `feat/instagram-token-refresh` (also stands for #1366)

- **A person gains:** the Instagram sign-in is renewed before its 60 days end. Nothing schedules it yet (that was
  the held #1364).
- **Built on:** #1366 and the Telegram adapter, neither in `dev`. Conflicts on the train in `Cargo.lock`.
- **Stores new:** a state file beside the key file. No migration.
- **To decide before taking it:** there are two Instagram adapters, `providers/instagram` in #893 and
  `providers/meta` here. Choose one; the other should not come in.

## For the owner of the four shared files

Nothing here needs a line now. If taken later, #893 and #1293 both add lines in `server/src/app.rs`.

## Not checked

No build or test was run, and no provider was called.
