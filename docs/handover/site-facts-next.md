# `site()`: name, address, sample, languages. Who asks today

Read only, on `claude/settings-group` (6d4612b7c). Paths are under
`crates/server/src/`; rows are those of `docs/architecture/LEAVES.md`. Found by
searching for these readers, so a reader by another name is missed.

| Row | name | address | sample | languages |
|---|---|---|---|---|
| Agent and brief | `proactive.rs:514` | `brief.rs:694`, `api/bot.rs:385`, `api/brief.rs:135` | | |
| Booking | `booking.rs:552`, `:925` | `booking.rs:845`, `:1162` | | |
| Sign-in and staff | `phone_codes.rs:116` | `api/auth.rs:82` | | |
| Members and plans | `end_users.rs:612` | `end_users.rs:422` | | `end_users.rs:614` |
| Studio | `studio_brand.rs:60`, `:119` | `studio_brand.rs:116` | | |
| Dashboard shell | `api/onboarding.rs:355` | | `api/onboarding.rs:406`, `:426` | |
| Search engines (the server asks for it) | | `app.rs:1274`–`1355` | `app.rs:1279`, `:1299` | `app.rs:1282` |
| Page builder; Files; Wallet's shop front | | `public.rs:353`; `storage.rs:304`; `pay.rs:154` | | |
| Languages | | `language.rs:515` | | `language.rs:544`, `:556` |

F's list says eight rows; this finds more. I did not work out which eight F meant.

**Personal or secret:** none of the four. They are what a visitor sees (the name,
the address, the sample notice, the published languages).

**When the site has none:** name is never empty, it is «سایت من» until the owner
writes one (`core/settings/site.rs`). Address is the config's `base_url`, which is
required. Sample is false without the marker file. Languages is the base
language and an empty list.

**First real user:** Search engines, under way in F's list. It needs the address
and the ready languages. The other two can wait for their first row.
