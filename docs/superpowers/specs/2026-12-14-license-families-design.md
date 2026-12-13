# License families and starter-kit sheets — design (draft for the founder)

**Date:** 2026-12-14 · **Status:** draft. The founder approves the family list (#265) before packs are generated (#260). · **Issues:** #259 (taxonomy), #271 (starter kit per license), epic #257 · **Data:** `data/licenses/` (catalogue from #258)

## Why

Every business in Iran starts with a license on the national licensing portal (mojavez.ir, reached through راه‌انداز): 4,904 titles today. For each one, Karbaft should be the starter kit that makes the business digital from day one (#271). We cannot build 4,904 kits. Most licenses run the same way as many others, so we group them into **families**. One pack, one demo and one product sheet serve each family, and the per-license wording comes from pack variables.

## How the grouping works

- `data/licenses/families.json` holds ordered keyword rules per family. A licence goes to the first family whose keyword starts a word in its title. A keyword ending in `=` must match the whole word (e.g. «آش=» does not match «آشامیدنی»).
- The order of passes is: specific title keywords → specific suffix words (`late`, e.g. «پزی», «دوزی») → the portal's own tags → catch-all families (general shop, home business, general services, institutions).
- Out of scope (`guild_exempt`) never captures a guild or home-business licence. An oil-heater repair shop is a small business, not an oil permit.
- `bun run src/families-cli.ts` in `tools/license-catalogue` writes `assignments.jsonl` (one family per code) and `coverage.json`. A test fails if the committed assignments are stale, or if more than 1% of titles stay unclassified.

## Result

4,904 titles: **4,214 (85.9%) in a specific business family**. The rest go to general shop, home business and general services (catch-alls that still get a starter kit), to institutions (non-guild permits for funds, cooperatives and certification, to review), to out of scope (nuclear, banking, oil, power plants, investment funds), and to 15 unclassified titles.

| Family | Licences | Priority | Day one | Later | Gaps | Tier note |
|---|---:|---|---|---|---|---|
| Out of scope (`out-of-scope`) | 106 | — | — | — | — | — |
| Dental clinic and lab (`dental`) | 15 | first-5 | presence, booking, leads, knowledge | invoicing, members | booking, invoicing, members | business |
| Real estate agency (`real-estate`) | 4 | wave-3 | presence, catalogue, leads | cases | cases | business |
| Counselling and psychology (`mental-health`) | 20 | wave-2 | presence, booking, leads | courses | booking, courses | business |
| Medical clinic and care centre (`clinic`) | 234 | wave-2 | presence, booking, leads, knowledge | invoicing | booking, invoicing | business |
| Pharmacy and medical supplies (`pharmacy`) | 69 | wave-3 | presence, catalogue, leads | orders, delivery, invoicing | delivery, invoicing, orders | business |
| Veterinary and pets (`veterinary`) | 16 | wave-3 | presence, booking, catalogue | orders | booking, orders | business |
| Beauty and hair salon (`beauty`) | 32 | wave-2 | presence, booking, portfolio, leads | members, catalogue | booking, members | business |
| Sports and fitness (`fitness`) | 24 | wave-3 | presence, booking, leads | members, courses | booking, courses, members | business |
| Law office and notary (`legal`) | 33 | first-5 | presence, leads, booking, cases, knowledge | invoicing | booking, cases, invoicing | business |
| Accounting, tax, insurance agency and finance advice (`accounting`) | 64 | wave-2 | presence, leads, cases, knowledge | invoicing | cases, invoicing | business |
| Engineering, surveying and design office (`engineering`) | 34 | first-5 | presence, portfolio, leads, cases | invoicing | cases, invoicing | business |
| Consulting and professional services (`consulting`) | 71 | first-5 | presence, leads, booking, knowledge | invoicing, courses | booking, courses, invoicing | starter |
| School, academy and tutoring (`education`) | 101 | wave-2 | presence, leads, knowledge | courses, members | courses, members | business |
| Restaurant, café and food service (`restaurant`) | 157 | wave-2 | presence, menu, leads | orders, delivery, events | delivery, events, orders | business |
| Bakery and confectionery (`bakery`) | 71 | wave-3 | presence, menu, catalogue | orders, delivery | delivery, orders | starter |
| Grocery and fresh food (`grocery`) | 130 | wave-3 | presence, catalogue | orders, delivery, invoicing | delivery, invoicing, orders | business |
| Food production and packing (`food-production`) | 147 | wave-3 | presence, catalogue, leads | wholesale, invoicing | invoicing, wholesale | business |
| Mobile, computer and electronics (`mobile-electronics`) | 107 | first-5 | presence, catalogue, leads | orders, invoicing, jobs | invoicing, jobs, orders | business |
| Software, IT and digital services (`it-software`) | 87 | wave-3 | presence, portfolio, leads, knowledge | invoicing, members | invoicing, members | starter |
| Home appliances and furnishing (`appliances-home`) | 177 | wave-3 | presence, catalogue, leads | orders, delivery, jobs | delivery, jobs, orders | business |
| Clothing, bags and shoes (`clothing`) | 342 | wave-2 | presence, catalogue, portfolio | orders, delivery | delivery, orders | starter |
| Gold, jewellery and watches (`jewelry`) | 52 | wave-3 | presence, catalogue, leads | orders, invoicing | invoicing, orders | business |
| Handicrafts and art (`handicrafts`) | 357 | wave-2 | presence, catalogue, portfolio | orders, delivery, courses | courses, delivery, orders | starter |
| Florist and plants (`florist`) | 27 | wave-3 | presence, catalogue | orders, delivery, events | delivery, events, orders | starter |
| Event halls and ceremonies (`events`) | 15 | wave-3 | presence, booking, portfolio, leads | events | booking, events | business |
| Laundry and cleaning (`cleaning-laundry`) | 14 | wave-3 | presence, jobs, leads | delivery, members | delivery, jobs, members | starter |
| Car repair and services (`auto-services`) | 238 | wave-2 | presence, booking, jobs, leads | catalogue, invoicing | booking, invoicing, jobs | business |
| Tourism and accommodation (`tourism`) | 59 | wave-3 | presence, leads, portfolio | lodging, events, orders | events, lodging, orders | business |
| Transport, delivery and storage (`transport`) | 91 | wave-3 | presence, leads, jobs | delivery, invoicing | delivery, invoicing, jobs | starter |
| Print, publishing and media (`media-print`) | 182 | wave-3 | presence, portfolio, leads, catalogue | orders, invoicing | invoicing, orders | starter |
| Construction and building materials (`construction`) | 373 | wave-2 | presence, catalogue, portfolio, leads | wholesale, invoicing | invoicing, wholesale | business |
| Technical services and repairs (`home-services`) | 242 | wave-2 | presence, jobs, leads | booking, invoicing | booking, invoicing, jobs | starter |
| Farming, livestock and fisheries (`agriculture`) | 183 | wave-3 | presence, catalogue, leads | wholesale, invoicing | invoicing, wholesale | starter |
| Manufacturing and industry (`manufacturing`) | 408 | wave-3 | presence, catalogue, leads | wholesale, invoicing | invoicing, wholesale | business |
| Social and welfare services (`social-care`) | 38 | wave-3 | presence, leads, knowledge | members, booking | booking, members | starter |
| Institutions, funds, associations and regulated activities (review) (`institution`) | 189 | — | — | — | — | — |
| General shop (catch-all for guild sales licences) (`retail-general`) | 236 | catch-all | presence, catalogue | orders, invoicing | invoicing, orders | starter |
| Home business (catch-all) (`home-business`) | 57 | catch-all | presence, catalogue, portfolio | orders, delivery | delivery, orders | starter |
| General services (catch-all) (`services-general`) | 87 | catch-all | presence, leads | booking, invoicing | booking, invoicing | starter |
| Unclassified | 15 | — | — | — | — | — |

| Use case | Modules | Status |
|---|---|---|
| `presence` (معرفی کسب‌وکار) | pages, posts, faq, bazdid | built |
| `leads` (جذب مشتری و پیگیری) | leads, crm | built |
| `booking` (نوبت‌دهی) | appointments | in flight (#211) |
| `catalogue` (کاتالوگ و ویترین) | shop | built (catalogue-first) |
| `menu` (منوی غذا) | shop | built as a catalogue variant |
| `orders` (سفارش و پرداخت آنلاین) | shop, zibal | gap: checkout |
| `invoicing` (پیش‌فاکتور، فاکتور و سامانه مودیان) | — | gap |
| `portfolio` (نمونه‌کار و گالری) | pages, files | built (basic) |
| `knowledge` (راهنما و پاسخ به پرسش‌ها) | knowledge, faq | built |
| `courses` (دوره و ثبت‌نام) | — | gap |
| `lodging` (رزرو اتاق و اقامت) | — | gap |
| `delivery` (ارسال و پیک) | — | gap |
| `members` (عضویت و اشتراک) | — | gap |
| `events` (رویداد و بلیت) | — | gap |
| `wholesale` (فروش عمده و لیست قیمت مشتری) | — | gap |
| `cases` (پرونده و پیگیری کار مشتری) | crm | partial (crm opportunities) |
| `jobs` (درخواست خدمت در محل و اعزام) | leads, crm | partial |

## What the sheets say (#271)

Every business family has a sheet in `families.json`. It records the priority, the day-one use cases, later use cases, gaps, a tier note, metered items, and provisioning notes (pack, variables `business_name`, `license_title`, `services`, `city`, and the sample-data set for #261). **Prices are not set here.** Each sheet says "band TBD by the founder (#175, #197)".

## What the gaps say: the biggest levers

Licences whose family needs each missing use case:

| Gap | Licences affected | Note |
|---|---:|---|
| Invoicing + سامانه مودیان | 3,083 | Already a hard constraint ("commerce must integrate with مودیان"). The single biggest unlock. |
| Online orders (checkout) | 2,039 | Shop is catalogue-first today, and Zibal exists as a provider. |
| Delivery | 1,492 | |
| Wholesale / customer price lists | 1,111 | Manufacturing, construction, food production. |
| Booking | 1,065 | In flight (#211). |
| On-site jobs / dispatch | 869 | Repairs, cleaning, auto. Partly covered by leads + CRM. |
| Courses and enrolment | 573 | |

## Priority (proposed)

- **First 5:** dental, legal, consulting (the existing `professional` pack), mobile and electronics, engineering and surveying (from the customer roster).
- **Wave 2:** clinic, counselling, beauty, accounting, education, restaurant, clothing, handicrafts, auto services, construction, home services.
- **Wave 3:** the rest. Catch-alls get a generic kit with the license title as the variable.

## Decisions for the founder (#265)

1. Approve or edit the family list (merge, split, rename).
2. Confirm the first 5.
3. Is the institutions bucket (173) out of scope for now, or do some of its members (cooperatives, associations, innovation centres) become families?
4. Which gap to build first after booking. The data says invoicing with مودیان.

## Left to the builder

Keyword refinements that move titles between families without changing the family list. Each family keeps a spot-checked sample in the PR.
