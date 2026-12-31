# redirects without SQL: the numbers, and the next door

By `accounts`, 30 December.

## What it cost

| | first set | measured |
|---|---|---|
| Kernel lines, net, against dev | 60 | +85 |
| Lines in the kernel circle | 22, or 37 once | +28 |
| 404 answer, 1,000 rules | at most 1 ms more | +0.4 to +0.5 ms |

The 404 answer, release build, median, three runs on one machine:

| Rules | dev | now |
|---|---|---|
| 100 | 1.8 to 2.0 ms | 1.9 to 2.1 ms |
| 1,000 | 4.7 to 5.2 ms | 5.2 to 5.7 ms |
| 1,000, 1,000 answers eight at once | 1.75 to 1.81 s | 2.0 to 2.2 s |

A live page does not read the rules.

An earlier form took about twice as long at 1,000 rules. The cause was not the
sort: the SQLite driver copies every column of every row, and the read took
five where the rules are one. `Records::find_as` now reads the data alone;
`find` gives whole rows.

Of two rules for one address the older one answers, as before. "Older" is now
`created_at`, so the two orders differ only if the server's clock stepped back
between the two saves.

## Who takes the connection

Two counts, side by side, over the modules' source, tests apart. The first is a
guard and may only fall; the second is only printed.

- 433 places take the connection directly (`.conn()`).
- 390 calls go to functions declared to take a connection or a pool, passing one
  through included. Found by name, so it is not exact: a helper renamed to a
  common name (`load`, `get`) would drop out of it, and a method of the same
  name elsewhere adds to it. It is a trend, not a total.

Where the `.conn()` places go is counted by a second, rougher script (408 places; it stops at
a file's first test module):

- 170: the module's own SQL (`execute`, `fetch…`). They fall with the SQL.
- about 26: the site's country, currency and time zone: `ensure_rial` 9,
  `country_in` 7, `currency_in` 5, `zone_in` 3, `mobile_in` 2.
- 3: `outbox::enqueue`.
- the rest: the modules' own helpers that pass the connection on.

**The one kernel door that frees the most places:** the site's country,
currency and zone, asked for without a connection. No code for it now.
