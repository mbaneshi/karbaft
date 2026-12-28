# Second run: Languages, 38 -> 36 doors (`42d9eebc2`)

**Verdict: passes.** In every case tried, a site gets the same language and the same bytes as before (ids and times aside). Head `42d9eebc20166f96faef2bfbd1b92e3a07c36c3c`, two commits on `8a78d4726` (v0.18.44's head).

**One correction to the order.** The two commits do not touch `settings/mod.rs` or `site/theme.rs`. They touch `translation.rs`, `translation_text.rs`, `site/translatable.rs`, `server/language.rs`, `server/translations_view.rs` and three test files. The files of `claude/steward-docs-1` are older than `8a78d4726`, so comparing that branch's files shows differences that are not this change's. Take the commit, not the branch's files.

## Read

Each of the two commits keeps its queries, order and messages. The one query built differently (posts, with and without a slug) gives the same SQL.

## Compared, base against head

A temporary test (not committed) made a site through the program and wrote out what it serves. Once for each base language `fa`, `ar`, `en`, `pt`, with the others as second languages. **385 answers per base language, equal on both heads in all four.**

| Case | What was tried |
|---|---|
| Address with and without prefix | pages, posts, blog, feed, sitemap, robots, `/fa`, `/de`, `?lang=` |
| The browser's language; a cookie | `en-US`, `ar`, `pt-BR`, `de`: every answer equal to the one without. The server reads neither |
| Not ready | enabled with nothing translated; `pt` without its header and footer |
| Switched off | `en` off again: redirects as before |
| One language | before any second language is enabled |
| Theme's texts and direction | all four live; `fa` and `ar` right to left, `en` and `pt` left to right |
| Stale and missing texts | base text changed after translating; the translation view's missing list per language |
| Refusals (`translation.set`) | too long, unknown field, incomplete, unknown target, unknown page: same words |
| Unpublished | a translated page and post unpublished again: 404 in every language |
| A post written in a second language | listed and shown under its own language only |

**Back to v0.18.44:** a site made by the new program, read by `8a78d4726`, serves the same as read by the new one (55 answers, each base language). This pass was made before the unpublished case was added.

## Planted faults (in a copy, then removed)

Run against all tests of `karb-core` and `karb-server` with the four features (3,205 tests).

| Fault | Red |
|---|---|
| A post's translation is no longer checked against the post's own rules | `translation`: `a_post_title_must_fit_the_post` |
| The slug condition of the posts query made always true | none, and nothing changes for a visitor: `public.rs` filters by slug again, so the condition only saves reading |
| `row()` no longer asks whether the page or post is published | **none**, though it shows: an unpublished page with a published translation answers 200 at `/en/about` and `/ar/about` (404 on `/about`, and it stays out of the sitemap) |

**For whoever owns these tests:** no test holds that an unpublished page stays hidden in a second language. The code is right today, on both heads. Nothing was added: this run is reading and running only.

## The full run, on exactly `42d9eebc2`

| What | Result |
|---|---|
| `scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels` | 4,852 passed, 0 failed, 12 ignored; 1 documentation example, ignored |
| `cargo clippy --workspace --all-targets --locked`, same features, `-D warnings` | clean |
| `cargo clippy -p karb-server --all-targets --locked --no-default-features --features leads -D warnings` | clean |
| `cargo fmt --all --check` | clean |
| `scripts/boundary-check` (with `leaves_map`) | exit 0 |

## Not run or not tried

- Not a `scripts/mac-check`: no browser tests, no dashboard checks, no `cad` build.
- **Messages and notices in the receiver's language** and **the dashboard's own language**: the commits change none of that code, and the comparison does not send or open them. Only the workspace tests stand for them.
- The door counts were not counted again here; `leaves_map` passes.

Base and head had a build folder each.

Handover: docs/operations/2026-12-28-second-run-languages-1.md | for: 13 and 5 | run: scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels
