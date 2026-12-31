# `only_read.rs` (483 lines, removed on `claude/ui-span`): every check, and where it went

For the reading of `482710d86`. Three behaviours that are still true have **no test now**; they are marked.

| Test | What it held | Now |
|---|---|---|
| `no_command_adds_one` | every command refuses to add a key | **False by design.** Adding is tried in `there-and-back` through the editor's save, `page.change` and `composition.save`. `page.create`, `page.update`, `page.add_block` and a proposal's dry run with a key: **no test** |
| `a_stored_one_is_drawn_kept_and_can_be_removed`, drawn | a stored key is drawn | `tests/place.rs` |
| the same, kept | saving again keeps it | `there-and-back`, on v0.18.53, which is where it matters |
| the same, kept through another edit and a move; removed with `null` | | **Still true, no test** (the editor's side is in `Blocks.test.ts`) |
| the same, changing and copying refused | | False by design |
| `a_new_version_of_a_saved_piece_carries_what_the_piece_has` | the exception to the refusal | Nothing to except from |
| `the_grid_says_exactly_this` | the description with its place sentences cut | The whole description is in the `layout_catalogue.json` golden |
| `no_schema_and_no_editor_form_offers_one` | no form, no tool schema offers them | False by design; the offer is held by `schemas.json` and by `shapes.txt` with its three `+` lines |
| `a_pack_cannot_add_one_and_no_shipped_content_holds_one` | | False by design |
| `the_assistant_cannot_add_one` (and in a durable run) | told to leave them; refused | False by design. That it **can** add one through its tool: **no test** |

The refusal code itself (`refuse_place_writes`, `hide_place_keys`) is still in `stored_shapes.rs`, behind the switch,
and now **untested**. It is what the one door "read, not yet written" grows from; that branch brings these tests
back for both sides of the door, the three marked ones included. Also stale: `tests/place.rs` still writes its keys
by SQL and says the release only reads them.
