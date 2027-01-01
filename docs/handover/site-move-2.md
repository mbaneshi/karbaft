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
