# Move 2: the pages and posts are karb-site's (base: claude/site-move-1 016e6799e, dev 77edea2d1 taken in)

For F2. Rulings: `docs/answers.md` on `claude/f-answers`, 1 January 09:45, 09:46 and 10:14 UTC.

**What moved.** `core/src/site/{change,library,post,reads}.rs`, `module.toml`, the module `SiteModule`,
`changeset_op.rs` and `translation.rs` to `crates/site`. `page.rs`, `source.rs`, `action.rs` stay, with a small
`site/mod.rs` that names them and `karb-tree`'s parts. A move: no migration, no stored shape, stored name, address
or permission meant to change. No `sdk` name. Server, engine and packs depend on the library.

**Opened for `karb-site`.** Three functions, F's list: `delete_in`, `EntityStore::begin`, `::update`. The first
commit also opened two of `SettingsStore`; F said no (10:59 UTC) and they are gone from the kernel. `translation.rs`
asks `SiteSettings` and `ChromeSettings` themselves for their default and schema, so `karb-pages` is a dependency of
`karb-site`. The translation commands no longer take the settings store.
`crates/site/tests/translation_groups.rs` holds the answers for both groups; it passed on the code before this change.

**Read these.**
- `crates/site/src/store/`: every statement. The SQL text is as it stood; the functions around it are new.
- `debt_guard.rs`: `OPENED_FOR_SITE` (10 lines), `SITE_TABLES` (written), `SITE_ONLY_READS`. The scan of callers now
  joins a method call to its receiver's line, so `store.update(` is seen.
- `LEAVES.md`: `core/site/mod.rs` and `page.rs` stay counted in "Page builder and look", as before.

**Guard lists that named the old files**: `error_words`, `PAGE_BUILDER_TIES` (the `translation.rs` line is gone;
`lib.rs` 4 to 3).

**Seen, not done.** `docs/architecture/refusals.md` names `core/src/site/library.rs`: the file is now
`crates/site/src/library.rs`, and the repair it waits for (`composition.immutable` answers 500) is open.

**Run.** `cargo test -p karb-site -p karb-core && scripts/boundary-check`

## The head for the queue (`claude/site-queue`)

Move 2 with `claude/pages-count` d670d50bc and dev 15a343399 (`karb-plans`).

**One conflict in code, `server/src/public/blog.rs`.** `pages-count` moved the reads of a stored page or post, and their
test `posts_bounded_tests`, to `server/public/stored.rs`; move 2 had changed only import paths in those lines. Resolved:
`stored.rs` stays as `pages-count` put it, with move 2's paths (`karb_site::Post`, `karb_site::newest_first`,
`karb_site::SiteModule`). `blog.rs` drops the moved blocks.

**Lists.** `OTHER_CRATES` (`architecture.rs`) and `CRATES` (`leaves_map.rs`) hold both new crates: 25 each.

## The stored reads go too (`claude/site-last`, on `train/17` `cd98c3f58`)

For F2. Rulings: 1 January 2027, 09:45, 11:11 and 12:54 UTC.

**What moved.** `server/public/stored.rs` to `crates/site/src/store/stored.rs` (`karb_site::stored`): the same
functions and SQL, `pub` instead of `pub(crate)`, no `sdk` name and nothing new opened in the kernel. A stored post
that does not read is still skipped with a warning; the log line now carries `karb_site` as its origin.

**Its five tests.** `one_post_by_slug_is_the_one_the_whole_list_gave` and
`the_newest_n_are_the_first_n_of_the_whole_list` are in `crates/site/tests/posts_bounded.rs`. The other three call
`language::translated_*`, which is still the server's, so they stay in `server/src/public/tests.rs` until it goes.
Their fixtures and the start of the database are `crates/site/tests/common/mod.rs`, used by these two files and by
`tests/changeset.rs`. The three now start a database with `SiteModule` and no longer a whole server.

**Guards that read the file by path** follow it: `core/tests/node.rs`, `server/tests/binding_action.rs`.

**Counts.** `theme.rs` (both addresses) and `api/views.rs` are under "Stays: server". "Page builder and look": 1,244 -> 590
lines, 19 -> 15 doors. "Languages": doors 9 -> 10. The function `public::stored` of `frame.rs` had the name of the removed
module, so the count had not seen that `language.rs` asks it. Nothing new is asked.

**Second head: the two reads of the piece library** (12:54). `GET /v1/compositions/shipped` and `.../{type}/uses`
are `karb-site`'s (`addresses.rs`); `adopt` stays until the change sets go. Compared before and after as signed out,
admin and a role without rights, five methods: the one difference is `Cache-Control: no-store` on the 200 answers,
which the kernel gives every address of a signed-in person (F, 09:19, Q9; it wants a line in the release note). As at
every such address, a query key given twice is now refused.

**Not in this head** (`LEAVES.md` has F's sentence). `posts_source.rs` waits for `language::translated_newest_on`.
`adopt` and `api/changesets.rs` wait together: for the four addresses besides the preview, the ruling of 09:45 names
`karb-pages`, written before the change sets went to `karb-site` (09:46); `karb-site` depends on `karb-pages`, so
`karb-pages` cannot call them. `F` has to say where they go.

**Run.** `cargo test -p karb-site`

## The rest of "Languages" and `site.posts` (`claude/site-langs`, on `train/18` `32abb9821`)

For F2. Rulings: 1 January 2027, 12:54, 13:32 and 14:02 UTC. Moved to `karb-site`: the translator's view with its
address and `missing`, the reading half of `server/language.rs` (`language.rs`, `store/language.rs`) and
`posts_source.rs`. The three tests of the translated posts are `crates/site/tests/posts_translated.rs`.

**What answers differently.** Only `GET /v1/translations/...` and the two reads of the piece library: `no-store`; a
query key given twice is refused; an unknown language is 422 `translation.lang_off` (403 without the right) and no
longer a plain-text 400; the text of the 400 for bytes that are no UTF-8 lost "Invalid URL: ". The dashboard asks only
for `ar` and `en` and branches on no status, so a person reads the same sentence as before.

**Not moved.** `adopt` and the change sets over HTTP: `LEAVES.md` says why.

**Run.** `cargo test -p karb-site`

