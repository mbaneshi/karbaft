# The country file: its shape, before any code reads it

Session `provision-fixes`, 28 December, job 4. **Nothing reads the new keys. No name here is taken until you say so.**

**Budget (estimate, not measured):** names `core::sdk` +0, migrations 0, stored values 0; kernel about +60 lines, server about -15.
The kernel has **2 lines of room** after the repair, so the reader needs either a line claim (your or the founder's word) or an equal
removal I do not see today.

## The file

One per country, the one that exists: `countries/<CC>/profile.toml`. Compiled into the program (a new country is a new file and a
release, no new code), so a site never depends on a folder beside the binary. `karb-provision` keeps reading it as now.

The real sample, Portugal. Lines marked `new` are not in today's file.

```toml
lane = "foreign"

[country]
code = "PT"
timezone = "Europe/Lisbon"
phone_country_code = "351"

[phone]                          # new: how a typed number is read and stored
stored = "international"         # "+351912345678"
mobile = "9########"             # a bare number of this shape is this country's
foreign = true                   # numbers of other countries are taken too
example = "+351 912 345 678"     # shown when a number is refused

[language]
site = "pt-PT"
dashboard = "pt"
dashboard_offered = ["pt", "en"]

[calendar]                       # new
pages = "gregorian"              # "gregorian" | "jalali", for pages in the site's language

[money]
currency = "EUR"

[forms]                          # new: what an address form asks
postcode = "####-###"            # "#" is a digit
regions = []                     # empty: the form does not ask

[legal]
company_id_label = "NIPC"
footer_fields = ["legal_name", "company_id", "address", "email"]

[dns]
mail = "routing-only"

[providers]                      # adapter names, in order; a name alone switches nothing on
payments = []
card = []
sms = []
email = []
invoicing = []
```

Iran would be the same file with: `lane = "iran"` · `IR`, `Asia/Tehran`, `98` · `stored = "national"` (`09121234567`),
`mobile = "9#########"`, `foreign = false`, `example = "0912 345 6789"` · `fa-IR`, `fa`, `["fa", "en"]` · `pages = "jalali"` ·
`IRR` · `postcode = "##########"`, the 31 provinces · providers `payments = ["zibal", "zarinpal"]`, `sms = ["kavenegar", "smsgate"]`.

## What "a new file and no new code" can and cannot mean

A third country is only a file **if** it uses a language the program has (fa, ar, en, pt), a currency the program opens (today
**only IRR**: even Portugal's `EUR` is refused by the program), one of the two calendars, and providers that have an adapter. A new
language, currency or adapter stays code.

## Yes or no, for you (and the founder where it lasts)

1. **The names above** (`[phone]`, `[calendar]`, `[forms]` and their keys): yes as written?
2. **Lane.** A site's config wins over the file; the file answers when the config says nothing. For Portugal that would turn a `PT`
   config **without** a `lane` line from `iran` (today) to `foreign`. `karb-provision` always writes the line; a hand-made config
   might not. Yes, or must the config's silence stay `iran`?
3. **Calendar.** Today it follows the page's language, not the country. Keep that, and the key only names it for the site's own
   language: yes?
4. **Refusal sentences** (bad number, bad postcode) are fixed wording per country today. They stay word for word for IR and PT; a
   third country gets one general sentence with its `example`. That sentence is new visible wording: yes?
5. **The line claim** of about 60 in the kernel: yes, or should the reader wait until something leaves the kernel?

## How "byte for byte" would be shown

Before the old rules are deleted, one test runs the old and the file-driven phone and postcode rules over the same generated inputs
for IR and PT and requires equal answers; `store_country`'s rows are already held by `store_country.rs`.
