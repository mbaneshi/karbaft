# redirects without SQL: the numbers, and the next door

By `accounts`, 30 December.

## What it cost

| | first set | measured | accepted |
|---|---|---|---|
| Kernel lines, net | 60 | +81 | once |
| Lines in the kernel circle | 22, or 37 once | +28 | once |
| 404 answer, 1,000 rules | near 6 ms | 12.5 ms | yes |

The 404 answer, release build, median of 201 requests on one machine:

| Rules | before | first commit | now |
|---|---|---|---|
| 0 | 1.6 ms | 1.8 ms | 1.7 ms |
| 100 | 2.2 ms | 3.2 ms | 2.7 ms |
| 1,000 | 6 ms | 16 ms | 12.5 ms |

A live page does not read the rules. Tried and not kept: without the sort
10.9 ms, without the unused columns 10.4 ms.

Of two rules for one address the older one answers, as before. "Older" is now
`created_at`, so the two orders differ only if the server's clock stepped back
between the two saves.

## Who takes the connection

Two guards, side by side, over the modules' source, tests apart. Both may only
fall.

- 431 places take the connection directly (`.conn()`).
- 398 calls go to functions declared to take a connection or a pool, passing one
  through included. Found by name, so it is not exact: a helper renamed to a
  common name (`load`, `get`) would drop out of it, and a method of the same
  name elsewhere adds to it. The guard says so in its own text.

Where the `.conn()` places go is counted by a second, rougher script (408 places; it stops at
a file's first test module):

- 170: the module's own SQL (`execute`, `fetch…`). They fall with the SQL.
- about 26: the site's country, currency and time zone: `ensure_rial` 9,
  `country_in` 7, `currency_in` 5, `zone_in` 3, `mobile_in` 2.
- 3: `outbox::enqueue`.
- the rest: the modules' own helpers that pass the connection on.

**The one kernel door that frees the most places:** the site's country,
currency and zone, asked for without a connection. No code for it now.
