# The form's field list: the second run

By `accounts`, which wrote none of it. Asked by 5. Heads: the rules on
`a5ebbb4ca`, then the difference to `3ea87f717` (line A `310e69824` under
both). Nothing on the branch was changed.

## Verdict

**The rules hold for every list with something in it. One gap stands before it
joins: `fields: []` is accepted and stored, and the release a site goes back to
then drops the whole form.** The width repair holds. The whole workspace passes
on `3ea87f717`.

## The gap

`stored_shapes.rs` refuses a new `fields` only when the array has an item
(`!a.is_empty()`).

| Tried | Result |
|---|---|
| `page.create` with `"fields": []` | stored, the key in the row |
| The assistant, `page.set_block` with `fields: []` | queued for the owner's approval |
| The same page on **v0.18.40** (its release program, row edited) | before: 1 form; with `"fields": []`: **0 forms**, the log says `block props invalid; skipped`, block `contact` |
| `fields` as `null`, `{}`, `""`, `false` | refused (`type`) |

So `STORED_SHAPES.md`'s "nothing writes it in the release that first reads it"
is not so for the empty list, and the same section says an older program also
refuses to save such a page (I did not try the save). The editor does not send
the key (its form does not have it); the API, the assistant and a connected
tool can. A pack with `[]` I did not try. Not repaired.

## 1. Every door, with a list of two fields

All refused with `style.not_yet`, nothing stored: `page.create` (compact and
not), `page.update`, the editor's PUT, `page.change` (`set`, `add`),
`page.set_block`, `page.add_block`, a dry run, `composition.save`, a pack file
(refused on reading), a change set proposed with it, a waiting change altered
to hold it and then approved, the assistant, and restoring a revision that
holds it after the page lost it. A stored list was kept on saving again and
could be removed.

## 2. The consent tick and the privacy link

Lists put into the row by hand. **Drawn** (without name; without phone; only
the button; only the message; name twice; the button twice): each with one
consent box and the privacy link. A list the schema does not take (unknown
field, `consent`, unknown width, an extra key, five items, a string, an object)
leaves the **whole form out**: nothing is asked, so nothing is lost but the
form. The send path asks for consent by the block's variant alone
(`action.rs`, `of_block`), not by the list; this I read, and
`forms.rs` holds it for one list. A name or the button listed twice is drawn
twice; only a hand can make that.

## 3. `block form.fields*`, "read here, written by nothing here"

True for a list with items. **Not true for `[]`** (above). No pack, showcase or
theme holds the key.

## 4. A planted fault for each new test

| Test | Fault | |
|---|---|---|
| `a_form_lists_its_fields_and_always_asks_for_consent` | focus order ignores the list | red |
| `a_form_without_a_field_list_is_drawn_as_before` | name and phone swapped | red |
| `the_consent_line_and_the_privacy_link_stay_whatever_a_form_lists` | no link when a list is drawn | red |
| `a_form_s_field_list_is_only_read` | the gate lets every list through | red |
| `form-fields.spec.ts`, width in a row and a centred box | `container-type:inline-size` back on the form | red: 42 px, at least 319 expected |
| `form-fields.spec.ts`, the four brand and width tests | the refused-state rule gives `align-self:flex-end` | red: the button 33 px off (karbaft 1280) |

## Run

| Head | What | Result |
|---|---|---|
| `a5ebbb4ca` | `scripts/ci-test -p karb-server -p karb-core`, features `mcp,charges,content,channels` | 284 programs, exit 0 |
| `3ea87f717` | `scripts/ci-test --workspace`, same features | 438 programs, exit 0 |
| `3ea87f717` | `e2e-site/form-fields.spec.ts`, local Chromium, not the Playwright image | 6 passed |

Not run: clippy, the dashboard's `check` and unit tests, the other browser
specs, `there-and-back`. Not looked at: a bar folded to rows in a narrow column
of a wide screen with a refused field (the new rule goes by the screen's
width).

## The repair, `dc8193986..f170eb7ec`

**Closed. The gap above is gone, and I found no other in the difference.**

- **Every way in**, with `"fields": []`: `page.create`, `page.update`, the
  editor's PUT, `page.change`, `page.set_block`, `page.add_block`, a dry run,
  `composition.save` (a piece), a pack, a proposal, an altered waiting change,
  the assistant and a restored revision all refuse it (`form.fields_empty`).
- **A row that already holds it** draws the form, byte for byte as without the
  key. It is kept on a save (also with another field changed), can be removed,
  and cannot be put back. Detaching or copying a stored piece that holds it was
  not tried.
- **A form without a list**, two questions added (one optional), compact and
  not: the public page is the same to the byte on `dc8193986` and `f170eb7ec`
  (Persian only). The word «اختیاری» appears only with a list.
- **The release before:** v0.18.40 draws the form from a database this program
  made. A form written by this release holds no new key.
- Run on `f170eb7ec`: `forms` (30) and `only_read` (13) pass. The full run is
  the author's; I did not repeat it.

One thing for later, no defect now: the refusal for an empty list says the key
"is only read in this release". When writing is switched on, that sentence will
be wrong for this code.
