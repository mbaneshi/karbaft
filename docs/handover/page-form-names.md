# Step 2, the page's form: names, for F

Read at `6ca9b6ebb`. Nothing inside is built.

## What stands and stays

A page with `intake` already takes its form: same origin, the hidden field,
the intake fields only, `<record>.intake` as a visitor, the page again with
`errors` and `values`, `sent`, the closed notice. A public sample refuses the
send before any handler. A template gets no new name.

## What the server still writes by hand, by a module's name

`ADDRESSED` (order's own address and its `token`), `of_module_page` (the field
`page`), `CHOSEN` (`payment_method`), `BUYER` (the limits), and the path list
behind "a refusal is a redirect here".

## Names

`PublicPage.intake: Option<&str>` becomes `form: Option<Form>`:

```rust
pub struct Form {
    pub record: &'static str,                   // today `intake`
    pub fills: &'static [(&'static str, Fill)], // written over what was posted
    pub chosen: &'static [&'static str],        // not posted: sent empty
    pub then: Then,
}
pub enum Fill {
    Path, // the page's own path (today `page`)
    Key,  // made from all that was sent; the same send, the same key
}
pub enum Then {
    Sent,             // <path>?sent=1
    At(&'static str), // "/orders/{key}?placed=1", {key} from Fill::Key
}
```

- Shop: order `fills: [("token", Key)]`, `chosen: ["payment_method"]`,
  `then: At("/orders/{key}?placed=1")`; request and payment note
  `fills: [("page", Path)]`, `then: Sent`.
- Redirect or redraw after a refusal: by the address's `private()`, so the
  order's and the checkout's page say it. The path list stays for counting.
- Limits are step 5's: no name here. `BUYER` goes with them.
- Start refuses: `At` with `{key}` and no `Fill::Key`; `At` that is not a path
  of this site.

## Not in this step

A form that runs any other command than an intake. An address that answers a
page's form by itself (`Takes::Form` with `Who::Anyone` stays refused).

Public names added: `Form`, `Fill`, `Then`. Changed: `PublicPage.intake`, one
line in each module page.
