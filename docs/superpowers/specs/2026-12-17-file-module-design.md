# The file module: files as assets that the site, the business and the AI can use

**Date:** 2026-12-17 · **Status:** draft for the founder. **Related:** #293 (media pipeline RFC, proposals only, zero research comments so far), #359, #297, #180, #334, #323, #447 (transfer module), #450 (form upload), #451 (SVG), #437 (logo in packs), #460 and PR #463 (picker fix, in flight).
**Builds on:** `2026-12-17-native-coverage-design.md`, `2026-12-17-ai-native-business-os-design.md`, `2026-12-17-language-layer-design.md`, `2026-12-17-theme-engine-design.md` §5 (FD-51 page budget), ADR 0024, 0026, 0027, 0028, KERNEL.md.

## 1. Intent
The founder dislikes the current file handling and said why: files are bytes, not assets. A file should carry what it is, what it may be used for and where it is used. Any place on a site should say what it needs from a file (size, format, quality, shape, mask) and get the right rendition. Files should also be an input and an output of the business: data entry, exchange, understanding by the AI, import, export, search, archive, metering, safety.
This module is the **senses organ** of the AI-native business (the order chosen on 2026-12-17: platform, then senses, then heartbeat). It is built in two layers: **layer 1 needs no AI** (the asset model); **layer 2 runs on the engine** once the engine's foundation exists.

## 2. Today (verified on `dev`, 2026-12-17)
- `storage_object` (migration 0018) holds id, owner, kind (`file` private, `media` public), filename, type, size, state, expiry. No title, alt, tags, language, source, licence, consent, hash, focal point. `storage_variant` holds widths 320/640/1280/1920 (max edge 2560); JPEG, PNG, WebP, GIF only; EXIF stripped; the original is kept.
- Pages refer to files by **string** (`/media/<id>`, or a bare id in `site.logo_file`, shop `image`). Alt text lives in each using block (`image_alt`, shop `photos[].alt`), so one photo in five places has five alt texts. There is no replace (objects are immutable) and no "used in"; delete is blind and leaves broken references. Picking from Files can store a private `file` that `/media/<id>` cannot serve (#460, fix in PR #463).
- Dashboard `/files`: a tile grid (upload, preview, download, share, delete). No search, rename, folders, bulk actions or metadata. The API has no get-by-id and no patch.
- Nothing outside pages and the shop uses storage: CRM, leads, appointments, the engine and the assistant never read a file; `Storage::read` exists and has no caller.
- The AI contract is text only (`Message.content` is a string) and the redactor works on text patterns, so a photo or voice note cannot be redacted today.
- Good and kept: quotas, EXIF stripping, bomb guard, attachment-only serving of SVG and HTML, share links, wallet metering of bytes, retention sweep.

## 3. What the sites need (read from the real sources; ranked)
1. Alt text per language on every image. 2. One asset referenced by id, replaceable everywhere with stable URLs. 3. Named renditions from one master. 4. A focal point so crops keep the subject. 5. Captions, ordered groups, before/after pairs. 6. Licence, author, source and an automatic credits page (sample customer 5: CC, share-alike, public domain; sample customer 1: non-commercial material that must not go on a commercial host). 7. Private versus public, with an access audit. 8. **Consent for people in photos** (sample customer 4, sample customer 3, sample customer 5 carry patient faces; the doctor's consent must cover the new host before cut-over). 9. Logo, favicon and og-image as real slots, settable by name in packs, with light and dark variants. 10. SVG (sanitised), PDF, video, HEIC. 11. Retention, archive of originals, export with audit, metering. 12. Files as input: text from a scan, structured fields from an invoice photo, a voice transcript.
Eight slot types came out of it: hero 16:9, round avatar, card 4:3, og-image 1.91:1 (JPEG or PNG), favicon (square master, derived sizes), product zoom, gallery square with lightbox, logo on dark and light. A slot's contract: aspect, minimum size, allowed formats, maximum bytes, mask, whether a focal point applies, background rule, fallback chain, "decorative" (empty alt allowed).

## 4. Approaches
| | How | Trade-off |
|---|---|---|
| A | Add metadata columns and logic to the kernel storage | Everything in one place; needs many kernel lines (the budget has 40 lines of headroom, F20) and a `core-change` for each slice |
| **B (recommended)** | An **`assets` module** owns the asset records, usage index, slot contracts, rights and understanding jobs; the kernel keeps blobs and variants and gains **one small seam** (a media resolver: alias for replace, gate for rights) | Mostly module code; one reviewed kernel change; the asset id equals the storage object id, so every existing `/media/<id>` keeps working |
| C | Keep the kernel as is and put metadata in each block | No change; it is the problem we have today |

## 5. Design (approach B)
**Asset = a row beside the storage object** (same id): title, description, alt (per language), caption, tags, language, source (url, author), licence (kind, text, attribution), consent (who is shown, scope, date, hosts it covers, revocable, status), visibility (public, private, quarantined), content hash, dimensions, focal point, group, pair, order, archived, revision, and the AI-derived fields (description, tags, extracted text, extracted fields, personal-data flag). Alt text reuses the language layer: asset is a translation target (`target_type=asset`, path `alt`), so a slot can still override it (`block:<id>/image_alt`).

**Replace and rights through one seam.** The kernel `/media/{id}` route asks the module's resolver: which object is current (an alias after a replace; the old object becomes a revision) and whether serving is allowed (consent revoked, licence not permitted on this host, quarantined). This is the only kernel change; it carries the `core-change` label and an F20 raise. A replaced asset keeps its id and URL.

**Usage index.** A module job reads pages, settings and shop products on save and on a schedule, and records which asset ids each place uses (derived data; it can be rebuilt). It powers "used in", safe delete (refuse or list the places), and replace-everywhere.

**Slots.** A block's image prop declares its contract in the schema (an `x-slot` attribute: aspect, minimum width, formats, mask, focal use, background). A rendition is named by a recipe (`hero-16x9`, `avatar-round`, `og`), made from the master with the asset's focal point, cached, and counted against the FD-51 first-load budget. Format by markup (`<picture>`), not by sniffing; AVIF only when a fast encoder exists (#293 says it does not yet). Mask is applied at render, never baked in. The picker warns when a file does not meet a slot's contract (too small, wrong type).

**Library screen** replaces the tile grid: search (Persian-normalised full-text over title, alt, tags, extracted text), filters (kind, licence, consent, used or unused, archived), groups and before/after pairs, bulk edit, an inspector for the metadata, a "used in" panel, and a quality check per slot.

**Rights guards.** A public page that references an asset with revoked consent or a licence not allowed on this host is flagged at save and refused at serve (the seam above). A credits block builds `/credits` from licence and author fields.

**Packs and exchange.** A pack's `media/<name>` may have a sidecar `<name>.meta.json` (alt, caption, licence, consent); a pack names slots by file name (`site.logo_file: media/logo.png`, closing #437). Export is a package: files plus `assets.jsonl` with all metadata, audited (ADR 0017); import reads it, with a dry run (#323).

**Upload gate.** One gate with named profiles replaces three rule sets: staff media (site limits), member (ADR 0027), intake (#450: private, small, re-encoded, retained 90 days), transfer (#447: large, resumable). Each profile fixes size, types, visibility, retention and who may read.

**Layer 2, understanding on the engine.** An upload-complete event (`storage.uploaded` exists) starts an engine run with a role `file_reader` and read-only tools. Its output is stored as **suggestions** (field, value, model, confidence, run, state), never written silently: alt text, tags, a description, extracted text (OCR), structured fields (an invoice becomes a draft purchase through the existing approval path), a transcript, a personal-data flag. The reader uses the AvalAI endpoints in #359 (vision, OCR, extraction, transcription, embeddings) through the AI contract, with the wallet hold on each call (merged in #408), budgets and kill switches. The contract needs content parts for images and audio (#297, step 1).
**The privacy line:** pixels and audio cannot be redacted. So an image flagged as personal data, or of a kind that usually is (a portrait, an ID, a receipt with a card number), never goes to an online model. It goes to a local model or nowhere. A per-site setting chooses: off, documents only, all non-personal, or local only.

## 6. Delivery
| Slice | Content | Needs |
|---|---|---|
| 0 | Picker fixes and public or private semantics (#460, PR #463) and SVG (#451) | in flight; not ours |
| 1 | `assets` module: asset table, metadata editing, library screen, search, groups, archive, pack sidecar and logo by name | nothing but the module |
| 2 | The media resolver seam (alias, gate); replace; usage index; safe delete | `core-change`, F20 raise |
| 3 | Slot contracts, recipes, focal point, budget accounting | theme engine size accounting (FD-51) |
| 4 | Rights guards, credits block, export and import package | language layer (alt translations) |
| 5 | Understanding on the engine: suggestions, OCR, extraction, transcription, personal-data gate, inbox flows (#334, #180, #297), meaning search | the engine's one loop and approvals, content parts, the redactor policy |

Layers: slices 1 to 4 are layer 1 and need no AI. Slice 5 is the senses stage of the engine order.

## 7. Goals, non-goals, anti-goals
Goals: every need in §3 covered; no existing `/media/<id>` breaks; one upload gate; the AI never reads a personal image online. Non-goals: a video editor; a foreign image CDN or transform API (Iranian providers only, FD-21); arbitrary per-request transform URLs (they invite denial of service on a small box). Anti-goals: a silent AI write; a consent field nobody enforces; metadata only in the UI and not in the export.

## 8. Constraints
Persian-first and RTL; both deploy targets (local disk and S3); heavy work off the request path as jobs; RAM per site stays a measured metric; kernel changes carry the label and a budget note; FD-51 page budget; the hard rule: personal data is redacted before any AI call, and where it cannot be, it does not go.

## 9. Conflicts found and how this spec settles them
1. Three upload rule sets (#447, #450, ADR 0027) become profiles of one gate.
2. `kind` (file or media) stays as the visibility of the blob; the asset adds the meaning. The picker bug came from mixing them.
3. Kernel or module: module, with one seam.
4. Redaction cannot cover images: the privacy line above.
5. Order: layer 1 first, layer 2 with the engine, matching the founder's order of platform, senses, heartbeat.
6. Alt text: asset default plus slot override, both translatable.

## 10. For the founder
1. **#293's research replies:** the issue has no comments yet. Do you still want the ChatGPT research posted before slice 1, or is this spec the base?
2. **AI on images:** the privacy line (personal images never online; local or nowhere), and the four per-site modes. Agreed?
3. **Consent:** who sets it, does it block publishing and AI use, how does it tie to retention? Proposal: the owner sets it; it blocks serving on revocation; it never blocks the owner's own view.
4. **Placement:** a module plus one kernel seam (recommended) or kernel columns.
5. **Alt text:** asset default plus slot override. Agreed?
6. **Archive:** hidden from pickers and kept, or moved to a cold tier on ArvanCloud (unverified that one is offered)?
7. **Slice order:** start with slice 1 after the picker fix, before any AI?

## 11. Not verified
How a module subscribes to the upload event without polling the event log; the exact kernel lines of the resolver (it must fit the F20 headroom or raise it); AVIF encoder options; cold-tier storage at ArvanCloud; whether the composer (PR #416) has its own picker beyond the one in #463; ADR 0010, 0011 and 0017 in detail; how many files the live sites hold (counts come from packs).
