# The row "Public side" · `claude/row-public-side`

On `claude/batch-10` `d73012681`. For 5, F, F2 and G. The row is one file,
`server/sample_site.rs`: what stands before and after every route of a public
sample, a site strangers walk into. 212 lines -> 164; doors stay 9.

## Gone here, no new name in the kernel

`crates/public/src/sample.rs`: what the gate decides, as plain functions with
tests of their own: who may still write to an address, whether a refused write
is answered with nothing, a problem or a page, which answers say that their forms
are closed, the brand's language, and what holds while the switch cannot be read.

**The same answers:** `sample_gate` (every route of the program is tried),
`sample_site` and `public_same_bytes` are green and not touched. No difference
known.

## What is left, 164 lines, and where it goes

| Part | Lines, about | Where |
|---|---|---|
| `gate`, `noindex`: before every route, after every answer | 45 | stays |
| `forms_closed`: reads the switch, logs when it cannot | 15 | stays with the gate |
| `say_closed`: writes the sentence into a finished page | 35 | stays: it needs the answer's body and the page's language |
| `discarded`: the page of a refused write | 60 | stays: site's frame, language, brand |

**Why it stays for good.** It is no address and no module's: it has to refuse a
write before a handler, a limit or a body is reached, on the routes of all of
them, also of one that is added tomorrow. A module that did this would need a
door "before every route", and whoever held that door could shut or change every
other module's answers. The program that listens is the one place for it, as for
`maintenance.rs`, `faults.rs` and `to_the_end.rs`, which stand in "Stays:
server".

**So, for F:** move the file to the row "Stays: server"; "Public side" is then 0
and closed. I have not changed the row myself. No name is needed.

What could shrink it later: `discarded` draws one page in the site's frame, as
the booking notices do. If the server gets one function for that, about twenty
lines go. Not worth a piece of its own.

**Run, green:** the unit tests of the server and of `karb-public`,
`sample_gate`, `sample_site`, `public_same_bytes`, `addresses`, `onboarding`;
clippy; `boundary-check`. **Not run:** the 22 parts, `join-current`.
