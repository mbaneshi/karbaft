# Handover: the compact form's field list on line A (picked, tested, one guard red)

For session 5; questions about the two commits go to modular, who wrote them.
Branch `claude/form-fields-on-look`, on line A's head `claude/look-on-v0.18.39` at `c5a379876`.
An earlier rehearsal on the train, `claude/form-fields-on-v0.18.39`, is replaced by this one and can go.

## What is here

`95e52e43a` and `ece3a9b13` (from `claude/form-fields-as-blocks`) picked onto line A, as `187f1427` and `1739220c`. Nothing else is changed.

## The places that conflicted

Three files in the first commit; the second applied clean.

| File | What conflicted | How it was settled |
|---|---|---|
| `crates/server/src/public.rs` | the commit's `form` arm stood before a `palettes` arm that line A does not have | only the `form` arm was taken |
| `crates/server/src/public.rs` | `lists_fields` stood before `rails`; on line A `layout_attrs` stands there | `lists_fields` put before `layout_attrs`, both kept whole |
| `web/dashboard/src/lib/messages/{en,pt}/server-names.json` | both sides add names at the end; the commit also carried «یکی پس از دیگری», a name line A does not have | the commit's seven names added, that one left out |

## What ran, on this branch, with CI's CARGO_PROFILE_* and Node 26.15.1

`cargo fmt --all --check`: clean.
`cargo test -p karb-server --no-fail-fast --test forms --test changesets_api --test catalogue_snapshots --test english_names --test portuguese --test names_list --test boundary_ratchet --test api_contract`: all green.
`cargo test -p karb-core --no-fail-fast` and `cargo test -p karb-module-blocks`: 101 result lines ok, ONE RED:

- `the_kernel_circle_may_only_shrink` (`crates/core/tests/architecture.rs:699`): 18016 kernel lines lie in a circle of areas, 17987 are listed. The 29 more are exactly this commit's own lines in `crates/core/src/site/blocks.rs` (19) and `page.rs` (10), the same +29 its `crates/core/line-budget/670-form-fields.txt` claims. The guard is younger than the commit. Not repaired: the choice is between moving the check of the field list out of the circle and raising a number that may only fall, and that is not mine.

## Not done

- FD-72 is not built. Line A already has the way: `crates/core/src/stored_shapes.rs` holds `WRITES_LOOK`, `refuse_unwritten` (the save gate, called from `entity/mod.rs`), `hide_unwritten` (the command schemas) and the help text for the assistant. The form's `fields` should join that list, not get a switch of its own. It adds kernel lines in the same circle, so it waits for the answer to the red guard above.
- No test yet that a form saved today looks and posts exactly as before, and none for the consent line and the privacy link.
- No pictures before and after at 360 and 1280.
- Not run: the rest of the server's tests, the public browser suite (`web/dashboard/e2e-site/form-fields.spec.ts` came with the second commit), clippy.
