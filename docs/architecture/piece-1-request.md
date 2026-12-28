# Piece 1: request, answer, current user

Design, no code. Read on `dev` 2a71e2df. Second round, after `F`'s reading of 4a2a5d14 and questions 9 to 12.

## The shape

A module declares **addresses** the way it declares commands. The handler is a struct that holds the module's own parts; it gets a `Request` and gives an `Answer` or a `Refuse`. It never sees `AppState`, a pool, axum, the renderer, a cookie or the config.

```rust
trait Address {
    const METHOD: Method;  const PATH: &str;  const AREA: Area;   // Api: under /v1 · Site: also under /{lang}
    const WHO: Who;                                  // no default: without it, it does not compile
    const PRIVATE: bool = false;                     // the three headers, on every answer and refusal
    async fn answer(&self, req: Request) -> Result<Answer, Refuse>;
}
enum Who { Person(&[right]), Visitor(right) }        // Person: any one of the rights
```

`Who::Bot`, `Signed`, `Nobody` and `PersonOrVisitor` come with their first case.

Later merges add, each with a default: `TAKES` (form or JSON with a size), `ALSO` (a right needed when an input field is **not empty**; every line must hold), `CLOSED` (the page for "module or language off"), `WRITES_ON_GET`, `LEAVES_SITE`, `FINISHES`.

## What the kernel does around every handler

- **Who and right** before the handler. `req.may("...")` only shows or hides. `Policy.check` keeps its two answers.
- **Same origin** for every address that is not a GET. No address declares it.
- **A GET writes nothing:** in a GET, `req.run` accepts only a command whose `reads()` is true. An exception is declared by name, `WRITES_ON_GET`, and a test lists them.
- **Module on, language on, "not open yet".** Off answers the address's `CLOSED` page, else "not found". One case passes: an address opened by a `{token}` whose answer says `.readable_while_off()` (a buyer's open order), GET only, its forms refused.
- **The visit is counted** on page answers, as today. **A refused form** is read again after the redirect (`req.refused()`): on a visitor's own page a refusal redirects.
- **Logs** name the address's `PATH`, never the path as asked, so a secret in it stays out.
- **Order:** an exact address first, `/{slug}` and `/{lang}/{slug}` last, then the fallback. Two owners of one address are refused at start.

## The eight questions, as they stand now

1. Identity is one value, `Who`. 2. The right is checked before the module's code; content rights are `ALSO`. One OR exists today (Page builder's preview: `settings:write`, or `page:write` with no theme and site draft): `WHO = Person(both)` and `ALSO` `theme`, `site` → `settings:write`. 3. `Answer::page(template, data).status(..)` or `Answer::published(page).form(..)`. 4. Closed list: `PRIVATE`, `see_other` (this site), `leave` (outside, only with `LEAVES_SITE`), `retry_after`. 5. Language, size and the visitor's key are the kernel's. 6. `FINISHES` here; jobs stay for work nobody waits for. 7. See the named read. 8. `PublicPage` goes; it becomes an address.

## Frame and session: room kept

- **9. The frame:** the kernel knows one *frame drawer*; none or two are refused at start. A module gives template, data, status and language and never sees the frame. In the first merge the server's drawing registers as that one; Page builder takes it over.
- **10. What the frame asks others** (the shop's menu link, pages not open yet): declarations the drawer reads, no module's name in it. Designed with the row Page builder.
- **11. Sessions:** only the built-in Sign-in gets the kernel handle that starts one; no `Answer` sets a cookie. The kernel sets and clears it and ends a person's other sessions. Designed with that row.

## The small row: Offers and demo links (179 lines, 7 doors, 2 calls)

Its two handlers, whole.

```rust
impl Address for Preview {                  // GET, Area::Api, PRIVATE
    const PATH: &str = "/offers/{id}/preview";
    const WHO: Who = Who::Person(&["crm_opportunity:read"]);
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let id = json!({ "id": req.param_i64("id")? });
        let mut data = req.run("crm.offer.preview", id).await?;
        data["preview"] = json!(true);
        data["path"] = json!("");
        Ok(Answer::page("crm/offer.html", data).at("/proposal"))
    }
}
impl Address for Open {                     // GET and HEAD, Area::Site, PRIVATE, WRITES_ON_GET, LEAVES_SITE
    const PATH: &str = "/d/{tag}";
    const WHO: Who = Who::Visitor("crm:demo_open");
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let tag = req.param("tag");
        if !tag_shape_ok(tag) { return Err(Refuse::NotFound) }         // before any write lock
        let record = req.method() == Method::Get                       // HEAD is redirected, not noted
            && !link_preview(req.user_agent())
            && !req.forms_closed().await;                              // a public sample notes nothing
        match req.run("crm.demo_link.open", json!({"tag": tag, "record": record})).await {
            Ok(v) => Answer::leave(v["demo_url"].as_str().ok_or_else(Refuse::failed)?),
            Err(e) if e.is_absent() => Err(Refuse::NotFound),          // unknown, forbidden, module off: one answer
            Err(e) => Err(Refuse::failed_with(e)),
        }
    }
}
```

`crm.demo_link.open` stays a visitor command; the target comes only from its answer. `is_preview` is also called by `proactive.rs` → `sdk::link_preview`.

**Offer opened (`offer_seen`)** is not in the first merge: that page is a `PublicPage` and moves with the second. There `crm` writes it itself, with today's event row (`crm_offer.opened`), today's conditions (GET, 200, a user agent that is no preview, nobody signed in) and today's actor, a system job. A visitor cannot run it. Open for that merge: a module makes no actor (a guard holds 0), so the kernel must hand it the site's own, with no rights.

## Booking `confirm`, every branch

```rust
const PATH: &str = "/b/{slug}/{block_id}/code";           // POST, Area::Site
const WHO: Who = Who::Visitor("appointment:visit");
const TAKES: Takes = Takes::Form(16 * 1024);
const CLOSED: Page = closed();                            // module or language off: booking's "closed", not "not found"

let Some((page, block)) = req.published_block("slug", "block_id", "booking")? else { return closed() };
let client = req.client();
if !self.limits.submit(client) { return many(600) }                          // 429
if let Some(wait) = self.limits.wrong_wait(client) { return wrong_many(wait) }   // 429
let booking = req.field("booking");
match req.run("appointment.confirm", input(booking, req.field("code"), req.base_url())).await {
    Ok(_) => done(booking),                                                  // 303
    Err(e) if e.is_invalid() => match e.root_code() {
        "hold.unknown" if self.is_done(booking).await => done(booking),      // the form sent twice
        "hold.unknown" => unknown(),                                         // 404, booking's own
        "code.burnt" => { self.limits.wrong(client); expired(&page, &block, booking) }  // 410
        "hold.expired" => expired(&page, &block, booking),                   // 410
        "code.wrong" => { self.limits.wrong(client); code_page(booking, tries_left(&e)) }  // 200
        _ => closed(),                                                       // 404
    },
    Err(e) if e.is_absent() => closed(),
    Err(e) if e.is_busy() => code_page(booking, busy()).status(503).retry_after(5),  // the same form
    Err(e) => Err(Refuse::failed_with(e)),
}
```

The limiter is the module's own until piece 6 (its place stays open). `is_done` and the booking's choices are the module's reads; today the server reads the table itself.

## Agent `chat`

```rust
const WHO: Who = Who::Person(&["agent:chat"]);
const TAKES: Takes = Takes::Json(64 * 1024);
const ALSO = &[("document", "storage:read"), ("attachments", "storage:read"), ("context", "page:read")];
const FINISHES: bool = true;                     // the turn is not cut when the client leaves

let input: ChatIn = req.json()?;                 // a named error per field
check_text(&input.text)?;                        // Refuse::field("/text", "maxLength", ..)
let pictures = self.pictures(&req, &input.attachments).await?;
let out = self.assistant.ask(req.actor(), input, pictures).await?;   // same turn_ref, same answer
Ok(Answer::json(out))
```

An empty `attachments` list needs no right, as today.

## The named read

A document names `{"read": "..", "narrow": {..}, "between": {..}, "after": ..}`. The answer is **several named parts**, each either **one value** or **rows, their count left out**; a list is just one part of rows. One address, `/v1/reads/{name}`, with the reader's right.

```rust
NamedRead::new("shop_product.list").rows("products", "shop_product", find).narrow_by(&["category"])
NamedRead::new("bazdid.overview")
    .value("totals", &["visitors", "views", .., "trend"])
    .rows("by_day", &["day", "visitors", "views"])
    .right("analytics:read").takes(&["days", "compare"]).load(overview)          // the date range
```

`devices` is four parts of rows, `paths` one, `live` values and rows together: no other shape. A node of a document names the part; at start the kernel checks that the part and its field exist. A part of records pages with `next` and may give `total`, as today's list does.

The answer carries `state`, for the whole answer: `data`, `nothing_yet` (nothing was ever there) or `nothing_here` (nothing for this question). An empty part simply has no rows.

In the move a visits read computes over the same 200 rows as today, so the numbers stay the same. A test with more than 200 rows shows it and says beside itself that this is a known fault; repairing it is a later job of its own, shown to the founder first.

Today's `ReadDecl` (seven reads, name plus route) **goes**: its reads become these and views look them up here; the second name for a route is not kept beside it. Piece 1 is done only when a named read has stood on one real page. The row Offers lists no records, so that proof (the product list, then `bazdid.overview` for the value shape) counts for the piece, not for the row.

Of the seven red server tests (15, section 21): six are answered, both new addresses declare their right and the tables of who reads what get their two rows (added, none loosened). The seventh is a changed input of `shop_product.create` and belongs to that trial.

## The shared names of the 13 rows

`CurrentUser` → `req.actor()`. `base_ctx`, `base_ctx_in` → the frame drawer. `not_found`, `server_error` → `Refuse`. `Problem` → `Refuse` (JSON under `Api`, a page under `Site`). `ClientKey` → `req.client()`. `FormState` → `.form(block, errors, values)`, the booking choices plain values. `RateLimiter` → piece 6.

## Merges and ceilings

1. **First:** only what Offers needs: `Who` with `Person` and `Visitor`, no body, `Answer` page, private and leave, `Refuse`, the order of addresses and the one frame drawer. At most **180 lines in the kernel and 150 in the server**; 179 lines leave the server. Names: `Address`, `Who`, `Request`, `Answer`, `Refuse`, `link_preview`. Doors of the row 7 → 0, calls 2 → 0.
2. **Second, before any other row:** `PublicPage` goes (five files in `crm`, `journeys`, `licenses`, `shop`); four names leave the sdk.
3. **Then one each:** forms, JSON, `ALSO`, `FINISHES`, `published_block`, the named read.

Counted today: 77 doors of these names (with `AppState` and `Decision`) in 16 rows, 70 outside this row; they close as each row moves.

## Open, not hidden

- The kernel's name for the site's own actor, for `offer_seen`.
- Agent's views list the record tables a person may open; that list is in the row "Dashboard shell" today.
- Lines are ceilings and estimates, not measured.
