# The country file: its shape, before any code reads it

Session `provision-fixes`, 28 December, job 4. **Nothing reads the new keys. No name here is taken until you say so.**

**Budget, the files outside the kernel (estimate, not measured):** `core::sdk` names +0 (`Country` stays the name and becomes the
value) · 1 new small crate `countries` (the files and their parser) · migrations 0 · stored values 0 · **kernel about even, -20 to
+20 lines**: it keeps one reader of digits, one normalizer driven by the value, the value's type and the stored row; the two fixed
rules, the refusal sentences by country and every country's name leave it.

**"Smaller" is not promised.** The Iranian rule is also asked for by name in places that do not ask which country the site is in:
10 calls in `core` (redaction, the SMS provider, sign-in, entity fields), `crm` (notice, nudge), `channels` and `server`
(proactive). To stay byte for byte they get the program's **home** rule, handed in from the Iran file, not the site's rule.
`normalize_ir_mobile` is also a name in `core::sdk`; renaming it is a later word of yours.

**`Country` as a public name:** modules `shop` (`address.rs`, 4 lines: the postcode and regions become part of the value) and
`crm` (`channel.rs`, 3 places). The server names it on 7 lines, the kernel on 31.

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

## Answered by 5 (28 December)

Names: yes as written. Lane: the file answers when the config is silent, and the start writes one line saying so. Calendar: as
today, the key only names it for the site's own language. A third country gets one general sentence. The 60 kernel lines: no,
the files stand outside the kernel.

## The general sentences, for a third country only

IR and PT keep their sentences word for word. Arabic is not written here.

| | A refused number | A refused postcode |
|---|---|---|
| fa | این شماره پذیرفته نشد. مانند این نمونه وارد کنید: {example} | کد پستی پذیرفته نشد. مانند این نمونه وارد کنید: {example} |
| en | This number was not accepted. Enter it like this: {example} | This postcode was not accepted. Enter it like this: {example} |
| pt | Este número não foi aceite. Introduza-o assim: {example} | Este código postal não foi aceite. Introduza-o assim: {example} |

The postcode's example is a new key, `[forms] example`, beside `postcode` (`"1234-567"`).

## For the release note

> A site's lane now comes from its country file when the site's config has no `lane` line, and the start says so in the log.
> **Before installing on an existing Portuguese site, look that its config has `lane = "foreign"` or `lane = "iran"` written.**
> Without the line it moves from the Iran lane to the foreign one.

## How "byte for byte" would be shown

Before the old rules are deleted, one test runs the old and the file-driven phone and postcode rules over the same generated inputs
for IR and PT and requires equal answers; `store_country`'s rows are already held by `store_country.rs`.
