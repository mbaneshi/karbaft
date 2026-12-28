# Offers and demo links: what is left, and what it waits for

Session `provision-fixes`, 28 December. Row of `docs/architecture/LEAVES.md`. Base `dev` `2d894e94a`.

| | Lines | Doors | Calls |
|---|---|---|---|
| `dev` | 179 | 8 | 2 |
| `claude/leave-offers-1` | 179 | 7 | 2 |

`claude/leave-offers-2` holds only this page.

**What free logic there is cannot move yet.** The preview-agent list, the demo visitor and the tag check (which `crm` already has a
second copy of) were moved to the module and tried. The server then has to call the module, and `debt_guard` counts server lines
that name a module: 150 listed, 153 after. It may only fall, so the move was taken back. It goes together with the address, not before.

What is left is the web answering itself. No name in `core::sdk` does it, so these wait for `F`. Nothing was opened.

1. **A module's address for a signed-in person** (the offer preview): who is signed in (`CurrentUser`), the module's template drawn
   in the site's chrome (`AppState`, `base_ctx`, `server_error`, `not_found`, `Problem`). `PublicPage` is for anyone and only reads.
2. **A module's address for a visitor that runs a command and sends them on** (`/d/{tag}`): the same answering, the method and the
   user agent, and response headers.
3. **Is this the public sample** (`forms_closed`), so that nothing about a visitor is noted there. One question, yes or no.

Two calls are left: `server/public.rs` mounts `demo_link::routes`, `server/proactive.rs` asks `is_preview`. Both go when the address does.
