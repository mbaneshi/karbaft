# A module's address, the wide form, tried on offers

Session `provision-fixes`, 28 December, after F's answer (12:50). Branch `claude/door-address-wide`, begun on `v0.18.44`'s head
(`8a78d4726`), joined to `train/v0.18.47`. **A trial, not for merging.** It replaces the narrow trial on `claude/door-module-address`.
F's four answers are built in: two names changed, and `Away` reads its target from a stored record.

## The one question for the founder

**The row "Offers and demo links" brings 3 names and 144 kernel lines and lets all 7 of its doors go.** The names and most of the
lines are paid once: later rows use the same door.

Joined to `train/v0.18.47` (`8cd97d6ab`), which already holds `claude/leave-offers-1`:

| | The train | Joined |
|---|---|---|
| Row: lines, doors, calls | 179, 7, 2 | 0, 0, 0 (the row leaves the map) |
| `core::sdk` names | 93 | 96: `Address`, `AddressRequest`, `Answer` |
| Ways to register on `ModuleBuilder` | unchanged | unchanged: `public_page` takes one more kind |
| Kernel lines over the line budget | 0 | 144 (43,446 against 43,302): a claim file |
| Kernel lines in a circle | 17,942 | 17,995 (+53) |
| Server | 179 lines of offers | `addresses.rs`, 357 generic lines, under "Stays: server" |
| Server lines naming a module | 139 | 138, written down |

The three rises stay red. No number was raised and no claim written.

## The form

```rust
public_page(Address::Person  { path, permission, form, headers, template, away, answer })   // /v1<path>
public_page(Address::Visitor { path, headers, template, away, answer })                     // /<path>, GET only
fn answer(read: &mut Read, request: AddressRequest) -> PageFuture<Answer>
```

- **`AddressRequest` is all the code gets:** `ctx` (who, and the clock), path and query parameters, the fields of a sent form, the
  headers the address declared, and `note_visit`. No request, no `AppState`.
- **`Answer`:** `Page`, `Refused`, `See` (this site), `Away(key)`, `Run { command, input, then }`, `Json`, `File`.
- **`Away` cannot carry an address.** The address declares `away: Some((record, key field, address field))`, checked at boot against
  the module's own record types. The code gives only a key; the server reads that record and goes there if it holds `https://`.
- **Checked before the code:** signed in; a person, holding `permission`; the module is on; a form comes from this site; the
  preview-agent rule and the public sample (as `note_visit`). All of it stands in `addresses.rs`, and a test fails if another file
  of the server mounts an address.
- **The code reads only** (`Read`, on the read-only pool). A write is `Run`: the server runs a command of the module, a visitor's
  one only if it says `VISITOR`, a person's one **only for a sent form, never for a followed link**.

## What F answered

1. `Away`: yes, if the target comes only from a field of the stored record and the address declares it. Built so.
2. `Run`: yes.
3. No limit on an address yet, so a visitor's address takes no form.
4. The running part in the server, shape and start check in the kernel: yes. The name `Ask` was refused (the kernel has
   `Autonomy::Ask`), and `AnswerFuture` is not an sdk name.

One thing to know: the server asks only for `https://`. The stricter rule for a demo address (`valid_demo_url`) is the offers
command's, which runs first here. A later address with no command would get the looser rule.

## Compared with today

Recorded on this base before and after, byte for byte. Same: the preview signed in and signed out, a good link with GET and HEAD, a
junk tag, a POST to the link (405). Recorded before F's changes and not recorded again; the offer tests pass after them. Different: a preview of a missing offer and of `x` now answer the site's not-found page (404),
before a problem document (404) and a plain-text 400.

## What the tests of the door hold

`crates/server/tests/module_address.rs`, two modules of its own, one test each:

| Test | Holds |
|---|---|
| `a_switched_off_module_has_no_address` | a switched-off module's addresses answer 404 and its code does not run |
| `a_page_for_signed_in_people_refuses_a_visitor` | 401 for a link and for a form; the code does not run |
| `following_a_link_never_runs_the_modules_own_command` | a command for people runs from a sent form, not from a link, a person's or a visitor's |
| `a_visitor_cannot_run_another_modules_command` | another module's visitor command does not run, by link (500) or by form (405) |
| `away_goes_to_https_only` | a stored `http:`, `//`, `javascript:` or empty value redirects nowhere |
| `see_refuses_control_characters` | tab, line breaks, NUL and DEL in an address inside the site redirect nowhere |
| `the_public_sample_notes_no_visit` | `note_visit` is false while the public sample is on |
| `the_modules_code_can_only_read` | a write through the code's `Read` is refused by the database |

`away_must_name_a_field_of_the_modules_own_record` (`public_pages.rs`): the start is refused if the record, its key field or its
address field is not the module's own. Each test above went red with its check broken, and is green restored.

One exact word about links: a **visitor's** link does run the module's own command **when that command says `VISITOR`**; the demo
link is that case. What no link runs is a command for people.

## Not tried

Studio (files that take seconds, a write outside one transaction) does not fit `Read` and `Run`. A fixed file such as `robots.txt`
needs a visitor's address without a parameter, which this refuses (a test in `public_pages.rs`). Nothing in a browser.

## Tests

The full run on this head is in the commit message.
