# `site()` run by use (second session: accounts)

**Verdict: YES.** `54560164c` (`claude/module-settings`), 31 December 2026. All data invented; no 22 parts.

## What was run

| what | result |
|---|---|
| sites made by v0.18.35, v0.18.54 and this commit: Iran, Portugal without SMS, Portugal with an SMS entry (nine sites) | `site()` equals the single readers on each; `mobile()` and `ensure_rial()` too |
| 6000 numbers under Iran and 6000 under Portugal, right and wrong (176 and 1301 taken) | `site.mobile()` equals `mobile_in` on every one |
| rial, euro, dollar, dirham | open in rial only; the refusal is the old one |
| country, currency and settings rows rewritten together while 3000 requests read `site()` twice each | no request saw a mix or a change; 1168 times the next request saw the new one |
| each of the four rows absent, broken or odd, alone; 3000 combinations | differences only for the zone row, below |
| unknown country; unknown language | error, as `country_in`; Persian, as before |
| ten faults planted in `site_facts.rs` | the maker's `site_facts` test catches nine |

The currency key still takes only rial, so a euro site exists only as a written row. `Site` has no `lane` field, and
`lane` is not touched by this commit.

## Where it differs (hand-written zone rows only)

| stored `timezone` row | before | with `site()` |
|---|---|---|
| `{"name":5}` or `{"name":true}` | `zone_in` errors | Tehran |
| `{"name":"Europe/Lisbon",}` or `{name:'Europe/Lisbon'}` | `zone_in` reads Lisbon (SQLite takes JSON5) | error |

Without those four values: 0 differences alone, and in 3000 combinations 1115 the same and 1885 failing both ways (the
accepted change: one bad country or zone row fails the whole read). A start of the server writes the country and zone
rows again from the config, so such a row comes only from editing a running site's database.

## One thing to know (read in the code, not run)

`leads` now takes the alert's language from `hook.site()`. A broken zone row therefore fails saving a lead there, where
`base_lang` read the languages row alone and fell back to Persian.

## Not caught by the maker's test

`country["sms"] == true` turned into `!= false`: no test has a country row without a boolean `sms`. The program always
writes one.
