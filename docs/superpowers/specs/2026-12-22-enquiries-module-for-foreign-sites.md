# Enquiries: a lead module for foreign-lane sites (slice S2)

Status: **draft for the founder**, 2026-12-22. Docs only. Author: the `sup` session.
Builds on: `2026-12-17-foreign-lane-on-ger-rfc.md` (slice S2), `2026-12-21-foreign-adapter-contracts.md` (F2 event intake, F4 Telegram), the payments v2 work (`Money`, PR #748).

## 1. Why

Slice S2 of the foreign-lane migration moves a client's lead forms and admin into KarBaft. The first client is an English and Arabic distributor site whose visitors write from the UAE and abroad. The existing `leads` module cannot hold their enquiries:

| Need of a foreign site | `leads` today |
|---|---|
| Contact by email or by phone | one required `phone`, validated as an Iranian mobile; no email |
| Interest (which product line or segment) | no field |
| Pipeline new, contacted, quoted, won, lost | `new`, `contacted`, `won`, `lost`; no `quoted` |
| A quote amount in a foreign currency | none (the CRM has `estimated_value_rial`) |
| Where the visitor came from (campaign, referrer) | none |
| English and Arabic labels in the dashboard | Persian labels only |
| Owner alert that works outside Iran | the platform Bale bot, inside the create transaction |

## 2. Decision

**Approach A: a new module `enquiries`**, shipped next to `leads`. Iranian sites keep `leads` unchanged. The alternative, widening `leads`, would change behaviour for every Iranian site and mix Persian with English and Arabic labelling in one entity; rejected.

The module lives under `crates/modules/enquiries`, so it is not a kernel change: no `core-change` label. If implementation turns out to need a file under `crates/core/src` or a core migration, the work stops and the founder is asked first.

## 3. The `Enquiry` entity

| Field | Type | Visitor may set | Notes |
|---|---|---|---|
| `name` | text, 1 to 120 | yes | required |
| `email` | text, max 254, email-shaped | yes | at least one of `email` and `phone` is required |
| `phone` | text, max 32, international digits, plus sign and spaces | yes | no Iranian-only rule |
| `interest` | text, max 80 | yes | a select on the form; the options belong to the site |
| `message` | text, max 2000 | yes | |
| `consent` | boolean | yes | same meaning as in `leads`: the form showed the wording and the visitor ticked it; off means not asked |
| `page` | text | server | slug of the page the form was on; doubles as the source |
| `status` | `new`, `contacted`, `quoted`, `won`, `lost` | no | default `new` |
| `quote_amount_minor`, `quote_currency` | integer and 3-letter code | no | filled by staff; becomes a `Money` value once PR #748 is merged (an interim shape, see section 6) |
| `lost_reason` | text | no | |
| `ref_code` | text, max 80 | yes (hidden field) | a campaign or chat reference, as used in links shared by the owner |
| `attribution` | JSON text, max 2 KiB | yes (hidden field, S5) | first and last touch: click ids, campaign tags, landing path, referrer, time. Written only after consent. In S2 the field exists and stays empty |
| `received_at` | timestamp | no | the original time for imported rows; the kernel's own created time is kept as well |

The record's language (English or Arabic) is the platform's existing record language, not a field.

Labels are English with Arabic translations through the normal translation path. Personal-data rules are the same as `leads`: readable only with a new `enquiry:read`, never logged, `AUDIT_VALUES` empty (every field is personal data), retention days set per site (the module default is 730, as in `leads`; the client confirms before go-live).

Stage history (when it became contacted, quoted, won) is read from the audit log, not stored as extra fields.

## 4. Forms

The `form` block takes its fields from the target entity's intake fields, so the three forms (contact, business, reserve) share one field set and differ in page heading and in the `interest` options. The extra lines the client's old trade and reserve forms asked (company, quantity, preferred date, party size) are typed into `message`. That is a known loss of structure; a typed multi-step form is a separate piece of work (`2026-12-17-multistep-form-design.md`) and is not part of S2.

Spam rules are the platform's existing ones: honeypot, per-address intake limit, no script required.

## 5. Owner alert

- **S2:** the enquiry appears in the dashboard list and the "new" count. No outbound alert, because the Bale bot does not reach this audience. The entity does not call `notify::owner`.
- **After F4:** the Telegram adapter delivers an alert from the same create hook. The module exposes one function building the alert text so both channels use it.
- **If the founder wants an alert before F4:** a plain email to one owner address is possible (needs the email adapter configured on the host); not assumed here.

## 6. Import

The client's existing leads (3 rows in production at the time of the field map) are imported once, and again just before cutover so none are lost. Mapping, from the field map prepared for this slice:

- name to `name`; the single free-text contact becomes `email` when it contains an at sign, else `phone`
- `interest`, `message` carry over; trade-form lines are already inside the message
- source or page to `page`; WhatsApp reference to `ref_code`
- status `new, contacted, quoted, won, lost` one to one
- quote value (whole AED) to `quote_amount_minor` (times 100) and `quote_currency = AED`
- original created time to `received_at`
- attribution blob to `attribution` as is

The importer reports counts per status; the count must match the source. Bookings from the reserve form (none today) would be imported as enquiries with date and size as message lines.

The money fields are an interim shape. When `Money` is merged, one follow-up migration converts the two columns to a `Money` value; until then no arithmetic is done on them.

## 7. Non-goals

- No change to `leads` or to any Iranian site.
- No CRM link in S2: turning an enquiry into a CRM contact is a later step (an enquiry has an email, which the CRM contact already supports).
- No outbound ad-platform events (S5).
- No file uploads.

## 8. Acceptance

- A test enquiry from each of the three forms appears in the dashboard with the right `page`; email-only and phone-only both accepted, neither refused.
- Arabic and English dashboard labels render; the pipeline includes `quoted`.
- The import count matches the source per status, and original times are kept.
- An enquiry is invisible without `enquiry:read` and never appears in logs.
- `leads` tests and Iranian sites are unchanged.
- Test lead rows are deleted from the production database before go-live.

## 9. Open questions for the founder

1. Is 730 days of retention acceptable to the client?
2. Is a dashboard-only alert acceptable until Telegram (F4) lands, or should an interim email alert be set up?
3. Should the module name be `enquiries` (proposed) or something shorter?
4. May an importer set the original created time, or is `received_at` alongside the kernel's own time enough? (`received_at` is assumed.)
