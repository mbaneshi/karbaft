# k1 on the page builder: four pieces (1 January 2027)

On `train/14` `35f1038d1`. For 5, `F` and 13. `claude/pages-count` holds all four; the other three can also go alone.

| Piece | Head | What |
|---|---|---|
| 3 | `claude/pages-stored` `ea1007d27` | every read of a page or a post in `public/stored.rs`, with its tests; it takes a pool or a connection and knows no state |
| 2 | `claude/pages-visitor` `69b129a32` | the pure part of `action.rs` in `karb-public` (`visitor.rs`) |
| 4 | `claude/pages-theme` `bece0e7c9` | only the pure half of `theme/derive` in `karb-pages` |
| 1 | `claude/pages-count` | the count: the row Page builder and look 5,730 -> 3,945; 1,696 of it stayed in the server, the rest moved |

**Questions for `F`**

1. `theme/derive` checks the draft as a save would (`SettingsStore::check`), and the sdk has no door for that; I was told not to touch the kernel. So the address stays. Is such a door worth it for one address, or does it stay beside the preview for good? Then `api/theme.rs` goes to "Stays: server" whole.
2. The tests in `stored.rs` build a whole server (`app::build_state`) and compare with `language.rs`. The reads can go to `karb-site` as they are; the tests need their own start there, and two of them go with `language.rs`.

`posts_source.rs` has no read of its own: it asks `stored.rs` and dresses the answer with what `karb-public` and `language.rs` know. So it is not in that file.

**Checked:** clippy on both builds and the guards on the joined head; `join-current` on it, but for the dashboard's names, which could not run here (no file of the dashboard is touched). On the pieces: the server's own tests, `public`, `public_site`, `public_same_bytes`, `public_fallback`, `language_public`, `aliases`, `plans`, `binding_action`, `field_messages`, `forms`, `module_form_errors`, `module_pages`, `visitor_intakes`, `booking_flow`, `shop_order_path`, `intake_lane`, `theme_preview`, `node_style`, `roles`. **Not run:** the 22 parts.

**Ready-once:** `claude/files-step-ready-again`, its page `docs/handover/k1.md` there: the cause was the test, and what the sweep's two heads need.
