# Owner's First-Run Checklist Implementation Plan

> **Status: executed, merged in #225.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A new owner who opens `/admin/` sees six first steps, each one click from where it is done and each ticking itself from the site's real state.

**Architecture:** The site answers one read-only endpoint, `GET /v1/onboarding`, that works the six steps out from existing tables and settings. The dashboard only draws that answer as a card above the status cards and keeps the one stored thing, the blog-step skip, in the browser. The starter pack gains an unpublished privacy draft so the privacy step has a page to open.

**Tech Stack:** Rust (axum, sqlx/SQLite) in `crates/server`; SvelteKit 5 + TypeScript in `web/dashboard` (vitest, Playwright in Docker); `pnpm`, never `npm`.

**Spec:** `docs/superpowers/specs/2026-12-13-owner-first-run-checklist-design.md` (approved 2026-12-13, FD-43). Issue #202, first layer.

## Global Constraints

- **No kernel file changes**: nothing under `crates/core/src` or `crates/core/migrations`. A change there needs the founder's `core-change` label and is out of this plan.
- **Permission:** the endpoint needs `site:status` (reuse `api::overview::PERMISSION`); anyone else gets 403.
- **No personal data in the answer:** "the Bale step is a yes/no, never the chat id"; no phone number, no address.
- **The skip is the only thing stored**, and it is stored in the browser (`localStorage`), not on the server. No new table, no new settings group.
- **Persian, right to left, usable at phone width.** The card is built from dashboard-kit parts and gets a catalog entry (FD-27).
- **No new dependencies**, Rust or npm; nothing loaded from a foreign host.
- **Seeded content does not count:** a post counts for the first-post step only when its last writer is a person, not the `system` actor.
- **Gates before every commit:** `cargo fmt --check`; `cargo clippy -p karb-server --all-targets -- -D warnings`; `cargo test -p karb-server --no-fail-fast`. Dashboard: `pnpm check`, `pnpm test`, `pnpm lint:styles`, and for Task 3 `pnpm e2e:docker`.
- Commits are conventional and end with `(#202)`.

## The contract both sides build to

`GET /v1/onboarding`, 200 for the owner:

```json
{
  "steps": [
    { "key": "name",       "done": false, "href": "/settings/site",   "skippable": false },
    { "key": "contact",    "done": false, "href": "/e/page/<id>", "skippable": false },
    { "key": "logo",       "done": false, "href": "/settings/site",   "skippable": false },
    { "key": "privacy",    "done": false, "href": "/e/page/<id>", "skippable": false },
    { "key": "bale",       "done": false, "href": "/settings/notify", "skippable": false },
    { "key": "first_post", "done": false, "href": "/e/post/new", "skippable": true }
  ],
  "done": 0,
  "total": 6
}
```

- Steps always come in this order. `done` counts the steps with `done: true`. `href` is a dashboard path without the `/admin` base; the dashboard adds it.
- The spec's shape listed `skipped` on each step. The server cannot know it (the skip lives in the browser), so the answer says which step may be skipped (`skippable`) and the dashboard merges its own skips. Amend the spec's "Approaches" line to match in Task 1.

| key | `done` when | `href` |
|---|---|---|
| `name` | the stored `site` settings' `name`, trimmed, is not empty and differs from `SiteSettings::default().name` | `/settings/site` |
| `contact` | a published page has a block of type `contact` whose `phone`, `mobile` or `address` is not empty | the editor of: the oldest page that has a `contact` block; else the page with slug `contact`; else slug `home`; else `/e/page/new` |
| `logo` | the stored `site` settings' `logo_file` is set and not empty | `/settings/site` |
| `privacy` | the page with slug `privacy` is published | that page's editor, or `/e/page/new` when no such page exists |
| `bale` | the stored `notify` settings' `bale_chat_id` is set and not empty | `/settings/notify` |
| `first_post` | a published row in `site_post` whose `COALESCE(updated_by, created_by)` is not null and not `'system'` | `/e/post/new` |

A page editor's path is `/e/page/<row id>`, the same form the dashboard uses for every entity (`/e/<type>/<id>`). The entity types are `page` and `post` (their tables are `site_page` and `site_post`); Task 1 confirmed this against the dashboard's routes and the entities API (`/v1/entities/page`). The contact button opens the page's editor at its top; scrolling to the block is not built. Read the stored settings (`state.settings`), not the live copy, which may lag another process by up to 30 seconds.

## Review Focus

1. **A stored page that cannot be read** (older shape, damaged JSON): the endpoint still answers; that row is skipped. Test in Task 1.
2. **A site with no pages at all** (not built from a pack): the contact and privacy buttons must lead to "new page", never to a missing one. Test in Task 1.
3. **A step that reopens** (the owner unpublishes the privacy page or deletes their only post after finishing): the card comes back with that step open; the "finished" memory must not hide an unfinished list. Tests in Task 1 (state) and Task 3 (card).
4. **Browser storage missing or damaged** (private mode, a value that is not JSON): no skips, no error, the card still draws. Test in Task 3.
5. **Someone who is not the owner** opens the first page: the 403 from this endpoint draws nothing, no error panel and no second "owner only" notice. Test in Task 3.

---

### Task 1: The endpoint

**Files:**
- Create: `crates/server/src/api/onboarding.rs`
- Modify: `crates/server/src/api/mod.rs` (add `pub mod onboarding;` beside `overview` near line 24 and `onboarding::routes,` in the route list near line 57)
- Modify: `docs/superpowers/specs/2026-12-13-owner-first-run-checklist-design.md` (the shape in "Approaches", per the contract above)
- Test: `crates/server/tests/onboarding.rs`

**Interfaces:**
- Consumes: `api::overview::PERMISSION`, `api::auth::CurrentUser`, `AppState { pool, settings, policy }`, `Problem::forbidden()`, the lenient page reader `public::lenient_page` (make it `pub(crate)` reachable if it is not).
- Produces: the JSON contract above, and

```rust
pub fn routes() -> Router<AppState>;            // GET /onboarding
#[derive(Debug, Serialize)] pub struct Onboarding { pub steps: Vec<Step>, pub done: usize, pub total: usize }
#[derive(Debug, Serialize)] pub struct Step { pub key: &'static str, pub done: bool, pub href: String, pub skippable: bool }
```

- [ ] **Step 1: Write the failing tests** in `crates/server/tests/onboarding.rs`. Copy `setup` and `login` from `crates/server/tests/overview.rs` (owner `owner`, an `editor` with `page:*`). Create pages and posts through the entities API as the logged-in owner, so `created_by` is a person; seed the system rows with `Actor::system()` the way `crates/server/src/pack.rs` does. Tests and what each asserts:
  - `a_blank_site_shows_six_open_steps`: 200; `total == 6`, `done == 0`; keys in the contract's order; `href`s are `/settings/site`, `/e/page/new`, `/settings/site`, `/e/page/new`, `/settings/notify`, `/e/post/new`; only `first_post` has `skippable: true`.
  - `each_step_ticks_from_the_sites_own_state`: after setting the name to `"دفتر نمونه"`, `logo_file` to `"logo-1"`, `notify.bale_chat_id` to `"123456789"`, publishing a page with a `contact` block (`phone: "07112345678"`), publishing a `privacy` page and publishing a post as the owner: `done == 6`, every step `done`.
  - `what_the_system_seeded_does_not_tick_the_first_post`: a published post written by the system actor leaves `first_post.done == false`; after the owner edits that same post through the API it is `true`.
  - `a_contact_block_with_nothing_in_it_does_not_count`: a published page whose `contact` block has only a `title` leaves `contact.done == false`, and `contact.href` ends with that page's id.
  - `unpublishing_the_privacy_page_reopens_the_step`: `true` after publishing, `false` again after `published: false`.
  - `a_page_that_cannot_be_read_is_skipped`: with one row in `site_page` whose `data` is `{"slug":"broken"}` inserted by SQL, the answer is still 200 with six steps.
  - `only_the_owner_may_read_it`: the editor gets 403; no cookie gets 401.
  - `the_answer_carries_no_personal_data`: with the chat id, phone and an address (`"شیراز، معالی‌آباد"`) set as above, the response body contains none of the three strings.
- [ ] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test onboarding`. Expected: every test fails with 404 from `/v1/onboarding`.
- [ ] **Step 3: Implement `crates/server/src/api/onboarding.rs`** to the contract and rules table, with a module doc comment in the style of `overview.rs` (what it is, who may read it, what it never returns). Pages are few: read `site_page` rows oldest first and judge them in Rust with the lenient reader; judge `first_post` in one SQL query.
- [ ] **Step 4: Run the tests and the gates.** `cargo test -p karb-server --test onboarding`, then the three Rust gates. Expected: all pass.
- [ ] **Step 5: Commit.** `feat(onboarding): the site answers the owner's first steps (#202)`

### Task 2: The starter pack's privacy draft

**Files:**
- Modify: `packs/professional/pack.json` (a fourth page)
- Test: `crates/server/tests/onboarding.rs`; fix any existing pack test that counts the pack's pages (`crates/server/tests/pack_targets.rs`, `s1_exit.rs`, `s2_exit.rs`, `cli.rs`)

**Interfaces:**
- Consumes: Task 1's endpoint; the pack loader in `crates/server/src/pack.rs`.
- Produces: a page `{"slug": "privacy", "title": "حریم خصوصی", "published": false, "doc": {"sections": [{"blocks": [{"id": "notice", "type": "text", "props": {"markdown": "<the text below>"}}]}]}}`.

The draft text (public legal text: the founder reads it once in the PR; keep it word for word, and before committing check each factual sentence against the code: `crates/server/src/api/bazdid.rs` and `crates/server/src/bazdid/` for the visit-count claims, and remove the cookie clause if the beacon sets a cookie):

```markdown
این صفحه می‌گوید این سایت چه اطلاعاتی از شما می‌گیرد و با آن چه می‌کند.

## چه اطلاعاتی می‌گیریم

- **فرم‌های سایت:** وقتی فرمی را پر می‌کنید، همان چیزهایی که خودتان می‌نویسید (مثل نام، شمارهٔ تماس و پیام) ذخیره می‌شود تا بتوانیم به شما پاسخ بدهیم.
- **آمار بازدید:** فقط می‌شماریم هر صفحه چند بار دیده شده است. نشانی اینترنتی (IP) شما و مشخصات مرورگرتان ذخیره نمی‌شود و از کوکی ردیابی استفاده نمی‌کنیم.

## با این اطلاعات چه می‌کنیم

- فقط برای پاسخ به درخواست شما و ارائهٔ خدمت از آن استفاده می‌کنیم.
- آن را نمی‌فروشیم و برای تبلیغ به دیگران نمی‌دهیم.
- اطلاعات روی سرورهایی در ایران نگهداری می‌شود.

## حق شما

هر وقت بخواهید می‌توانید بپرسید چه اطلاعاتی از شما داریم، یا بخواهید آن را اصلاح یا پاک کنیم. برای این کار از صفحهٔ «تماس با ما» پیام بدهید.
```

- [ ] **Step 1: Write the failing tests** in `crates/server/tests/onboarding.rs`, applying the starter pack the way `crates/server/tests/pack_targets.rs` does:
  - `a_site_built_from_the_starter_pack_shows_six_open_steps`: `done == 0`; `first_post.done == false` although the pack's welcome post is published; `privacy.href` ends with the id of the seeded `privacy` page.
  - `the_privacy_draft_is_not_public_until_the_owner_publishes_it`: `GET /privacy` is 404 after the pack is applied; after the owner sets `published: true` through the API it is 200, the body contains `حریم خصوصی` and an `<h2`, and `privacy.done == true`.
- [ ] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test onboarding`. Expected: the two new tests fail (no `privacy` page).
- [ ] **Step 3: Add the page to `packs/professional/pack.json`** after `contact`, with the text above as the block's `markdown`.
- [ ] **Step 4: Run the whole server suite and the gates.** `cargo test -p karb-server --no-fail-fast`. Where an existing test counted three pack pages, change the expectation to four and keep its intent. Expected: all pass.
- [ ] **Step 5: Commit.** `feat(pack): the starter pack ships an unpublished privacy draft (#202)`

### Task 3: The card in the dashboard

**Files:**
- Create: `web/dashboard/src/lib/api/onboarding.ts`
- Create: `web/dashboard/src/lib/messages/onboarding.ts`
- Create: `web/dashboard/src/lib/components/patterns/onboardingStore.ts`
- Create: `web/dashboard/src/lib/components/patterns/OnboardingChecklist.svelte`
- Create: `web/dashboard/src/lib/components/patterns/OnboardingChecklist.catalog.ts`
- Create: `web/dashboard/src/lib/components/patterns/OnboardingChecklist.test.ts`
- Create: `web/dashboard/e2e/onboarding.spec.ts` (and its screenshots, produced by `pnpm e2e:update`)
- Modify: `web/dashboard/src/lib/components/patterns/index.ts` (export)
- Modify: `web/dashboard/src/routes/+page.svelte` (load and mount above the status section)
- Modify: `web/dashboard/e2e/overview.spec.ts` and `web/dashboard/src/routes/overview.test.ts` (answer `/v1/onboarding` with every step done, so the existing overview screenshots do not change)

**Interfaces:**
- Consumes: the JSON contract; `request` from `$lib/api/core`; `base` from `$app/paths`; kit parts (`Button`, `Link`, `Icon`) and `faDigits`.
- Produces:

```ts
// $lib/api/onboarding.ts
export type StepKey = 'name' | 'contact' | 'logo' | 'privacy' | 'bale' | 'first_post';
export interface OnboardingStep { key: StepKey; done: boolean; href: string; skippable: boolean }
export interface Onboarding { steps: OnboardingStep[]; done: number; total: number }
export const onboarding = () => request<Onboarding>('GET', '/v1/onboarding');

// patterns/onboardingStore.ts — every function tolerates missing or damaged storage and never throws
export const SKIPPED_KEY = 'karb.onboarding.skipped';   // localStorage, JSON array of StepKey
export const CHEERED_KEY = 'karb.onboarding.cheered';   // localStorage, '1' once the finished line was shown
export const LATER_KEY = 'karb.onboarding.later';       // sessionStorage, '1' after «بعداً»
export function skipped(): StepKey[];
export function skip(key: StepKey): void;
export function isLater(): boolean;
export function later(): void;
export function cheered(): boolean;
export function setCheered(on: boolean): void;

// patterns/OnboardingChecklist.svelte
// props: { steps: OnboardingStep[] }   (the page fetches; the card only draws and remembers)
```

Copy, in `$lib/messages/onboarding.ts` (the spec's wording; the finished line is this plan's):

| what | text |
|---|---|
| title | `شروع کار با سایت شما` |
| progress | `{n} از {total} انجام شد` (Persian digits) |
| `name` | `نام و شعار سایت را بنویسید` |
| `contact` | `راه‌های تماس را در سایت بگذارید` |
| `logo` | `نشان (لوگو) خودتان را بگذارید` |
| `privacy` | `متن حریم خصوصی را بخوانید و منتشر کنید` |
| `bale` | `گفتگوی بله را وصل کنید تا درخواست‌ها به شما برسد` |
| `first_post` | `اولین نوشتهٔ وبلاگ را منتشر کنید` |
| do it | `انجام` |
| skip | `لازم ندارم` |
| later | `بعداً` |
| finished | `همهٔ گام‌های شروع انجام شد. سایت شما آماده است.` |

Behaviour:
- A step is **closed** when `done` or (it is `skippable` and its key is in `skipped()`). Progress counts closed steps.
- An open step shows `انجام` as a link to `base + href`; a skippable open step also shows `لازم ندارم`, which closes it at once.
- `بعداً` hides the card until the browser session ends.
- All steps closed: show the finished line once (`setCheered(true)`), and draw nothing on later visits. If any step is open again, clear `cheered` and draw the list.
- The page draws nothing for this card while it loads, on 403 and on any error: the checklist is help, never an error panel.
- Closed steps are marked for screen readers too (text, not colour alone); the list is a real list; every control is reachable by Tab.

- [ ] **Step 1: Write the failing unit tests** in `OnboardingChecklist.test.ts`, in the style of `ReportPanel.test.ts`:
  - `draws six steps and the progress in Persian digits`: two done of six shows `۲ از ۶ انجام شد`; four `انجام` links whose `href`s are `base + href`.
  - `only a skippable step offers «لازم ندارم», and using it closes the step`: one such button; after a click the progress is one higher and `localStorage[SKIPPED_KEY]` is `["first_post"]`.
  - `«بعداً» hides the card for this session`: after a click nothing is drawn and `sessionStorage[LATER_KEY] === '1'`.
  - `finished shows the line once, then nothing`: first render shows the finished line and sets `CHEERED_KEY`; a second render draws nothing.
  - `a step that reopens brings the card back`: with `CHEERED_KEY` set and one step open, the list is drawn and `CHEERED_KEY` is cleared.
  - `damaged storage means no skips and no error`: with `localStorage[SKIPPED_KEY] = 'not json'` the six steps are drawn; with storage throwing on access the same.
- [ ] **Step 2: Run them and see them fail.** `pnpm test OnboardingChecklist`. Expected: fail, the component does not exist.
- [ ] **Step 3: Implement** the API client, the messages, the store and the component, and the catalog entry (`id: 'onboarding-checklist'`, `kind: 'pattern'`, `surface: 'dashboard'`, fixtures `all-open`, `some-done`, `finished`). Use kit tokens only; `pnpm lint:styles` must stay clean.
- [ ] **Step 4: Mount it** in `src/routes/+page.svelte` above the status section: call `onboarding()` beside the other loads; on success pass `steps`; on 403 or any failure draw nothing. Add to `overview.test.ts` a test `someone who is not the owner sees no checklist and no extra notice` (403 from `/v1/onboarding`: no card, exactly one owner-only notice as before).
- [ ] **Step 5: Run the unit tests and checks.** `pnpm test && pnpm check && pnpm lint:styles`. Expected: all pass.
- [ ] **Step 6: Write `e2e/onboarding.spec.ts`** in the style of `e2e/overview.spec.ts` (mock the same endpoints plus `/v1/onboarding`): screenshots `onboarding-<state>-<width>-<mode>.png` for the states `all-open`, `some-done` and `finished` at 360 and 1280, light and dark; one axe run per mode on `all-open`; one keyboard test: Tab reaches the first `انجام` and Enter follows it to `/admin/settings/site`. In `e2e/overview.spec.ts` add `/v1/onboarding` with all six done and `localStorage[CHEERED_KEY] = '1'` so nothing is drawn.
- [ ] **Step 7: Produce the screenshots and run the suite.** `pnpm e2e:update`, look at each new image, then `pnpm e2e:docker`. Expected: all pass, and no existing screenshot changed (`git status` shows only new files under `e2e/__screenshots__/onboarding.spec.ts/`).
- [ ] **Step 8: Commit.** `feat(dashboard): the owner's first-run checklist on the first page (#202)`

## After the last task

Run every gate once more on the whole branch, open the PR against `dev` with "Refs #202", and point the founder at the privacy draft's text: it is the one thing in this change that needs their own read.
