# Limits in the server today (`dev` 97fed9c54)

"Address" is the client's IP (IPv6 by its /64). All counts are in memory and a restart forgets them, unless marked **table**. "429" comes with `Retry-After` where noted (+R).

| What is counted | Key: number / window | A person gets |
|---|---|---|
| Form sends | address: 5 / 10 min | 429 "too many tries" page +R |
| Store sends (order, request, payment note) | address: 60 / 10 min, stored or not; 20 new orders; address+subject (hashed): 5 | the page again, limit marked |
| Payment notes on one order | order: 5 in all (**table**) | field error |
| Booking holds and confirms | address: 30 / 10 min | 429 page +R |
| Booking codes by SMS | address: 5 / h; phone: 5 / h (the member counter); site: 30 / h (config) | `booking.codes_limited` +R |
| Member sign-in codes | phone: 5 / h; address: 10 / h; site: 100 / h (config); resend after 60 s (**table**) | 429 "too many requests" +R; "wait N seconds" |
| Staff sign-in codes | phone: 1 / 60 s, 3 / 15 min, 10 / day; address: 10 / h; site: 100 / day (config) | `auth.too_many_codes` +R |
| Wrong codes (booking, member, staff: three counters) | address: 20 / 15 min, failures only | `…wrong_limited`, `auth.too_many_attempts` +R |
| Tries on one code (booking, member, staff, chat notices) | the code: 5 (**table**) | code is spent |
| Failed passwords | address: 10 / 15 min; username: 20 / 15 min | `auth.too_many_attempts` +R |
| Password hashing at once | site: min(4, cores), 2 s wait | 429 |
| Chat link redeem, wrong codes | chat user: 5 / 10 min; site: 20 / 10 min | 429 +R |
| Calls with a key (MCP, keyed) | key: 120 / min | 429 +R |
| Changes waiting for approval by key | site: 20; per key on keyed calls: 10 (**table**) | refused |
| Member uploads | member: 120 / h, one at a time; 1000 files, 100 MB (**table**) | 429 |
| Fleet check-in | registered key: 20 / min | 401 |
| Inbound webhooks | provider: 600 / min; provider+address: 120 / min | 429 |
| Visit beacon | address: 60 / min | 429 |
| Plan checkout | address: 10 / 10 min | 429 page +R |
| Hub (a separate program) | Bale user: 10 / min | one notice, then silence |

Not listed: the assistant's money budgets (`engine`, in tables), which count cost rather than calls.
