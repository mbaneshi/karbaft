# Multi-step form with structured answers and a visitor upload (NC-23)

**Date:** 2026-12-17 · **Status:** draft for the founder; a kernel change if the upload path lands in the core, so it needs the `core-change` label and an F20 line-budget raise · Issue #450 (size L, after stage 2), part of the port epic #421
**Builds on:** `2026-12-17-native-coverage-design.md` (§3.1, §4.2), PRIMITIVES row 8 (intake), ADR 0014 (identity), ADR 0017 (export), ADR 0026 (module pages), ADR 0027 (members' private files), the #90 storage notes. Unverified claims are marked (U).

## 1. Intent
sample-customer-5.example's five-step evaluation form (symptoms checkboxes, implant-age select, CBCT radios, "told to remove" radios, a photo and an optional CBCT upload, name and mobile, a review step) must work natively. Today the answers and the images are lost. The images are medical data, so the upload path is the hard part and the data rules come first.

## 2. Today (verified in the `native-drafts` worktree)
- **No double work:** no open PR or branch covers this; only #450 and the research issue #302 (form builder) mention it. PARKING.md lists "multi-step forms" as an island block of the parked `engines` site. ADR 0027's member files are the only upload path and need a signed-in end user.
- The `form` block (`crates/core/src/site/blocks.rs`, `FormProps`) has `title`, `target`, `submit_label`; two variants (default, compact with consent tick). Fields are not configurable: they come from the target entity's `intake_fields`.
- `crates/server/src/forms.rs`: `POST /f/{slug}/{block_id}`, no script, honeypot, `RateLimiter::intake()` (5 per 10 min per address), body cap `BODY_LIMIT` = 16 KiB (urlencoded `Form`, so no multipart), runs `<target>.intake` as an anonymous visitor holding only `<target>:intake`, never logs values. It reads only the entity's intake fields as text.
- `crates/modules/leads/src/lib.rs`: `Lead` = name, phone, message (max 2000), consent, page, status; retention 730 days; `lead:read`; the owner is notified on Bale in the create transaction. `crm` has Contact with its own retention rule; how a lead becomes a contact is (U).
- Booking (`crates/server/src/booking.rs`, `themes/default/blocks/booking.html`) is the existing no-script step pattern: each step is a GET form of buttons, earlier choices travel as hidden fields, the last step is one POST, with a honeypot. State is in the URL and hidden fields, none on the server.
- Storage (`crates/core/src/storage/mod.rs`): objects belong to an opaque `subject_id` (an end-user id or `SITE_SUBJECT`), kinds `File` and `Media`, quota per subject, `max_small_bytes`. Media decode accepts JPEG, PNG, WebP, GIF only (`media.rs`); HEIC and DICOM are not decoded. `strip_metadata` exists (EXIF). Whether an anonymous visitor may create an object: no path today (U, to confirm in `server/src/storage.rs`).
- ADR 0027 limits as built: 10 MiB a file, 100 MiB and 1000 files per member, 120 uploads/hour, one at once, private only, erased with the account. Retention sweep: `crates/core/src/retention.rs` handles entity rows, outbox bodies, end users; it does not sweep stored files (U).
- `crates/core/src/capability/redact.rs` has a `Redactor` for text sent to an AI; it handles text, not images (U).
- F20 budget: 24,500 lines of Rust under `crates/core/src` (ADR 0024).

## 3. Approaches
| | How | Trade-off |
|---|---|---|
| A | Extend the `form` block: a `steps` list and typed fields in its props; submit to an entity that takes an `answers` map | Smallest owner surface and reuses the target and spam rules; the entity needs a free-form answers column, so answers are weakly typed and the dashboard shows a generic table |
| **B (recommended)** | A new `intake` module owning a **questionnaire** entity (steps, typed fields, retention days, who may view) the owner edits in the dashboard, plus a **submission** entity, and a `questionnaire` page block (module block, per the module-sections design) | Two consumers are unproven, but the owner edits questions without a pack change, the module keeps all of this out of `leads`, and uploads can live in module code. The visitor upload seam still touches the core |
| C | Keep fixed per-site entities, one per form, declared in code | No new owner surface; every new form is a code change, which fails the "owner configures" goal |

Recommendation: B, shipped in two slices. **Slice 1** (no upload): steps, field types, submissions, lead hand-off, owner view; this alone fixes "structured answers lost". **Slice 2**: the visitor upload and its data rules, after the founder answers §10. Slice 1 needs no core change if module blocks exist (the module-sections draft); otherwise it starts as A.

## 4. Design
**Field types:** `text`, `textarea`, `phone` (Iranian mobile rules from `forms.rs`), `checkboxes` (min/max), `radios`, `select`, `consent` (required tick), `file` (images; slice 2). Each has `key`, Persian label, optional hint, `required`. Max 5 steps, 12 fields per step (an arbitrary starting cap).

**Steps without script:** a step is a page of the same URL (`?step=n`). Answers so far are held server-side in a short-lived draft row, keyed by a random unguessable token in a hidden field; it is deleted at submit or after 24 h. Hidden fields alone (as booking does) are rejected here because a file cannot travel in one, and a long answer set would exceed the 16 KiB cap. Each step validates on POST (not GET), shows errors next to the field, then redirects to the next step (POST-redirect-GET). A progress marker is an ordered list with `aria-current="step"`. A final review step shows the answers and a back link per step. Persian digits for display; the form accepts Persian, Arabic-Indic and Latin digits and normalises them (the existing text helpers in `core/src/text.rs`, (U) which function).

**Validation:** server-side only, against the questionnaire definition; unknown keys dropped; option values checked against the list; a field's error is a stable code plus Persian text, as `field_message` does.

**Upload path (slice 2):**
- A per-submission token (the draft's) authorises uploads for that draft only; no account. Files go to the blob store as private objects owned by a `subject_id` of the form `intake:<submission>`; never `Media`, never public, no share link, no variants.
- Limits: 2 files per submission (photo, optional scan), 5 MiB each as the original promises (below ADR 0027's 10 MiB), 12 MiB per submission, 200 MiB per questionnaire and day, and a per-site total cap. Per-address upload limit separate from the intake limit.
- Types: JPEG, PNG, WebP checked by decoding (magic bytes, not the name). HEIC is what phones send; it needs a decoder or a refusal with a clear message (open question). CBCT is often a DICOM or ZIP: not accepted in slice 2; the visitor is told to bring it to the visit (open question).
- Abuse: re-encode on upload and strip EXIF and GPS (`strip_metadata`), cap pixel size, no virus scanner in the binary (a re-encoded image carries no payload); files are served only as `attachment` with a fixed content type, behind sign-in.
- Visibility: only holders of a new `intake:read_files` permission; every view is written to the audit log. Never in a page, a feed or an export link.
- Retention: the questionnaire sets days (default 90, as the original promises); the sweep deletes the blob and the row together and writes a purge event with no payload. The Bale copy the original sends is outside the sweep: slice 2 sends the staff a link to the dashboard, not the image.
- Redaction: images never go to an AI call; answers go through `Redactor` and only when the owner turns the feature on per questionnaire.
- Export (ADR 0017): the export includes answers; files only on an explicit audited flag and encrypted (U: how export treats private objects today).
- Cost: stored bytes are charged to the owner's wallet like staff uploads (ADR 0027), the site's own limit applies.

**Answer set to lead:** the final POST creates one submission and, in the same transaction, calls `leads.intake` with name, phone, consent and a one-line summary (so existing alerts, the lead list and CRM hand-off keep working); the submission links to the lead id. No CRM change in slice 1; a contact is made by whatever turns a lead into one today (U).

**Owner view:** a "فرم‌ها" page with the questionnaire editor (steps, fields, order, retention days) and a submissions list: date, name, answers, an images tab (slice 2); a filter by questionnaire; delete one submission now (data-subject request).

**Spam and rate limits:** honeypot, the per-address limiter, a draft cap per address (10 open), and a submission count cap per questionnaire per hour; the kernel's no-logging rule applies to answers.

**Accessibility and RTL:** real `fieldset`/`legend` for radios and checkboxes, labels bound to inputs, errors in an `aria-live` summary linked to fields, focus to the first error, native controls (a `select` stays native), logical CSS properties, tap targets at least 44 px.

**Kernel and budget:** slice 1 as a module, no core change. Slice 2 adds a visitor-upload seam and a file sweep in the core: `core-change` label, and an F20 raise in the same change; size (U) until a plan counts lines.

## 5. Goals
Owner-defined multi-step questionnaires with typed answers; sample customer 5's form rebuilt natively; images stored privately with a stated retention.

## 6. Non-goals
Conditional branching, payments in a form, DICOM viewing, a general file-sharing feature (that is NC-31), script-driven client validation, AI reading of images.

## 7. Anti-goals
No public URL for any uploaded image; no medical data in logs, events or notifications; no foreign storage or scanner; no silent change to the plain lead form.

## 8. Constraints
Iranian providers only; one binary on cloud and onprem (the blob store must work on local disk); no script on public pages; Persian-first.

## 9. Acceptance (testable)
1. A questionnaire with five steps renders and submits with script off; Back keeps answers; a missing required field shows a Persian error beside the field.
2. A final submit creates one submission and one lead, and the owner is notified once.
3. Digits typed in Persian or Arabic-Indic are stored as the same values as Latin.
4. A file that is not a real JPEG, PNG or WebP, or is over 5 MiB, or a third file, is refused with a clear message; an uploaded JPEG has no EXIF in storage.
5. An anonymous request for an uploaded object returns 401/404; a user without `intake:read_files` gets 403; a permitted view writes an audit row.
6. After the retention days the sweep removes the row and the blob; a deleted submission leaves none.
7. The flood tests (honeypot, per-address limit, draft cap) refuse the extra request.
8. sample customer 5's pack applies and its evaluation page shows the new form on a preview.

## 10. Risks and reversal
Risks: storing medical images makes the owner a processor of sensitive data; abuse (storage fill, malware); HEIC and CBCT formats not handled; draft rows as a new write path for anonymous users. Reversal: slice 1 is a module and an additive block, removable; slice 2's seam is additive, existing files stay in storage; the plain lead form stays untouched throughout.

## 11. Open questions for the founder
1. **Medical data (main):** do we store patient images at all, or only collect answers and tell the patient to send images to the clinic's Bale or WhatsApp? If we store them: 90 days, deletion on request, and who at the clinic may see them?
2. Is the Bale-group copy of images in the original acceptable to keep, or should staff only get a dashboard link?
3. HEIC: add a decoder, or ask patients for JPEG? CBCT as DICOM or ZIP: out of scope, or a separate larger limit?
4. Should the owner (a dentist) see images in the dashboard at all on a shared login, or only a named role?
5. Is a legal and privacy text for this form required before launch (public legal text still gets one founder read)?
6. Slice 1 first without upload, as recommended?

## 12. Not verified
Anonymous upload path in `server/src/storage.rs`; whether the retention sweep touches stored files; export of private objects; which text helper normalises digits; whether module blocks (module-sections draft) land first; CRM lead-to-contact path; F20 headroom and the line cost; how the original form's HEIC and Bale copy behave today; a real apply and render for sample customer 5.
