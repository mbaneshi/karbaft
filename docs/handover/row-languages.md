# The row "Languages" · `claude/row-languages`

On `dev` `3821da7ea`. Read from the code; only step 1 was run. For F, 5 and
contract-file.

1,482 lines, 17 doors at the start.

## Where it goes

| Part | Lines, about | Where |
|---|---|---|
| Codes, labels, direction, links that stay in a language | 130 | `karb-languages`: **done** |
| The translator's view, `translations missing` and `import`, `GET /v1/translations/…` | 340 | the shared program |
| A page, a post, a list of posts and the site's name and menu in a second language; which languages are ready; the switcher and `hreflang` | 450 | the shared program, with contract-file |
| `translation.set`, `translation.delete` and their table | 350 | **F** (question 1) |
| The base language of a site, the `languages` settings, a module's words, Portuguese days and times | 180 | stays kernel: the kernel asks the first two itself, every module registers the third, and modules use the fourth through the sdk |
| The `/{lang}/…` routes | – | the host, as it has them |

## Step 1, done: no new name

`crates/languages`, a library under the server (later the shared program's
first file): `parse`, `label`, `dir`, `plain_slug`, `localize` and the two that
walk a page with it. The server keeps its names; it says which first words are a
module's. Moves only. 1,482 -> 1,365 lines, 17 -> 16 doors.

## Steps after it

2. The view, `missing`, `import` and the read address. The program reads with
   `Request::read`; it lacks a way to ask what of a record can be translated
   (`translation::base_fields`, which takes `SettingsStore`).
3. Reading in a second language. The server calls the program, as it calls
   `karb-public`. Contract-file draws posts beside `language.rs`; I touch no
   post function before we agree.
4. The two commands, as F says.

## For F

1. Do `translation.set`, `translation.delete` and the tables `translation` and
   `record_language` stay the kernel's? My view: yes. They are written with the
   record's event and revisions, and nothing outside the kernel does that today.
   Then the row's end is "the program reads, the kernel writes".
2. For step 2, is `base_fields` a named read of the kernel
   (`kernel.translatable`), so no new way to register and no `SettingsStore`?
3. `portuguese` is in the sdk already and stays: may its 43 lines be counted as
   "Stays: kernel" and leave this row?

**Run for step 1, green:** `karb-languages`, `language_public`, `booking_language`,
`portuguese`, `public*`, `auto_menu`, `whats_new`, `site_public_facts`,
clippy, `boundary-check`. **Not run:** the full server, `join-current`, the 22.
