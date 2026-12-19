# Language layer slice 2c: foreign numbers on the contact form

> Execute inline (`superpowers:executing-plans`). Spec §7.5 of `docs/superpowers/specs/2026-12-17-language-layer-design.md`; ADR 0028; issue draft `language-layer-2c-foreign-numbers`.

**Goal:** a visitor on an English or Arabic page can send the lead form with an international phone number, in their own language; nothing reaches an AI unredacted; no SMS goes to that number.

## Rulings

- **R1 Where the rule lives.** Every entity phone field (`x-type: phone`) accepts an international number (`+` or `00`, country code, 8 to 15 digits in all) when the site has a second language enabled; otherwise the Iranian-mobile rule stays exactly as it is ("Persian-only sites keep today's rule"). The check reads the `languages` setting inside the save transaction (`settings::foreign_phones_in`). One rule for lead, CRM contact and the rest, so a lead converts to a contact without failing.
- **R2 Stored form.** Iranian numbers (any spelling, including `+98…`) still normalise to `09…`. Others are stored as `+<digits>`.
- **R3 No SMS.** `capability::sms` already refuses a recipient that is not an Iranian mobile (`InvalidRecipient`); the lead flow sends no SMS to a visitor. Test that a foreign lead is stored and no outbox row is queued for it.
- **R4 The form must work in the visitor's language.** The form's action, errors and redirect were Persian-only. A hidden `lang` field (only on non-Persian pages) carries the language; the handler accepts it only for a ready language, answers in it (labels, errors, thank-you note), records it on the lead (`ctx.lang`, slice 1's record language) and redirects back to `/en/<slug>`.
- **R5 Redactor.** International numbers (`+44 20 7946 0958`, `0044…`) become `[PHONE_n]` like Iranian ones; digit runs that are not phone-like (prices, years, ids of fewer than 8 digits) stay.

## Tasks

1. `types::phone::normalize_international` and `normalize_phone(s, allow_foreign)`; entity validation takes the flag; `settings::foreign_phones_in`. Tests: core `types::phone` unit tests, `crates/core/tests/entity.rs` (lead accepts `+44…` only with English on; Persian-only refuses; `+98…` still becomes `09…`).
2. Redactor: international numbers. Tests in `redact.rs`.
3. Server: language-aware lead form (`themes/default/blocks/form.html`, `wording.rs`, `forms.rs`). Tests in `crates/server/tests/language_public.rs`: English page form renders English labels and the hidden `lang`; foreign number accepted and the lead saved with its language; Persian-only site refuses; bad number answers in English; redirect to `/en/...`; no outbox SMS row.
4. Docs (ADR 0028, spec status), budget if core grows, full gate.

## Review focus

Number with letters or too short; `+` in the middle; Persian digits with `+`; two numbers in one text for the redactor; the Persian golden test unchanged; a visitor posting `lang=ar` when Arabic is off.
