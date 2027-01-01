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

## After F's answers (`docs/answers.md`, 1 January 00:08 UTC)

- `karb-languages`: yes, as long as it stays pure; no reading of a page or post.
- Step 2 is dropped: no `kernel.translatable`. The translator's view waits for
  the pages. `translation.set`, `translation.delete` and their table stay where
  they are and go with the page builder.
- `translations import` and `missing` are host commands and stay. The import is
  counted in "Stays: server" now; `missing` shares a file with the view and is
  still counted here.
- Next: step 3, reading a second language: the server reads, `karb-public` draws
  from the value. One person per function, agreed with contract-file.
- The row does not reach zero before the pages go.

## A proposal for the founder (FD-78: staying in the kernel for good is their word)

Count these as "Stays: kernel", not in this row (F: yes):

| File | Why it stays |
|---|---|
| `core/base_lang.rs` | the kernel asks a site's base language itself, for a proposal and a setting |
| `core/settings/languages.rs` | the site's languages are a fact the kernel hands to every module |
| `core/wording.rs` | every module registers its words with it |
| `core/portuguese.rs` | modules write days and times with it through the sdk |

Until the founder says yes, `LEAVES.md` counts them in this row as before.
