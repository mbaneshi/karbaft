# 0609 — Money per site: one currency, minor units, stored names kept · one-way

**Status.** Accepted 2026-12-26 by the founder ("yes, i agree, merge the money work when it's green", answering the three rules of the one-way part: a stored amount counts the smallest unit of the site's currency, the currency is fixed when the site is made, an order keeps the currency it was placed in). The acceptance covers the merge into dev; it does not open euro (M4), move any customer site, or start the module-schema mechanism of #605. Amends [0003](0003-money.md): it does not choose again what 0003 chose (integer amounts next to an ISO currency code, toman for display only); it says how the code gets from `*_rial` names to that. Part of #609. Built in the money steps M1 to M3 of the PR that carries this record; not built yet: packs that name their currency (decision 6), the dated rates table (decision 9), and the opening of any currency but rial (the last step, M4).

**Context.** ADR 0003 says amounts are "always stored next to an ISO currency code". The code was half way:
- `crates/core/src/money.rs` had `Money { minor_units, currency }` and four currencies (rial with 0 decimals; AED, USD and EUR with 2).
- The payments capability already takes `Money`, and `payment_intent` has a `currency` column whose migration states the rule this record copies: `amount_rial` "holds minor units of `currency` (a later cleanup may rename the column)".
- Everything else says rial in its name, its label and its text, and a site has no currency of its own. A first shop outside Iran needs prices in euros.

What holds money today, read as struct and SQL (not counted):

| Place | How it is stored | Whose money | Verdict |
|---|---|---|---|
| Shop product and delivery method `price_rial` | JSON document field, read by `json_extract` in the catalogue and cart queries | the business's price to its buyers | the site's currency |
| Shop order lines, `items_rial`, `delivery_rial`, `total_rial` | JSON document; the order trigger names these fields and refuses changes | what the buyer was shown, fixed at placing | the order's own currency, never converted |
| Appointment service `price_rial` (optional) and `price_text` | JSON document; `price_text` is free text | the business | the site's currency |
| CRM opportunity values (`estimated_value_rial`, `won_value_rial`) | JSON document | the business's sales | the site's currency |
| CRM offer `price_rial` and recorded payment `amount_rial` | SQL columns of the module's own tables | the business's sales | stay rial; closed on any other currency |
| Building charges: rent, deposit, ledger lines | JSON documents and ledger lines, Jalali months | landlord and tenants | stay rial; closed on any other currency |
| Plans, plan purchases, refunds, entitlement purchases, the wallet, the ledger, the wallet price list | SQL columns (migrations 0011, 0017) and command inputs | the operator's own billing | stay rial; closed on any other currency |
| AI cost columns (`*_cost_rial`, with a `currency` column) | SQL | platform cost | stay rial |
| Payment intent `amount_rial` and `currency` | SQL | any gateway payment | already minor units of its currency |
| Engine budgets in USD micro-units | integers | AI run cost | a third unit, never a price; untouched |
| Licence and journey `amount` | text as a government catalogue states it | not our money | untouched |

There is no VAT field. The only tax-shaped thing is `einvoice_ref`, a text reference left for the national e-invoice adapter.

**Decision.**

1. **What the integer counts.** A stored amount is a whole number of minor units of a currency: whole rials for IRR (exponent 0), cents for EUR. `Currency::exponent` is the only place that knows. Toman is display for rial only: shown on screens, never stored, never sent to an adapter.
2. **One currency per site, fixed when the site is made; the stored row always wins.** The config key `currency` is read by the first command that runs with a config on a new database; that command writes the row (`settings`, group `currency`), rial included. A database is new when it has no event and no user. After that the stored row always wins: a different key, or a missing key, changes nothing and is reported loudly (a log line). A site from before the row gets rial written once, whatever the key says. The row is never deleted. A wrong currency on a fresh site is put right by making the site again; an operator command to change it comes only when somebody needs one (see the redenomination paragraph). Every host command that opens the database with a config (`migrate`, `create-user`, `create-owner`, `set-phone` and the server start) stores it.
   **A rial site gets no `currency` key and must not get one while a way back is wanted.** Older programs refuse an unknown config key (`Config` denies unknown fields), `IRR` included. The bare way back (start the older program on the upgraded database) is to v0.18.35 only: v0.18.34 does not start on a database that has gone through #1376's migration, so to v0.18.34 only the backup from before the upgrade works, and its config file is separate from the database. Provisioning writes the key only for a site that is not rial, and asks the program first.
   **Until the last step the config accepts only `IRR`**, so no version with half the work can run a euro site. The last step (M4) opens the others.
3. **What stays rial, closed and not converted.** The operator's own billing (wallet, plans, module purchases, AI cost, the e-invoice reference) and the building ledger count whole rials. On a site whose currency is not rial the server refuses them with `currency_closed` before any provider is asked, the screens are hidden, and an address opened by hand says one sentence. CRM offers and recorded CRM payments (whole-rial SQL columns of the module's own tables) are closed the same way. Nothing is converted. Opening any of these for another currency is a separate decision of the founder.
4. **Records fixed forever carry their currency.** A shop order gets an additive `currency` field (absent means rial, skipped when rial), written at placing from the site's currency (a `currency` a buyer posts is dropped at the public door and the site's is written; only a direct `shop_order.create` that carries one is refused), locked by a trigger once the order has a number (`CREATE TRIGGER IF NOT EXISTS`, run with the module's other setup at every start). Products and the other records that follow the site carry none: they follow the site. An exported order explains itself. Ordinary changes to a rial order do not fire the trigger; giving a placed order a currency afterwards is refused.
5. **Stored names are kept; every answer that carries an amount carries its currency.** The JSON keys (`price_rial`, `total_rial` ...) stay as the stored name of "minor units of the site's currency", as `payment_intent` already does; no stored rename happens in this program, and a rename is its own record when no rial-only reader is left. The cost: `price_rial` holds cents on a euro site, said here and in the module notes. So that no reader is misled by the name: catalogue answers, generated agent reads and public product data carry `currency`; the schema keyword `x-money` (ADR 0032: a keyword comes with its consumer, here the generated reads and the dashboard) marks an integer field as an amount (integer fields only) and says its currency is the record's own `currency` when the schema has one, else the site's; the labels lose the unit and the dashboard writes it from the site's currency.
6. **Packs (not built yet).** A pack that carries prices names its currency; `karb pack apply` refuses a pack whose currency differs from the site's, before writing anything. Written before M4.
7. **Payment adapters convert in one place.** Callers pass `Money`. Each adapter turns it into its wire form and back using `Currency::exponent`, and nowhere else: Zibal and ZarinPal take whole rials; ifthenpay takes a decimal string (its two-decimals rule is right for euro and must read the exponent when a three-decimal currency arrives). Toman reaches no adapter.
8. **VAT.** The stored price is the price the buyer pays. No VAT field is added and none is computed; the VAT split belongs to the invoicing adapter, from a rate in the country profile, when an invoicing consumer exists.
9. **Rates.** The dated rates table of ADR 0003 is not built and this record does not build it. No amount is converted between currencies anywhere. A wallet top-up paid in a foreign currency has no credit rule; it stays closed.
10. **Where an amount is shown or sent.** One formatter and one parser (core): rial as it always was (toman text), other currencies in the language's own separators and sign. Public product data carries the site's currency code and the price in major units as text (`"19.99"`, never the cent count). A visitor types toman on a rial site and euros on a euro site; the catalogue compares stored minor units. The dashboard reads the currency once from the site-info answer: until it is known amounts show without a unit and money inputs stay off; it never assumes rial.

**Iran's redenomination (named in #609).** What follows rests only on the shape every redenomination has (a new unit worth a fixed number of old ones, usually under a new currency code, with a period when both circulate); the details of Iran's law and its new unit are **unverified**.
- *What a site does on that day.* Its stored numbers count whole old rials, tagged `IRR`. Nothing breaks on the day: they stay readable as old rials for as long as `IRR` keeps meaning the old unit. The new unit enters as a separate currency with its own code and exponent. An order placed before keeps its own currency (absent means `IRR`) and stays readable; an order placed after carries the new code.
- *The honest answer is one planned conversion per site, later.* The amounts that follow the site's currency (products, delivery prices, service prices, CRM values) are rewritten once, with the switch of the site's currency row, in one transaction, by an operator command each module takes part in. That command does not exist; this record defers "an operator command to change a site's currency" until somebody needs one, and this would be the need.
- *What is in the way.* (1) The currency is fixed for good, with no conversion command. (2) An absent `currency` means `IRR` for ever: so the new unit must **not reuse the code `IRR`**, or every old order would be misread; if it must, each old order gets an explicit tag in the conversion. (3) The closures of decision 3 are keyed on `IRR`: after the conversion an Iranian site would not be `IRR` and the wallet and plans would close; "rial only" must then mean "the Iranian unit, old or new". (4) The meaning of toman as display (ten rials) may change; unverified.
- *What this record does about it now.* Nothing in it blocks the conversion. Two things must not be done meanwhile: reusing the code `IRR` for a new unit, and rewriting amounts by hand, module by module.

**Steps, each safe alone, each with what happens when the program is rolled back to the version before.**

| Step | Change | Rolled back one version |
|---|---|---|
| M1 | The `currency` key (accepts only `IRR`), the row written once at creation, `currency_in` on the module surface, the report line | The older program refuses a config that names the key; every site is rial and needs none; the row it leaves is ignored |
| M2 | An order carries its currency and is locked once numbered; the CRM offer and payment commands refuse on a site that is not rial | The same stored data and keys; every site is rial; the extra field is skipped for rial |
| M3 | One formatter and one parser; public data, catalogue answers and generated reads carry the currency (`x-money`); the closures of decision 3 and the dashboard; lists and the order view | Shape of answers and screens only; every site is rial |
| M4 (last) | Packs name their currency; the config opens the other currencies; the first site that is not rial is made | A program from before M1 refuses the config key. `karb-ctl rollback` puts back the pre-upgrade database as well as the version, so orders placed after the upgrade are lost on a rollback |

The upgrade test (a database made by the previous release with orders in several states, upgraded, then the way back) runs before M4.

**Consequences.**
- No migration, no new table, no stored name renamed: the one-way part is the meaning of the stored number, already taken by `payment_intent` and 0003.
- The code lies a little by name (`price_rial` holds cents on a euro site) until a later record renames; labels must not say rial.
- The API contract moves 1.2.0 to 1.3.0: the hashes of `shop_product.create` and `shop_product.update` change because the product schema carries `x-money` and shorter labels.
- Currencies beyond AED, USD and EUR (three-decimal ones such as BHD, KWD, OMR and IQD, and others) need entries with the right ISO 4217 exponents (to check each); `ALL` and `exponent` are the only places.
- A euro site on the partner's own server upgrades without our seeing its data: it never held rial data, so there is nothing to convert, and M1 to M3 add no migration.

**Open for the founder.** (1) Whether the stored names that still say rial stay for good (advice: yes). (2) Whether any site will ever need plans or the wallet in euro (assumed no; closed). (3) The conversion of Iran's redenomination: a separate decision with its own plan.

**Reversal.** M1 to M3 are additive and removable. Decisions 1, 2 and 4 (the meaning of the integer, the fixed currency, an order's own currency) and 5's kept names are the one-way part.
