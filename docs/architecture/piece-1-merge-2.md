# Piece 1, second merge: the public pages take the address form

Paper, no code. F's form (28 December). Read on the first merge (d7d43035). "Estimate" means not measured.

## The form

`PublicPage` stays as the data it is (`path`, `load`, `template`, `intake`) and implements `Address` **once, in the kernel**. In the modules only `m.public_page(..)` becomes `m.address(..)`. The way `public_page` goes, the type stays. Loaders and templates do not change.

| `Address` | What `PublicPage` answers |
|---|---|
| `path()` | `path` |
| `who()` | `Who::Anyone` |
| `published()` (default `false`) | `true` |
| `intake()` (default `None`) | `intake` |
| `answer(req)` | runs `load` on `req.read()` with `req.params` and `req.query`; gives `Answer::Published` |

- **`Who::Anyone`:** no right at all. It runs no command, it only reads; `Request::run` refuses it by name. No right is invented for pages.
- **`req.link_preview()`** replaces `link_preview` in the sdk, and `user_agent` becomes private. So the kernel's `request(..)` takes the agent from the server. `crm/addresses.rs` changes one line.
- **`req.read()`** gives `Read` on the query-only pool. **`Answer::Published`** carries template and data; the server draws it in the site's frame with the asked path, errors, values, sent, business contact and the module-off mark.
- `private()` is not used for a published address: the server keeps today's rule by path (two different referrer headers).

## What `published()` switches on, all of it today's behaviour in `module_pages.rs`

The same page again under `/{lang}` · "not open yet" for a waiting module · off means `shows(module)`, not `is_enabled`, and a `{token}` page may still be read when its data says `readable_while_off` · `see_other` · the visit counted · headers by path · the form, through the server's one visitor path, when `intake()` names one.

## The rest, as F said

Prefixes reserved as for pages: `check_pages` reads the published addresses. "Not there" becomes the 404 page in one place. `forms_closed` is read only for an address that asks for it. The `/{lang}` routes go through the same refusal of a taken route.

## One thing to add to the form, for F

`server/tests/h0_safety.rs` and `core/tests/public_pages.rs` ask the registry for `public_pages()` and use the page's fields, one of them its loader. With only `published()` and `intake()` those tests must be rewritten. A third method, `fn page(&self) -> Option<&PublicPage>` (default `None`), keeps `public_pages()` and both tests as they are, and can stand in place of `published()` and `intake()`: it is one method where there were two. **I propose `page()`.**

## Tests

- With `page()`: the old tests change one word, `public_page(` to `address(`, in `core/tests/public_pages.rs`, `core/tests/module.rs` and `server/tests/module_form_errors.rs`.
- `core/tests/architecture.rs` looks for the text `.public_page(`. It must look for `.address(`, or it sees nothing and stays green: in the table, with a planted fault that shows it still bites.
- The table old → new in the commit, no test fewer, expectations untouched, 15 plants the same faults before and after.
- The loan guard goes: its condition is met.

## Numbers

Names **107** (with Shop's `OwnerStep`; `link_preview` leaves), ways **17**. Kernel: `Loader` and `PublicPage` stay, one `impl`, `Anyone`, the read and the query come; estimate +40. Server: `module_pages.rs` changes what it takes, not what it does; estimate about level.

## Order and files

After Shop and after `contract-crate`'s work in `shop` is in `dev`. Of the five module files two are in `shop` (`pages.rs`, `order_pages.rs`). `server/proactive.rs` (an offer's page noted as opened) stays where it is: it watches the answer from outside, and one `impl` for all pages gives `crm` no place for it. Moving it is a job of its own.

## For the merge that takes the forms (not merge 1 or 2)

1. The kernel reads the visitor's word from the request and puts it into `ctx.cause`; a module neither reads it nor can change it.
2. The form's hidden field is put in by the frame, not by each module.

Five doors that v0.18.52 opened (booking 2, page builder 2, visitor numbers 1) close with that.
