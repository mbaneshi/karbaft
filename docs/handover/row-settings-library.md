# Row "Page builder and look", stored settings and library: what goes now

Read, not built or run, on `train/2` `206476e48`: `site/{theme,chrome,library}.rs`, `settings/{layout,site}.rs`, `pages_cli.rs`, `header_ui.rs`, `phone_ui.rs` (about 2,500 lines). "?" marks what I am unsure of.

**Shared program, not a module** (as `LEAVES.md` says): no feature, no switch of its own; every group is registered on every site. The `layout` setting is not a module switch: off, it closes adding containers and saving pieces, and what is stored still draws. `header` and `phone` off: the page is as without them.

| Order | Lines | What | Needs |
|---|---|---|---|
| now | 63 | `settings/layout.rs`, `header_ui.rs` | the new crate (below); no new door, `public.rs` untouched (`header_ui.rs` stays as one `pub use`) |
| now | 679 | `site/theme.rs`: it names only `FieldErrors`, `SettingsGroup` (both in the sdk) and `karb-theme`; no kernel code outside it names its types | the same crate; import lines in about ten server files, **one in `public.rs`** (r1's in F's map; still held ?); its core tests move or dev-depend on the crate |
| with the drawing | 136 | `phone_ui.rs` | `public.rs` calls `phone.bar()`, which uses the server's `language::localize` |
| after the tree | 867 | `chrome.rs` (block props, `Node`), `library.rs` (pieces, `page`, blocks) | and: `translation.rs` names `ChromeSettings`; `changeset.rs` calls `library`; `library` uses the entity store |
| after the tree | 675 | `pages_cli.rs` (`page.change`'s ops, `Page`) | a way for a tool to run beside the server: it takes `AppState`, reads `site_page`, runs commands as the system |
| after its callers | 81 | `settings/site.rs` | the kernel's `translation.rs` and `notify.rs` name `SiteSettings`: they leave first, or get a kernel contract (none exists) |

**The new crate.** No shared program crate exists. Making the first is its own yes, and `leaves_map.rs` lists the crates it reads (whether it must list this one ?).

**Doors.** `m.settings` and `read.settings` are there; the pure move uses neither: `app.rs` keeps its `registry.register::<..>()` lines. Registering through the module door later needs more:
- A group is named for its owner. `theme`, `chrome`, `layout`, `header`, `phone` would each need a kept-name entry beside `work`/`task_rules` (a kernel change); `site` is the id of today's built-in part.
- Module groups are registered after the server's, so the order of the groups in the settings schema would change.
- Saving stays `settings.update`. No other write door is needed by these files.

**Stored shapes: not a byte.** Move the types as they are: `GROUP` names `site`, `theme`, `chrome`, `layout`, `header`, `phone`; field names and serde attributes; `upgrade`, `check`, `AUDIT_VALUES`, theme's `TOLERANT_READ` and `LATER_KEYS`. Rows in `settings`, `revisions`, the event log, theme's document versions and `site_composition` go by these names, not by Rust paths. No migration is added or moved. The upgrade path is each type's `upgrade` (it moves with the type) and the migrations already in core. Held by `names_list` (`names.txt`, `shapes.txt`), `upgrade_fixture`, `there-and-back`: not run here. A log warning's target would follow the new path (?).
