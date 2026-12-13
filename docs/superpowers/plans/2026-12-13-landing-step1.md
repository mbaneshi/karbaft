# karbaft.ir Landing Page, Step 1 — Implementation Plan

> **Status: executed, merged in #231.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** karbaft.ir's home page becomes the landing page of the approved design, composed from the existing block catalogue plus two new variants, with a sign-up strip that records a lead with consent.

**Architecture:** No new block type. The kernel gains two variant lines (`form`/`compact`, `cards`/`strip`); their markup and styles live in `themes/default`. The form handler in the server crate enforces consent for the `compact` variant, and the leads module stores it. The page itself is data in `sites/karbaft.ir/pack.json`.

**Tech Stack:** Rust (axum, minijinja, sqlx/SQLite), Jinja templates and inline CSS in `themes/default`, Playwright in Docker for the conformance screenshots.

**Spec:** `docs/superpowers/specs/2026-12-11-landing-self-serve-design.md`, §9 (amendments) with §5.8 and §6 step 1.

## Global Constraints

- Kernel budget (ADR 0024, F20): at most **2 added lines** of Rust under `crates/core/src`, both in `crates/core/src/site/blocks.rs`. No other file under `crates/core/src` changes. The PR needs the founder's `core-change` label (F23).
- No industry word in kernel code (F21): the variant descriptions name no industry.
- No JavaScript is added. Motion and layout are CSS only, using the theme's tokens (`var(--…)`); no literal colours.
- Persian-first, RTL. No negative letter-spacing. Copy is written fresh; nothing is taken from another product's site.
- Personal data (K6): no phone number or name in a log line, an event value or an error message.
- The default `form` variant behaves exactly as before for every existing site.
- Branch: `feat/195-landing-step1`, stacked on `docs/dental-landing` (#209), because both make karbaft.ir's pack need the leads module and change the same two tests. Lands after #209.
- Build only inside the borrowed, warm `.worktrees/appointments` worktree with `env -u CARGO_TARGET_DIR` (disk; see the session notes). Switch it back to `feat/appointments` when done.
- Nothing is deployed, and the live site is not touched (spec §9.5).

## Review Focus

1. **Forged consent:** a visitor posts `consent=1` to a default-variant form, which never showed the wording. Expected: the lead stores `consent: false`. (Task 2, test `default_form_ignores_a_posted_consent`.)
2. **Refused submit keeps the visitor's input:** compact form sent without the tick. Expected: the page re-renders with the name and mobile still filled, the consent error shown, nothing stored. (Task 2, `compact_without_consent_rerenders_and_stores_nothing`.)
3. **Persian digits in the mobile field** on the compact form. Expected: normalized like the default form. (Task 2, `compact_with_consent_stores_the_lead`.)
4. **Narrow screens and dark mode:** the strip and the compact form at 360 px, light and dark, on a coloured band. Expected: no sideways scroll, axe clean. (Task 5, conformance suite.)
5. **A build without the leads module:** the pack now carries a form. Expected: refused before anything is written, as #209 already asserts. (Task 4, existing `karbaft_pack_is_refused_without_the_leads_module`.)

---

### Task 1: The lead stores consent

**Files:**
- Modify: `crates/modules/leads/src/lib.rs`

**Interfaces:**
- Produces: `Lead.consent: bool` (JSON key `consent`, default `false`), listed in `INTAKE_FIELDS`.

- [ ] **Step 1: Write the failing tests** in the module's `tests` block:

```rust
#[test]
fn consent_defaults_to_false_and_is_not_required() {
    let schema = serde_json::to_value(schemars::schema_for!(Lead)).unwrap();
    assert!(!schema["required"].as_array().unwrap().contains(&json!("consent")));
    let lead: Lead =
        serde_json::from_value(json!({"name": "a", "phone": "09123456789", "page": "home"})).unwrap();
    assert!(!lead.consent);
}

#[test]
fn a_visitor_may_set_consent_at_intake() {
    assert!(Lead::INTAKE_FIELDS.contains(&"consent"));
}
```

- [ ] **Step 2: Run** `env -u CARGO_TARGET_DIR cargo test -p karb-module-leads` — expected: both fail to compile (`no field consent`).
- [ ] **Step 3: Implement.** Add `pub consent: bool` to `Lead` with `#[serde(default)]` and `x-label = "رضایت به تماس"`; add `"consent"` to `x-order` after `"message"` and to `INTAKE_FIELDS`. `owner_text` is unchanged.
- [ ] **Step 4: Run** the same command — expected: PASS.
- [ ] **Step 5: Commit** `feat(leads): a lead records the visitor's consent to be contacted (#195)`.

### Task 2: The `compact` form variant, with required consent

**Files:**
- Modify: `crates/core/src/site/blocks.rs` (one line, the `form` block's `variants!`)
- Modify: `themes/default/blocks/form.html`, `themes/default/base.html`
- Modify: `crates/server/src/forms.rs`
- Test: `crates/server/tests/forms.rs`

**Interfaces:**
- Consumes: `Lead.consent` (Task 1).
- Produces: variant id `compact` on block type `form`; form field `consent` (value `1`); CSS class `lead-compact` on the `<form>`.

- [ ] **Step 1: Write the failing tests.** Add a second page to the test setup (`slug: "start"`, one block `{"id": "start", "type": "form", "variant": "compact", "props": {"target": "lead"}}`) and a helper `submit_start(t, fields)` posting to `/f/start/start`. Tests:

```rust
#[tokio::test]
async fn compact_without_consent_rerenders_and_stores_nothing() {
    // fields: name "مریم", phone "09123456789", no consent
    // assert: 200; body contains CONSENT_ERROR; body contains value="مریم"; leads empty
}

#[tokio::test]
async fn compact_with_consent_stores_the_lead() {
    // fields: name "مریم", phone "۰۹۱۲ ۳۴۵ ۶۷۸۹", consent "1"
    // assert: 303 to "/start?sent=1#start"; one lead; phone "09123456789";
    //         consent == true; message == ""
}

#[tokio::test]
async fn default_form_ignores_a_posted_consent() {
    // GOOD plus ("consent", "1") posted to /f/home/contact
    // assert: 303; leads[0]["consent"] == false
}

#[tokio::test]
async fn compact_form_markup() {
    // GET /start: inside <form>: name="name", name="phone", name="consent",
    // name="website" once each; no name="message"; class contains "lead-compact";
    // the consent input has `required`; a link href="/privacy"
}
```

`CONSENT_ERROR` is `"برای ثبت درخواست، این گزینه را تیک بزنید."`.

- [ ] **Step 2: Run** `env -u CARGO_TARGET_DIR cargo test -p karb-server --test forms` — expected: the page create fails with an unknown-variant error.
- [ ] **Step 3: Add the variant line** to the `form` block in `blocks.rs`:

```rust
"compact", "فشرده", "blocks/form.html", "نام و موبایل در یک ردیف، با تیک رضایت؛ برای ثبت‌نام سریع.", "Name and mobile on one row with a required consent tick and no message field; a quick sign-up under a hero.";
```

- [ ] **Step 4: Template.** In `form.html`, when `block.variant == "compact"`: the form gets class `lead lead-compact`; it renders the honeypot, name, phone, then a consent label holding `<input type="checkbox" name="consent" value="1" required>` (checked when `values.consent`), the text «موافقم که برای پیگیری همین درخواست با من تماس گرفته شود.» and a link «حریم خصوصی» to `/privacy`, the consent error span when `errors.consent`, then the button. No message field. `consent` joins the autofocus order after `phone`. The default branch is byte-identical to today.
- [ ] **Step 5: Styles.** In `base.html`, after the `form.lead` rules: `.lead-compact` lays name, phone and button on one row from 40rem up (grid), consent on its own full row; below 40rem everything stacks. Tokens only.
- [ ] **Step 6: Handler.** In `forms.rs::submit`, read the block's variant alongside its target. For `compact`: if the `consent` field is empty, re-render with `errors = {"consent": CONSENT_ERROR}` before intake (after the honeypot and the rate limit). Pass `"consent": true` to intake only when the variant is `compact` and the field was sent; otherwise `false`. Add `consent` to the re-render values.
- [ ] **Step 7: Run** `env -u CARGO_TARGET_DIR cargo test -p karb-server --test forms --test blocks_catalogue` and `cargo test -p karb-core site::blocks` — expected: PASS, including the existing `form_block_has_each_field_once`.
- [ ] **Step 8: Commit** `feat(site): compact form variant with required consent (#195)`.

### Task 3: The `strip` cards variant

**Files:**
- Modify: `crates/core/src/site/blocks.rs` (one line, the `cards` block's `variants!`)
- Modify: `themes/default/blocks/cards.html`, `themes/default/base.html`
- Test: `crates/server/tests/blocks_catalogue.rs`

**Interfaces:**
- Produces: variant id `strip` on block type `cards`; CSS class `cards-strip`.

- [ ] **Step 1: Write the failing test** in `blocks_catalogue.rs`:

```rust
#[tokio::test]
async fn cards_strip_is_a_plain_list_of_short_points() {
    // create a published page with one cards block, variant "strip", fixture props
    // GET it: contains `<ul class="cards-strip"`, one <li> per item, each item's title; no `class="card"`
}
```

- [ ] **Step 2: Run** `env -u CARGO_TARGET_DIR cargo test -p karb-server --test blocks_catalogue cards_strip` — expected: FAIL (unknown variant).
- [ ] **Step 3: Add the variant line** to the `cards` block:

```rust
"strip", "نوار", "blocks/cards.html", "یک ردیف باریک از چند نکتهٔ کوتاه.", "A slim single row of short points, a few words each; for reassurance under an opening.";
```

- [ ] **Step 4: Template and styles.** `cards.html` gains a `strip` branch: optional `<h2>`, then `<ul class="cards-strip">` with `<li><strong>title</strong>` and the body in a `<span>` when present. CSS: a wrapping, centred flex row with token gaps, no card surface, no hover motion.
- [ ] **Step 5: Run** the catalogue tests — expected: PASS (the new test and `every_block_and_variant_renders_its_fixture`).
- [ ] **Step 6: Commit** `feat(site): strip variant for cards (#195)`.

### Task 4: The landing page in karbaft.ir's seed

**Files:**
- Modify: `sites/karbaft.ir/pack.json` (the `home` page's `doc`)
- Test: `crates/server/tests/pack_targets.rs`

**Interfaces:**
- Consumes: `form`/`compact`, `cards`/`strip`.

- [ ] **Step 1: Write the failing test** (leads feature), next to `karbaft_pack_applies_by_path`:

```rust
#[cfg(feature = "leads")]
#[tokio::test]
async fn karbaft_home_is_the_landing_page() {
    // apply the pack, GET "/": 200;
    // contains "lead-compact" and action="/f/home/start"; contains "cards-strip";
    // contains href="/plans"; exactly one <h1>;
    // section ids present, in order: hero, start, trust, suite, industries, steps, plans, manifesto, roadmap, academy, faq
}
```

- [ ] **Step 2: Run** `env -u CARGO_TARGET_DIR cargo test -p karb-server --test pack_targets karbaft_home` — expected: FAIL.
- [ ] **Step 3: Write the page.** Replace the `home` doc with these blocks, top to bottom (ids as in the test): `hero` (CTA to `#start`), `form`/`compact` (`start`, target `lead`), `cards`/`strip` (`trust`), `cards` (`suite`), `cards` (`industries`), `cards`/`list` (`steps`), `actions` (`plans`, to `/plans`), `text`/`lead` (`manifesto`), `cards` (`roadmap`: اکنون / بعد / دیرتر), `actions` (`academy`, to `/blog`), `faq` (`faq`). Copy rules: plain Persian in the pack's own tone; every "now" claim must be true of the product today, and anything not built yet sits under "بعد" or "دیرتر" or is marked «به‌زودی»; no prices; no showcase section (spec §9.1).
- [ ] **Step 4: Run** `env -u CARGO_TARGET_DIR cargo test -p karb-server --test pack_targets --test cli` — expected: PASS.
- [ ] **Step 5: Commit** `feat(karbaft.ir): the home page becomes the landing page (#195)`.

### Task 5: Conformance evidence and the full gate

**Files:**
- Modify: `web/dashboard/e2e-site/__screenshots__/**` (regenerated baselines)

- [ ] **Step 1: Run the workspace gate:** `env -u CARGO_TARGET_DIR cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` — expected: PASS, including `f20_core_stays_within_its_line_budget`.
- [ ] **Step 2: Regenerate the catalogue baselines:** `web/dashboard/scripts/e2e-site-docker.sh --update-snapshots`, then run it again without the flag — expected: PASS on the second run (axe clean, no sideways scroll, same accessibility tree across brands).
- [ ] **Step 3: Look at the screenshots.** Open the 360 px and 1280 px, light and dark catalogue baselines and check the two new variants by eye: the strip reads as one row (wrapping on 360), the compact form's fields and tick are aligned and legible on a band.
- [ ] **Step 4: See the page itself.** Serve a local site with the pack applied and capture `/` at 360 px and 1280 px; check the order, the headings and the form.
- [ ] **Step 5: Commit** `test(site): conformance baselines for the two new variants (#195)`.

### Task 6: Hand over

- [ ] **Step 1:** Push `feat/195-landing-step1` and open a **draft** PR against `dev`, saying it is stacked on #209, that it needs the `core-change` label for two variant lines, and what is not done (no deploy, live home page unchanged, showcase omitted).
- [ ] **Step 2:** Switch `.worktrees/appointments` back to `feat/appointments`.
