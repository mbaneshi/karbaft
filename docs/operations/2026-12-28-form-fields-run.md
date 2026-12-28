# The compact form's field list, read only: what is on the branch and what was run

For session 5. Branch `claude/form-fields-on-line-a`, on the repaired line A, `claude/line-a-look-2` at `310e69826` (the repair is `01ed37cf2`).
It replaces `claude/form-fields-on-look` and `claude/form-fields-on-v0.18.39`, which can go.

## Five lines

1. What produced the debt: the field list was written with three write-time rules inside the kernel, 29 lines in the circle of areas, and with nothing that kept an older program from meeting a list it cannot read.
2. What still produces it: nothing in this branch. The three rules wait in `95e52e43a` for the release that writes.
3. How the cause is gone: a list is only read in its first release, so no door reaches those rules and they are not here; the list joins the look's one switch (`WRITES_LOOK`) instead of getting its own.
4. What stops its return by itself: `only_read.rs` `a_form_s_field_list_is_only_read` (adding and changing refused, a stored one drawn, kept, removable, offered nowhere) and `the_kernel_circle_may_only_shrink`, green at the repaired line A's 17,942, which is `dev`'s number.
5. What is measurably better: 0 kernel lines in the circle instead of 29; 37 kernel lines in all, outside it, with their claim.

## What is on it

| Commit | What |
|---|---|
| `feat(forms): the compact form draws a stored list of fields…` | `95e52e43a` (modular) picked, without `check_fields`, the variant rule in `page.rs`, their test and their three messages |
| `fix(forms): the closed line of a sample site fits a one-bar form` | `ece3a9b13` (modular) picked, unchanged |
| `feat(forms): the field list is only read in its first release (FD-72)` | the gate, the tests, the document, the pictures |

Conflicts in the first pick: `crates/server/src/public.rs` twice (the `form` arm stood before a `palettes` arm, `lists_fields` before `rails`; line A orders both otherwise) and the two `server-names.json` files (both sides add names at the end). The commit's own additions were kept, nothing of line A changed.

## Could the 29 lines stand in modules/blocks?

Not as they were: the three rules give their own error codes, a JSON Schema cannot, and a block type has no check a module can fill; adding one is a new way to register. They are not needed in the release that only reads, so they are left out instead of moved. With them gone the pick changes no kernel file.

What an older program does with a list: v0.18.40 and every release before this one leave that whole form out of the public page (its props fail their schema) and refuse to save the page. `docs/architecture/STORED_SHAPES.md` has the section.

## Counted on this tree

- Kernel lines in a circle: 17,942, as the repaired line A and as `dev` (`cargo test -p karb-core --test architecture the_kernel_circle_may_only_shrink`, green without a raise of its own).
- Kernel lines in all: +37, all in `crates/core/src/stored_shapes.rs`; one line of `crates/core/src/site/blocks.rs` is replaced. Claim: `crates/core/line-budget/670-form-fields-read-only.txt`.
- `scripts/boundary-check` and `scripts/boundary-rises`: both exit 0.

## Every changed test and golden file, in line A's two groups

### Expects less

None.

### A list or count of known names grows, or an example changes

`crates/server/tests/shapes_allowed.txt`: one `+` line, `block form.fields*` (read here, written by nothing here), for the 16 stored shapes of the list that `names_list` names. `names.txt` is unchanged: the list brings no command, record, block, variant or style key.

`crates/server/tests/fixtures/golden/catalogue.json` and `crates/core/tests/fixtures/schemas.json` are the repaired line A's files unchanged, and their tests are green: nothing served names the list.

### Additions only

| File | What was added |
|---|---|
| `server/tests/forms.rs` | `a_form_lists_its_fields_and_always_asks_for_consent` (modular's), `a_form_without_a_field_list_is_drawn_as_before`, `the_consent_line_and_the_privacy_link_stay_whatever_a_form_lists`, and the helper `form_of`. No existing test or helper is touched |
| `server/tests/only_read.rs` | `a_form_s_field_list_is_only_read` (beside the repair's `every_offered_block_can_be_stored`, both kept) |
| `server/tests/fixtures/golden/form_default.html`, `form_compact.html` | new: the two forms without a list, written by the same test on `962c064eb`, the commit before the list. Line A's program code did not change from there to `2e45b8764`, and the repair does not touch the form |
| `web/dashboard/e2e-site/form-fields.spec.ts` | new (modular's); its page is put into the row with `makeStoredPage`, since no door writes a list |

### Tests that switch writing on, and where the shipped state is covered

| Test | Writing off covered by |
|---|---|
| `forms.rs` `a_form_lists_its_fields_and_always_asks_for_consent` | `only_read.rs` `a_form_s_field_list_is_only_read`: a stored list is drawn in its order |
| `forms.rs` `the_consent_line_and_the_privacy_link_stay_whatever_a_form_lists` | the same; `forms.rs` `compact_form_markup` (untouched) for a form without a list |

## What was run, CI's CARGO_PROFILE_*, Node 26.15.1, a fresh build

On this branch as it stood on the repair `01ed37cf2`, before the one line in `shapes_allowed.txt`:

- `scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels`: 4,874 passed, 1 failed, 12 ignored. The one red was `names_list` `the_stored_shapes_are_read_by_the_release_a_site_goes_back_to`, naming the list's 16 shapes.
- `cargo fmt --all --check` clean; `scripts/boundary-check` and `scripts/boundary-rises` exit 0.
- Dashboard: `pnpm check` 0 errors, `pnpm test` 1,953 of 1,953 there; 1,954 of 1,954 on this head.

On this head, after that line and on `310e69826` (which adds a dashboard test and a page to `28ad2721c`, no Rust file):

- `scripts/ci-test --workspace --locked` with the same features, `--test names_list --test only_read --test forms --test architecture`: 52 passed, 0 failed.
- The whole workspace was NOT run again after the one-line change to `shapes_allowed.txt`, a file only `names_list` reads.

Earlier, on `2e45b8764` and unchanged since: `cargo clippy -p karb-core -p karb-server -p karb-module-blocks --all-targets --locked -- -D warnings` clean, and `e2e-site/form-fields.spec.ts` 4 passed with the program built from that tree and a local Chromium, not in the Playwright image.

NOT run: the two whole browser suites, the other clippy builds, `scripts/there-and-back`.

## Counted with the leaves guard of v0.18.43

Row "Page builder and look" of `docs/architecture/LEAVES.md`, in a throwaway join with `a57308b07` (how it was counted: the page of line A, `2026-12-28-line-a-look-run.md`): the repaired line A has 19,623 lines and 96 doors; with the form fields 19,640 and 97. So the form fields add 17 lines and 1 door. No `Raises:` line and nothing made smaller for it.

## Pictures for the founder

`docs/operations/2026-12-28-form-fields/`, the karbaft brand, phone (360) and desktop (1280), drawn by the program built from `de5db2ac`:

| | 360 | 1280 |
|---|---|---|
| Before: the compact form as it is today | `form-before-360.png` | `form-before-1280.png` |
| After: a list, stacked (name, phone, message) | `form-after-stacked-360.png` | `form-after-stacked-1280.png` |
| After: a list, one bar (name, phone, button) | `form-after-bar-360.png` | `form-after-bar-1280.png` |
| A refused send, stacked | `form-after-stacked-refused-360.png` | `form-after-stacked-refused-1280.png` |
| A refused send, one bar | `form-after-bar-refused-360.png` | `form-after-bar-refused-1280.png` |

| A required field left empty, stacked | `form-after-stacked-required-360.png` | `form-after-stacked-required-1280.png` |
| A required field left empty, one bar | `form-after-bar-required-360.png` | `form-after-bar-required-1280.png` |
| Dark theme, stacked | `form-after-stacked-dark-360.png` | `form-after-stacked-dark-1280.png` |
| Dark theme, one bar | `form-after-bar-dark-360.png` | `form-after-bar-dark-1280.png` |
| Dark theme, a refused send, stacked | `form-after-stacked-dark-refused-360.png` | `form-after-stacked-dark-refused-1280.png` |
| Dark theme, a refused send, one bar | `form-after-bar-dark-refused-360.png` | `form-after-bar-dark-refused-1280.png` |

The required pictures: the theme has NO mark of its own for a required field (no star, no word beside the label). Name and phone carry the browser's `required`, and a browser stops an empty send with its own bubble, which is no part of a page. What a person sees from the page is the server's line: for the picture the browser's check is switched off, the name is left empty and the form is sent; the line «این خانه نباید خالی باشد.» stands under the name, which has the red border and the focus, and the phone that was typed is kept. Whether a required field should carry a mark before it is sent is a question, not built here.

The refused pictures: the name is typed, the keyboard goes to the phone with Tab, "12" is typed, consent is ticked and the form is sent. The server refuses it: the error line stands under the phone, the phone has the red border and the keyboard's focus ring, and what was typed is kept. Name and phone are required fields; the browser's own bubble for an empty required field is not part of a page and is in no picture.

## After the second look (session 2), as commits of their own on `a5ebbb4ca`

- `de5db2ac` `fix(forms)`: the bar's button was 44 px against 46.8 for the fields (88 against 93 at twice the pixels): it takes the fields' block padding and both are 46.8. The refused picture showed one thing more: an error line under a field made the row taller and the button, held to the row's bottom, dropped below the fields. While a field of the bar carries an error line and the form is at least 36rem wide, the button stands beside the fields. Only the rules of a form that lists its fields. `form-fields.spec.ts` asks for both.
- The commit after it: this page and the ten pictures (the six earlier ones drawn again, four new).
- The commit after that, `fix(forms): a form with a field list keeps its width…`, after session 7's question: `de5db2ac` had made the form its own size container, and in a horizontal stack or a centred box such a form has no width of its own: it was 42 px wide, bar and stacked, at 360 and at 1280. The form is no size container any more; from the tablet width up the button of a refused bar is held to the top of its row, on a phone nothing changes. `form-fields.spec.ts` keeps the check as a test (a bar, a stacked list and a form without a list, in a row and in a centred box, at both widths): 6 of 6 with a local Chromium. The ten pictures, drawn again, are the same to the byte.
- What it costs: in a narrow column of a wide screen a bar folds, and its button then has a label's height of room above it while a field is refused.
- The commit after those: twelve more pictures (a required field left empty, the dark theme, the dark theme refused) and their lines in `form-fields.spec.ts`: in the dark theme axe is clean before and after a refused send, an empty name is refused with its line and the focus, the phone is kept. 8 of 8 with a local Chromium. No Rust file and no rule changed in it.
- The Rust tests on these commits: not run yet; the four-feature run follows once line A's own final run has left the machine.

## Open

- The pictures were not made in the Playwright image; fonts can differ by a hair from the reference pictures.
- A list put into a row by hand without the name or the phone is drawn as it stands; the server then refuses every submit of that form, as it asks for both. The rule that prevents it comes back with writing.

## After the second run by accounts (`claude/form-fields-second-run` 52171fea)

The branch now stands on line A's final head `2ef94ad98`; the commits named above have new ids with the same content (`a5ebbb4ca` is `cefc7ab4`, `de5db2ac` is `125decf9`, `3ea87f717` is `7f41f9dd`, `f405c36e` is `dc819398`).

### An empty list is never stored

accounts found it: `"fields": []` passed the gate (it looked only at lists with an item), `page.create` stored it and the assistant could queue it, and v0.18.40 then left the whole form out. Repaired in `stored_shapes.rs`: an empty list is a use too, in every release, written or not, with its own code `form.fields_empty` and a sentence in the dashboard's three languages: leave the list out for the usual form, or name its fields. A pack names the code and the place. A row that already holds one is drawn as the form without a list, kept on saving and removable.

`only_read.rs`, `an_empty_field_list_is_never_stored`, tries each way in: `page.create`, `page.update`, the editor's PUT, `page.change` (`set` and `add`), `page.set_block`, `page.add_block`, the dry run a proposal is checked with, a pack, and a restored copy (the earlier revision saved over the page); then that nothing was written and no change queued; then the row with `[]` put in by hand: the same bytes as the form without a list. Not in the test: the assistant with a scripted model (it goes through `page.set_block`, which is tried), and approving a waiting change altered by hand.

### What the new program stores and v0.18.40 then draws

Both real programs (this branch; tag v0.18.40, default features). v0.18.40 makes a site with 17 pages, each a compact form and a text. This branch's program takes the folder, and each value is sent to one page through the editor's PUT. Then v0.18.40 is started directly on that folder, and again on its own folder with the stored pages put in.

| Value | This branch | v0.18.40 with what was stored |
|---|---|---|
| `fields: []` | refused, `form.fields_empty` | nothing stored |
| `fields: []` on a form that is not compact | refused, `form.fields_empty` | nothing stored |
| `fields` with two fields | refused, `style.not_yet` | nothing stored |
| `fields` with only an optional field (`message`) | refused, `style.not_yet` | nothing stored |
| `fields` with a duplicate (`name` twice) | refused, `style.not_yet` | nothing stored |
| `fields` with an unknown field | refused by the schema (`enum`) | nothing stored |
| `fields: null`, `fields: {}` | refused by the schema (`type`) | nothing stored |
| an unknown block type | refused, `block.unknown` | nothing stored |
| a badge block | refused, `style.not_yet` | nothing stored |
| style `hover: grow` | refused, `style.not_yet` | nothing stored |
| style `shadow: soft` on a text | refused, `style.not_allowed` | nothing stored |
| style `shadow`, `sequence`, `connector`, `text_fill` or `hover` set to `null` | stored | the form and the text are drawn |

v0.18.40 started directly on the folder this branch's program had used: one form on each of the 17 pages. So after the repair no value was found that this branch stores and v0.18.40 answers by leaving a block out. Not tried: a saved piece's body, and values inside `questions`.

### An optional field says so

Session 2: a visitor learned that a field is required only by failing once. In a form with a list, a field that may stay empty has «(اختیاری)» behind its label (Arabic «اختياري», English "optional", Portuguese "opcional", from the wording table); no asterisk, `required` stays on the others. Today that is the message, and a question that is not required. A form with a list always asks for consent, so it always has both kinds. The form without a list is unchanged to the byte (the golden files). `forms.rs`, `a_listed_form_names_its_optional_field`.

The ten pictures of the stacked form, which lists the message, are drawn again in this folder, in the Playwright image; no reference picture changed. `form-fields.spec.ts` and `contrast.spec.ts` in the same image: 11 of 11.


### The one full run on `f170eb7ec`

`scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels`: 4,877 passed, 0 failed, 12 ignored (line A's final head had 4,871; six tests are this branch's). `cargo fmt --all --check` clean, `scripts/boundary-check` and `scripts/boundary-rises` exit 0, dashboard `pnpm test` 1,954 of 1,954, `pnpm check` 0 errors. CI's `CARGO_PROFILE_*`, Node 26.15.1, files touched before the build. Not run: clippy on this head, the other browser specs, `scripts/there-and-back`.

### This machine's temporary folder (asked by 5 for CI throughput)

Looked at, nothing changed. `TMPDIR` is `/tmp`, on the root disk: `/dev/vda`, ext4, 252G, 23G free. `/dev/shm` is tmpfs, 16G, nearly empty. Memory: 15Gi, 14Gi available, no swap. 4 processors; `scripts/ci-test` ran "3 at once".

So the temporary folder is on disk here, but that is not what makes the tests slow: `only_read` and `forms` (43 tests, each with its own site folder) took 15.4 s and 29.8 s with `/tmp` on disk and 15.0 s and 28.5 s with `TMPDIR=/dev/shm/karb-tests`, twice each, the same within a second. I would set nothing. What differs and is not measured here: four processors and three test programs at a time.

### A long optional label on a phone

Asked by 5 for session 2: an optional field whose label is about 25 characters, at 360. It did break badly: a label of 29 or 35 characters took two lines and «(اختیاری)» stood alone on the second, stacked and in a bar. Repaired by style, no hard space in the wording: `form.lead.lead-fields label{text-wrap:balance}`, so the lines of a list form's label are even and the word stays with the label's last word. The consent line is a label too and breaks a little more evenly. The form without a list is not touched.

`form-fields.spec.ts` keeps the check: two long labels, stacked and in a bar, at 360; the label takes two lines and the word is on the line of its last word. In the Playwright image: 11 of 11. Pictures: `form-long-label-stacked-360.png`, `form-long-label-bar-360.png`. In the bar's picture the button stands above the question: questions are drawn after the list, as before.

The Rust tests on this style change: the server's tests with the four features were running when this was committed; the result is in the commit after this one.

The server's tests on that style rule (`scripts/ci-test -p karb-server --locked`, the four features, the tree of `7ceac95e`): 1,954 passed, 0 failed, 2 ignored, 192 programs. That is every test that draws a page or its style; the other crates do not read `style.rs`, and the whole workspace was not run again after `f170eb7ec`.
