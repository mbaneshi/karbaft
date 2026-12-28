# A module's address: the form, tried on offers

Session `provision-fixes`, 28 December, after F's answer to `offers.md`. **A trial on `claude/door-module-address`. It is a lasting form:
F reads it, then the founder is asked. Nothing of it goes into `dev` before.** Base: `claude/leave-offers-2` (on `dev` `2d894e94a`).

## The form

`ModuleBuilder::public_page` takes `impl Into<Address>`. No new way to register, and no existing page changes a letter.

```rust
pub enum Address {
    Page(PublicPage),                              // today's page, unchanged
    Person { path, command, template },            // /v1<path>, a signed-in person
    Link   { path, command, to },                  // /<path>, a visitor's link
}
```

All fields are `&'static str`. The module hands over names; it gets no `AppState`, no `CurrentUser`, no request.

| | `Person` | `Link` |
|---|---|---|
| Method | GET | GET, HEAD |
| Runs | `command` as the person; it checks its own permission | `command` as a visitor holding only that command's permission; it must say `VISITOR` |
| Input | the path's parameters; a number where the command's schema says integer | the same, and `record` |
| Answer | `template` in the site's frame, the output as `data` | 302 to the output's `to`; nothing from the request can change it |
| Module off | the site's not-found page | the same |
| Headers | no-store, no-referrer, noindex | the same |

`record` is false for `HEAD`, for an agent that only fetches a preview, and on a site that keeps nothing of its visitors (the public
sample). **This settles F's "a fact of the site" without any SDK name:** only the door needs it, no module asks. F's name for the fact
(by meaning, not `forms_closed`) is still wanted if a module ever has to ask.

**A rule no machine checks:** the command of a `Link` does no harm when run again. `crm.demo_link.open` notes at most one open in ten
minutes. A second user of `Link` writes the same test.

**Boot stops** when an address names a command that is not there or is not the module's own, a `Link` command that is no visitor's, a
missing template, a reserved path, or a link with no parameter. A link **takes no page's name** from the owner (`/d/{tag}` leaves a page
`d` theirs; the first try claimed it and six existing tests caught it).

## What offers look like with it

`server/demo_link.rs` and `server/api/offer_preview.rs` are gone. `crm` declares two addresses (8 lines); `crm.offer.preview` itself now
says `preview` and an empty `path`. The door is `server/addresses.rs`, 170 lines, generic. It is its own file because `module_pages.rs`
may run no command itself: that rule keeps the one path for a visitor's **form**, and a link is not one. F: is that right, or should a
link go through `crate::action` and get its limits? Today's demo link has none, and none was added.

## Compared with today

The same two requests answered before and after, byte for byte (status, headers, body): preview signed in, signed out, a missing offer;
a good link and a junk tag. **One difference:** `/v1/offers/x/preview` was a plain-text 400, now the site's 404.

## Tests

On the branch: a stored tag still opens; a preview agent and a `HEAD` are not noted; junk is 404; the headers; the owner keeps a page
named `d`; an address may not run another module's command or a missing one. The header test is red with one header broken on purpose.

Wanted before `dev`: a `Link` to a command that is no visitor's stops the boot; on the public sample nothing is noted (through this
door); a module switched off; an integer parameter that does not parse.

## The fixed file (`robots.txt`), written and not tried

F wants the same door to cover it. Proposed fourth case: `File { path, content_type, load }`, `load` as a page's loader answering
`{"body": ...}`, the path exact and claimed like a mount. No module needs it yet, so it is not built.

## What it costs, and who must say yes

| Guard | `dev` | with this | |
|---|---|---|---|
| `core::sdk` exports | 93 | 94 (`Address`) | may only fall: the founder |
| kernel lines in a circle | 17,942 | 17,995 | may only fall: the founder |
| kernel line budget | 43,302 | 43,397 | a claim file |
| server lines naming a module | 150 | 149 | |
| module ids written in the server | | one fewer | |
| row "Offers and demo links" | 179 lines, 7 doors, 2 calls | 0, 0, 0 | |

`addresses.rs` needs a place in `LEAVES.md` ("Stays: server"). The three red guards are **left red** on the branch: no number was raised
and no claim written. A way to keep the circle from rising was not looked for.

## A second case: Studio (`studio-with-a-module-address.md`, `d3fd67cb0`)

This form does **not** carry it, and I did not stretch it. Studio's starter needs an answer in JSON; its preview answers bytes with
their own headers; its export writes files, outlives the caller and holds no write lock. So one choice is open before the form is
fixed, and it is F's: does an address only run a command (this page: the module gets no request and can send no odd header), or may it
also hand a request to the module's own code, as a page hands its GET to `load`? A JSON answer for `Person` fits the first shape; the
other two need the second. Offers and `/d/{tag}` need only the first.
