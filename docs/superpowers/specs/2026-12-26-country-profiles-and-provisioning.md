# Spec: country profiles and one-command provisioning (foreign lane, Europe first)

**Status:** draft for review. Nothing here is built. **Decision owner:** the founder. **Related:** ADR 0029 (foreign lane), `2026-12-24-foreign-adapter-facts.md` (what each provider needs), `2026-12-21-foreign-adapter-contracts.md` (payment, money, inbound contracts), issue 1364 (config blocks for foreign providers).

## 1. Intent

A business in another country should get the same kind of site we give in the home market, adapted to its country: its language in the site and in the dashboard, its currency, phone format and legal footer, its local payment and messaging providers, and mail and DNS set up the way that country's businesses expect. The first country is Portugal. The work must be done once for Europe, not once per country. The goal is that a new country becomes data plus a small number of adapters. That is **not true today**, see section 6a.

## 2. Goals, non-goals, anti-goals

**Goals.** One command creates a customer site for a country from that country's profile. The site and the dashboard open in the country's language by default. Country knowledge (language, currency, phone, legal fields, providers per capability, DNS and mail recipe, starter packs) lives in data files. Common European rules (privacy and cookie text, VAT, SEPA, card payments) are written once and shared.

**Non-goals.** A self-service sign-up page. Choosing a customer's provider for them (ADR 0029 point 3: per client and per market). Changing any adapter of the other lane. Hosting policy (which server a real customer lives on) is separate and decided by the operator.

**Anti-goals.** A secret in the repository, in a log, in a profile file or in an error text. Country logic in the kernel as `if country == ...`. A profile that switches a provider on without that site's own keys. Customer data of two customers in one database or one backup.

## 3. The model: three layers

1. **Common (Europe).** Privacy and cookie wording, VAT fields, euro and SEPA, the card option. Written once.
2. **Country profile** `countries/<CC>/profile.toml`, plus the country's starter packs and mail and DNS recipe. One small folder per country.
3. **Customer.** Name, brand folder, domain, owner, keys. Never in the repository.

A later layer overrides an earlier one; a profile may only add or narrow, never remove a common rule.

## 4. The profile file (shape, not final)

```toml
code = "PT"
lane = "foreign"                 # fixed when the site is made
[language]                       # language, country and currency are three separate settings
site = "pt-PT"                   # base language of the pack
dashboard = "pt"                 # default language of the dashboard
[country]
phone_country_code = "351"       # whose phone numbers
timezone = "Europe/Lisbon"
[money]
currency = "EUR"                 # never derived from the language or the country
[legal]
company_id_label = "NIPC"        # shown beside the legal name in the footer
footer_fields = ["legal_name", "company_id", "address", "email"]
[providers]                      # capability -> adapter ids, in order of preference; names are data
payments  = ["local-methods"]    # example id: the adapter for the country's local methods
card      = ["card-checkout"]    # optional per customer, behind that customer's own eligibility
sms       = []
email     = []
invoicing = []
[dns]
mail = "routing-only"            # one of: none, routing-only, sender
```

The loader reads a profile and the customer's overlay and produces the site's config, key folder layout and mail and DNS records. A provider named in a profile is only a default: a site has it when its configuration lists it and its key files exist.

## 5. Provisioning command

`provision --country <CC> --customer <slug>` (one script, idempotent, with a rollback):

1. read the profile and the customer overlay;
2. write the site config before the first start: lane, country, timezone, base address;
3. create the instance on the chosen host (the existing lifecycle tool), key folder empty and root-only;
4. place the brand folder, apply the country's starter pack, check that the first page renders in the country's language;
5. write the web-server block and print the DNS and mail records to add (never change DNS itself);
6. print the owner setup command for the customer to run (the setup link is a secret and is not stored).

Each step names what it changes and how to undo it.

## 6. What the profile needs from the product

- **Dashboard language per country.** Today the dashboard has two languages. Each country adds one; the default follows the site's base language. This is a product task, one language at a time, Portuguese first.
- **Provider selection from configuration** (issue 1364): the config blocks and registration that let a site list its providers.
- **Legal footer fields** driven by the profile, so the pack does not hard-code a country.

## 6a. Why a new country is not yet "a folder, not a release"

Today a country still needs product work, in every case:

- About 1,505 server-side names and about 3,100 lines of dashboard text exist only in Persian and English. A third dashboard language means translating all of them.
- The shipped font has no Cyrillic, Armenian or Georgian glyphs, so those scripts need a font change before they can be offered.
- The brand folder and the starter packs ship inside the program, so a new pack or brand reaches a site through a release or a placement on the host.
- Stored money is rial-based in many places (the shop, plans, render). Euro in the shop needs the money slices, an ADR and the operator's own decision.

For the Latin-script languages of western Europe the font is not a blocker. Until these are done, a new country needs a release for its dashboard language, even when its profile is only data.

## 7. Approaches considered

- **A (chosen): profiles as data in the repository**, read by the provisioning script and by the product where needed. A new country is mostly data, once section 6a is done.
- **B: a code plugin per country.** More flexible, but each country needs a release.
- **C: by hand per country.** Does not scale.

## 8. Rollout (proposed order; the operator decides)

Proposed by the core owners: first the Portuguese dashboard (no kernel change, no keys), then the provider config blocks (issue 1364, without which no payment, SMS or mail adapter can be switched on), then the outbound-mail adapter, and euro in the shop last (it changes stored money and needs its own decision).


1. Portugal as the reference profile, taken from what was done by hand for the first Portuguese site.
2. The provisioning script, against Portugal.
3. Dashboard language for Portugal.
4. A second country, to prove that it is only data (Spain or France).

## 9. Not decided

- Which host a real customer lives on, and the per-customer backup target.
- Where the profile files live (a top-level `countries/` folder or inside the provisioning tool).
- Whether the starter packs for a country are per business type (clinic, shop, studio) in the same folder.

## 10. The flow, step by step: what is country-specific

This table is the design for every European country. "Yes" rows are the places a country profile (data) or an adapter (a crate behind a port) must supply something; "no" rows are written once. It describes the flow as it runs for the home market today and as it was done by hand for the first Portuguese site.

| # | Step | Country-specific? | Portugal equivalent (data or adapter) |
|---|---|---|---|
| 1 | Choose lane, country, timezone (fixed when the site is made) | yes | profile: `lane`, `code`, `country.timezone` |
| 2 | Domain, DNS host, web certificate | partly: registrar and DNS norms differ, the certificate flow does not | profile `[dns]` recipe; certificate is common |
| 3 | Mail for the domain: receive, send, SPF, DKIM, DMARC | yes | profile `dns.mail` (`routing-only` first, `sender` later) plus an outbound-mail adapter (none exists yet) |
| 4 | Host, web-server route, readiness check, smoke test | no | common (existing lifecycle tool); only the host's region is a choice |
| 5 | Site config before the first start | partly | generated from the profile: lane, country, timezone, base address. It must be written before the first start: a zone already saved in a row stays, so a later change does not fix old rows. Issue 1379 (sites follow their own time zone) makes the modules read it |
| 6 | Site language (pack base language) | yes | profile `language.site` and the country's starter pack |
| 7 | Dashboard language | yes | profile `language.dashboard`; needs a dashboard language (product task) |
| 8 | Brand folder | no (customer layer) | per customer |
| 9 | Starter pack by business type | yes (text, law, habits) | pack folder under the country |
| 10 | Legal footer: company id label, VAT id, address | yes | profile `[legal]` |
| 11 | First owner: one-time setup link | no | common; the person types the password |
| 12 | Owner sign-in by phone code, reminders | yes | SMS adapter per country; phone format from `phone_country_code` |
| 13 | Payment | yes | adapter for local methods plus an optional card adapter; currency change in core (money slices, ADR) |
| 14 | Invoicing, VAT, e-invoicing rules | yes | invoicing adapter and tax data |
| 15 | Messaging channels (chat apps, social inbox) | mostly no | global adapters; accounts belong to the customer's company |
| 16 | Parcels (shop only) | yes | national carrier adapter |
| 17 | Backup and restore | no | common; target per customer, never shared with another customer |
| 18 | Privacy, cookies, terms pages | partly | Europe-common text plus country law references |
| 19 | Care and alerts | no | common |

**What this means for order of work.** The yes rows that need no core change are data and adapters: profile files, the country's pack, a Portuguese dashboard, an outbound-mail adapter, an SMS adapter. The rows that touch the kernel (money in euro, config blocks for providers) go through the core owners first. Provider accounts, keys, DNS changes and any production step are the operator's, each with that operator's own go.
