# Held as a lasting contract (2026-12-28)

`sv`'s reading (session F, not run) checked against the branch: **true.** It is two things, and they separate.

## Gone ahead: the order repair
`claude/pt-order`, draft https://github.com/mbaneshi/karbaft/pull/1416: the two commits 4f1be150 and 15fc9689, unchanged.
No new stored shape, no new config key. Nothing more of it is waiting here.

## Waiting here

| what | size | waits for |
|---|---|---|
| Portuguese lines for the cart and checkout (396032c6): `server/src/wording_pt.rs` | 179 lines | the text moves (`refactor/booking-own-words` and its shop step). The lines then belong in the shop module, in the by-code table; rewrite them there, do not merge this file |
| the consent line kept in the page's language (part of 396032c6) | few lines in `shop/src/order.rs`, `order_pages.rs` | the same move; it can go alone sooner |
| outreach reads the site's country's numbers (1f8c40d3) | 7 files | not looked at in this pass; not part of the order repair |

## A defect that stays on dev while this waits
An order placed on the site's base language stores the **Persian** consent line in `agreed_to`, also when the page
the buyer ticked was not Persian. Seen on dev with `base = "en"` (throwaway test, not committed). A Persian site is
right. It is not Portugal's alone, and `pt-order` does not fix it: with `base = "pt"` the fix also needs the
Portuguese consent line.
