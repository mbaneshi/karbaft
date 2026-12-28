# What a program declares (hypothesis of session F, 28 December 2026)

**Status: a working hypothesis to be criticised. Not decided, not approved, nothing to build from.** Written by session F in Persian at 04:13 Tehran, put into English by session 5 so that others can test it. Rows 4 and 9 come from reading only.

A program (a module) declares these thirteen things. The kernel, the server and the dashboard know nothing else about it.

| # | What | Today | Can it be data? |
|---|---|---|---|
| 1 | Id, version, and the names it needs from other programs | there, but the dependency is on the other program's code, not on a name | yes |
| 2 | Records: fields, personal data, retention, what the public sees | there | yes; adding fields only |
| 3 | Commands: name, input, permission needed, degree of autonomy | there | only the automatic create, edit and delete |
| 4 | Rules: between fields, between records, a condition for approval | missing | conditions only; no loops, no variables |
| 5 | The names of the permissions it brings | there | the name yes, granting never |
| 6 | Events it gives and listens to | there | yes |
| 7 | Scheduled work | there, from code only | only "N days later, this message" |
| 8 | What waits for a person | two separate doors: the inbox and the owner-work hook | yes |
| 9 | Public surface: page, a visitor's form in several steps with limits, a refusal turned into words, a block with live data | the page is there, the other three are missing | page and block yes, the form flow no |
| 10 | Dashboard surface: menu, list, form, a page of its own | list and form are generated, the rest is written by hand | list and form yes |
| 11 | Texts: a key, for every language | being moved | yes |
| 12 | Its own settings section | half | yes |
| 13 | Output: message and file, only through the kernel's ports | the server sends the message; there is no file field | choosing yes, defining no |

## Six rules of the contract
1. Every declared name lasts. A new name follows the rule of two releases: first read, then written.
2. A program names no language, country or currency. It gets them from the site.
3. A program doesn't touch another program's table: only a command, an event or a declared read.
4. A definition file can't grant itself anything. Permission, money, consent, deleting data and sending a message are only chosen.
5. Whatever is declared appears by itself in the API, in MCP and in the list of capabilities.
6. One door per kind. There are 16 ways to register today; the aim is about 13, and a new one comes only when an old one goes or merges.

## Evidence it has to stand against
- `refactor/booking-out-of-server`: `docs/measurements/booking-out-of-server/LIST.md` and `P1-P2.md` (rows 9 and 12, and who the visitor is).
- The warehouse shop made only from data (000d86c40, `experiments/data-only-shop/README.md`): none of its ten requirements was met whole.
- The small new module (1767b9dbd, `docs/measurements/change-cost/A1-ties.md`): 34 files outside itself.
