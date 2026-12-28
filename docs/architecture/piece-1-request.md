# Piece 1: request, answer, current user

Design, no code. Read on `dev` 2a71e2df. `F` reads it; `F` wrote the needs of three rows, not the form. Not yet here: `F`'s needs of Page builder and Sign-in.

## The shape

A module declares **addresses** the way it declares commands. The handler is a struct that holds the module's own parts; it gets a `Request` and gives an `Answer`. It never sees `AppState`, a pool, axum, the renderer or the config.

```rust
trait Address {
    const METHOD: Method;  const PATH: &str;
    const WHO: Who;                              // no default
    const TAKES: Takes = Takes::Nothing;         // Form(max bytes) | Json(max bytes)
    const ALSO: &[(&str, &str)] = &[];           // (input field, right it needs when present)
    const LEAVES_SITE: bool = false;             // may redirect outside
    const FINISHES: bool = false;                // goes on if the client leaves
    async fn answer(&self, req: Request) -> Result<Answer, Refuse>;
}
enum Who { Person(right), Signed, Visitor(right), PersonOrVisitor(right), Bot, Nobody }
```

Before the handler runs the kernel has checked: the module is on, the language is on, the body's size, who is calling, `WHO`'s right and each `ALSO` right. `req.may("...")` only shows or hides (the `ctx.may` of the task; `Ctx` holds no policy). `Policy.check` keeps its two answers.

## The eight questions

1. **One value for identity:** `Who`. An address without it does not compile, so there is nothing to refuse at start.
2. **Right before code:** yes. A right that depends on content is a line of `ALSO`.
3. **A page with any status:** `Answer::page(template, data).status(..)`; `Answer::published(page).form(block, errors, values)` draws a published page again. The kernel draws the frame.
4. **Headers and redirects:** closed. `.private()` sets the three headers together. `see_other` takes an address of this site only; `leave(url)` works only with `LEAVES_SITE`, and a test lists those addresses.
5. **Language, size, visitor's key:** kernel. `req.client()` is a key that does not print as an address.
6. **Finish when the client left:** here (`FINISHES`), because the caller still waits for the answer. Jobs stay for work nobody waits for.
7. **Named read:** the same identity and the same input rules; the date range is its own input.
8. **`PublicPage`:** goes. It becomes an address whose answer is a page. One way.

## The small row: Offers and demo links (179 lines, 7 doors, 2 calls)

It uses the request, an answer and a refusal, a person and a visitor. **It has no named read, and no small row has one:** none of them has an address that lists a module's records. So the named read is proven on the product list (already on `claude/named-reads`), apart from the row. `F`, `5`: is that enough for "done"?

| Today | After |
|---|---|
| `State<AppState>`, `CurrentUser(user)`, `Path(id)` | `req: Request` |
| `if !modules.is_enabled("crm") { not_found }` | the kernel |
| `Ctx { actor, clock, ids, .. }` | the kernel |
| `commands.run(&ctx, "crm.offer.preview", ..)` | `req.run("crm.offer.preview", ..)` |
| `base_ctx`, `renderer.render(..)`, `server_error` | `Ok(Answer::page(..))` |
| `map_response(with_headers)` | `.private()` |

```rust
impl Address for Preview {                       // after, whole
    const METHOD: Method = Method::Get;
    const PATH: &str = "/v1/offers/{id}/preview";
    const WHO: Who = Who::Person("crm_opportunity:read");
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let id = json!({ "id": req.param_i64("id")? });
        let mut data = req.run("crm.offer.preview", id).await?;
        data["preview"] = json!(true);
        data["path"] = json!("");
        Ok(Answer::page("crm/offer.html", data).at("/proposal").private())
    }
}
```

From `AppState`, in this row: modules on/off, clock, ids → the kernel before the handler. Commands → `req.run` (running another command is piece 5b; this is only the request's own). Settings, theme, renderer → the answer. `sample_site::forms_closed` → `req.forms_closed()`, a fact of the site (piece 3 may move it). `is_preview` is also called by `proactive.rs` → `sdk::link_preview(user_agent)`.

## A visitor and a signed-in person

One form. The same `Request`; only `Who` differs, and `req.run` carries the caller it got.

## Booking `confirm`, on paper

```rust
const WHO: Who = Who::Visitor("appointments:confirm");
const TAKES: Takes = Takes::Form(8 * 1024);

let (page, block) = req.published_block("slug", "block_id", "booking")?;  // none: "closed"
self.limits.allow(req.client())?;                // Refuse::limited: 429, Retry-After, the site's page
let booking = req.field("booking");
match req.run("appointment.confirm", input(&booking, req.field("code"), req.base_url())).await {
    Ok(_) => Ok(Answer::see_other(done(&page, &block, &booking))),
    Err(e) if e.code() == "hold.expired" => Ok(Answer::page("booking/expired.html", back(&page, &block)).status(410)),
    Err(e) if e.code() == "code.wrong" => Ok(Answer::page("booking/code.html", wrong(&e)).status(422)),
    Err(e) => Err(e.into()),
}
```

## Agent `chat`, on paper

```rust
const WHO: Who = Who::Person("agent:chat");
const TAKES: Takes = Takes::Json(64 * 1024);
const ALSO: &[(&str, &str)] =
    &[("document", "storage:read"), ("attachments", "storage:read"), ("context", "page:read")];
const FINISHES: bool = true;

let input: ChatIn = req.json()?;                 // a named error per field
check_text(&input.text)?;                        // Refuse::field("/text", "maxLength", ..)
let pictures = self.pictures(&req, &input.attachments).await?;
let out = self.assistant.ask(req.actor(), input, pictures).await?;   // same turn_ref, same answer
Ok(Answer::json(out))
```

`assistant`, the document reader and the limits are the module's own parts, given to it when it registers: none comes from the request.

## The named read, and a page's document

The document names `{"read": "shop_product.list", "narrow": {..}, "between": {..}, "after": ..}` and gets `{"state": "data" | "nothing_yet" | "nothing_here", "rows": [..], "next": .., "total": ..}`. `nothing_yet`: there is no record at all. `nothing_here`: there are records, none for this question.

Of the seven red server tests (15, section 21): six (`role_reads` 2, `roles` 4) are answered: both new addresses declare a right, and the tables of who reads what get their two rows (rows added, no test loosened; an address for every signed-in role must say `Signed`). The seventh (`api_contract`) is a changed input of `shop_product.create` and belongs to that trial, not here.

## The shared names of the 13 rows

`CurrentUser` → `req.actor()`. `base_ctx`, `base_ctx_in` → gone, the kernel draws. `not_found`, `server_error` → `Refuse::NotFound`, `Refuse::Failed`. `Problem` → `Refuse` (the server writes JSON or a page by what the address answers). `ClientKey` → `req.client()`. `FormState` → `.form(block, errors, values)`; its booking choices become plain values. `RateLimiter`: piece 6, place left open.

## Budget (estimates, to be measured)

- Names: 7 new (`Address`, `Who`, `Takes`, `Request`, `Answer`, `Refuse`, `link_preview`), 4 gone (`PublicPage`, `PageInput`, `PageError`, `PageFuture`): net +3. The named read counts with its own branch.
- Lines: about 300 in the kernel, outside the circle (the new file must not import `module.rs`), and about 250 in the server that serves the addresses.
- Doors: this row 7 → 0, calls 2 → 0. Counted today: 77 doors of ten of these names (with `AppState`, `Decision`) in 16 rows, 70 of them in the other fifteen; they close as each row moves, not with this piece.

## Open, not hidden

- `Who::Bot`: the bot's token is checked in the server today; who tells the kernel it is good is not designed here.
- Agent's views list the record tables a person may open; that list belongs to the row "Dashboard shell" now and needs a kernel name of its own.
- `offer_seen` leaves this handler: `crm` records it itself (`F`'s judgement).
- Page builder and Sign-in: after `F`'s needs; where one of them needs an exception, the shape changes.
