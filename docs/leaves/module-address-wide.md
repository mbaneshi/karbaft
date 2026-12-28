# A module's address, the wide form, tried on offers

Session `provision-fixes`, 28 December, after F's answer (12:50). Branch `claude/door-address-wide`, from `v0.18.44`'s head
(`8a78d4726`). **A trial, not for merging.** It replaces the narrow trial on `claude/door-module-address`.

## The one question for the founder

**The row "Offers and demo links" brings 4 names, 121 kernel lines and lets all 8 of its doors go.** (7 of them if
`claude/leave-offers-1` is in first.) The names and most of the lines are paid once: later rows use the same door.

| | Before | After |
|---|---|---|
| Row: lines, doors, calls | 179, 8, 2 | 0, 0, 0 (the row leaves the map) |
| `core::sdk` names | 93 | 97: `Address`, `Answer`, `AnswerFuture`, `Ask` |
| Ways to register on `ModuleBuilder` | unchanged | unchanged: `public_page` takes one more kind |
| Kernel lines over the line budget | 0 | 121 (43,423 against 43,302): a claim file |
| Kernel lines in a circle | 17,942 | 17,975 (+33) |
| Server | 179 lines of offers | `addresses.rs`, 298 generic lines |
| Fallen counts, written down | | server lines naming a module 142 → 141; one module id; one door of "Page builder and look" |

The three rises stay red. No number was raised and no claim written.

## The form

```rust
public_page(Address::Person  { path, permission, form, headers, template, answer })   // /v1<path>
public_page(Address::Visitor { path, headers, template, answer })                     // /<path>, GET only
fn answer(read: &mut Read, ask: Ask) -> AnswerFuture
```

- **`Ask` is all the code gets:** `ctx` (who, and the clock), path and query parameters, the fields of a sent form, the headers the
  address declared, and `note_visit`. No request, no `AppState`.
- **`Answer`:** `Page`, `Refused`, `See` (this site), `Away` (`https://` only), `Run`, `Json`, `File`.
- **Checked before the code, by the server:** signed in; a person, holding `permission`; the module is on; a form comes from this
  site; the preview-agent rule and the public sample (as `note_visit`).
- **The code reads only** (`Read`, on the read-only pool). A write is `Run`: the server runs a command of the module, a visitor's
  one only if it says `VISITOR`, a person's one **only for a sent form, never for a followed link**.

## Where this differs from F's words, to be read

1. **A redirect "to a declared page" cannot carry a demo link**: it goes to an address the business typed, outside the site. Hence
   `Away`, for `https://` only.
2. **`Run` is mine**, not in the list. Without it the code would need a write handle.
3. **The rate check is not built.** So a visitor's address takes no form at all; visitors' forms keep the one path that has limits.
   Today's demo link has no rate limit either.
4. "In the kernel" is here in the server (`addresses.rs`), where the request is; the kernel holds the form and the boot checks.

## Compared with today

Recorded on this base before and after, byte for byte. Same: the preview signed in and signed out, a good link with GET and HEAD, a
junk tag, a POST to the link (405). Different: a preview of a missing offer and of `x` now answer the site's not-found page (404),
before a problem document (404) and a plain-text 400.

## Planted faults

`crates/server/tests/module_address.rs`, a module of its own. Both turned it red, and it is green restored:

- the permission check weakened: a caller without the right got 200 instead of 403;
- the cookie handed over beside the declared header: the code saw `cookie`, the address had declared only `if-none-match`.

## Not tried

Studio (files that take seconds, a write outside one transaction) does not fit `Read` and `Run`. A fixed file such as `robots.txt`
needs a visitor's address without a parameter, which this refuses. The boot checks on `Address` have no tests of their own here.
Nothing in a browser.

## Tests

`karb-server`, `karb-core` and the CRM, once in full: 3398 passed, 6 failed, all six counts above or the map. After it the map,
two fallen numbers and one server line were changed; the door's, offers' and ratchet tests and the guards ran again.
