# Did a GET that moved into a module stop being open to read?

**No. None of them is stricter than before.** One staff address moved, and the server's old route asked the same question as the new door. Two booking pages would become stricter if they moved as they are; they have not moved.

Read in the code, nothing run. `train/4` be1fb55e7, `claude/inbox-door` 470cba183, `claude/tender-tesla-k25k7k-key-join` 150ec7121 (the MCP work; there is no branch `claude/mcp-1`). The door is `caller` in `crates/server/src/addresses.rs:204`: `is_enabled`, never `open_to_read`. `dev` bc7b0a2de has the same.

## What has moved

| GET | For | Old gate, in the commit before its move | New gate | |
|---|---|---|---|---|
| `/v1/offers/{id}/preview` | staff | `is_enabled("crm")`, `api/offer_preview.rs:31` in 460489e65 | `is_enabled`, `addresses.rs:204` | same |
| `/d/{tag}` | a visitor | none in the route; its command was refused while crm is off (`demo_link.rs` in 460489e65, `reads_after_end` lets in no visitor) | `is_enabled` | same |
| `/robots.txt` | anyone | none, `app.rs:1275` in a9624f707 | `karb-public` is built in: always on (`registry.rs:609`) | same |
| `/sitemap.xml`, `/rss.xml` | anyone | none, `app.rs:1278` and `:1298` in 81c15a45c | built in: always on | same |
| `/v1/inbox` (`inbox-door`) | staff | none, `api/inbox.rs` in be1fb55e7 | `karb-notices` is built in: always on | same |
| `/v1/outbox/failures` (`inbox-door`) | staff | none but the right, `api/outbox.rs` in be1fb55e7 | built in: always on, the same right | same |
| `/v1/api/proposals/{id}`, `/v1/api/openapi.json` (`key-join`) | a program's key | `is_enabled("mcp")` in `McpCaller`, `api/mcp.rs:94` in be1fb55e7 | `is_enabled`, `addresses.rs:324` | same |

The public pages of shop, licenses, journeys and offers were the modules' own before they became addresses. Their gate is still `shows` (`module_pages.rs:266` in d0d7891c7, `:318` now), and a buyer's open order still opens while the shop is off.
A record, a list and a module's read (`/v1/entities/..`, `/v1/reads/{name}`) stayed in the server and ask `open_to_read` (`api/entities.rs:41`, `api/views.rs:51`).

I looked for moved routes by comparing the server's routes in v0.18.30, v0.18.40 and d0d7891c7 with today's; no other GET has left.

## What has not moved and would become stricter

| GET | Asks of the module today | Behind the door as it is |
|---|---|---|
| **`/b/{slug}/{block}/done/{booking}` and `/ticket/{booking}`**, and the same under `/{lang}` | nothing (`booking.rs:1275`, `:1422`): a patient opens their confirmation and ticket while booking is off | "not found": **a patient loses their ticket because the clinic has not paid** |
| `/v1/fleet/status`, `/usage`, `/domain` | only the right (`api/fleet.rs`) | closed when `fleet` is off; ours alone, no customer sees it |

The first line is held by a test already: `booking_flow.rs`, `a_held_appointment_is_still_shown`, turns booking off and opens both pages. A move that closes them is red. The control room's three I did not look for a test of.

Not stricter if moved, for they ask `is_enabled` already: the studio's preview and starter, `/v1/mcp/types`, `/v1/api/names`, `/demo/{trade}`, booking's `code` and `cancel`.

## An older gap, not from any move

When a site's subscription to crm ends, its owner may read the offers, and the command `crm.offer.preview` answers them (`reads_after_end`), but the preview's address says "not found". It did before the move too. The studio's preview has the same gap (`api/studio.rs:144`).

## For F, two proposals

1. The door asks, for a signed-in person's GET, `is_enabled || open_to_read`, as `api/entities.rs:41` does. It closes the offer's gap, and no later move can bring this fault in. Writing stays closed: the command's own gate refuses it, and a GET runs only what reads.
2. Before booking's pages move: `done` and `ticket` keep opening while booking is off, by `readable_while_off`, as the buyer's order does. The page gate asks for that only on a path with `{token}`, and these say `{booking}`. The test above must stay green, unchanged.
