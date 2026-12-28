# Handover: the compact form's field list on train/v0.18.39 (prepared, not finished)

For session 5. Branch `claude/form-fields-on-v0.18.39`, on `train/v0.18.39` at `059008661`.

## What is here

`95e52e43a` and `ece3a9b13` (from `claude/form-fields-as-blocks`, written by modular) picked onto the train head, as `93ead409` and `38b6fd56`. Nothing else is changed yet.

## The places that conflicted, and will again on the head of line A

The two commits were written on a line that has blocks this train does not have (`badge`, `palettes`, the `rails` function). Four files conflicted in the first commit; the second applied clean.

| File | What conflicted | How it was settled here |
|---|---|---|
| `crates/server/src/public.rs` | the list of `StyleUse::Primitive` arms: the commit's `form` arm stood between `badge` and `palettes` | only the `form` arm was taken |
| `crates/server/src/public.rs` | `lists_fields` stood before `rails` | only `lists_fields` was taken |
| `crates/server/src/style.rs` | the `form_fields` rules stood before the `badge` rules | only `form_fields` and its comment were taken |
| `web/dashboard/src/lib/messages/{en,pt}/server-names.json` | both sides add names at the end of the file; the commit also put a comma after «یکی پس از دیگری», a name this train does not have | the train's names kept, the commit's seven names added after them |

On the head of line A the same four places conflict the other way round (the neighbours are there), so there the commits should apply as modular wrote them; this branch is then only a rehearsal.

## Not done, and not checked

- NOT BUILT AND NOT TESTED: no cargo ran on this branch. The machine was running the version checks, and a second cargo stops them.
- The generated files the first commit carries were merged by git, not made again on this base: `crates/core/tests/fixtures/schemas.json`, `crates/server/tests/fixtures/golden/catalogue.json`. They must be written again here and compared.
- FD-72 is not built: `fields` must be read and drawn and not writable in the first release. `crates/core/src/stored_shapes.rs` has that switch for the place keys only (`WRITES_PLACE_KEYS`, `refuse_place_writes`); the form's field list needs the same gate, the same cut in the editor's schema and in what the assistant is told. A question for modular or F before it is written: one switch per stored shape, or one list of shapes behind one switch.
- No test yet that a form saved today looks and posts exactly as before, and none for the consent line and the privacy link.
- No pictures before and after at 360 and 1280.
