# Revenue Circulation S1: Funnel and Attribution Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The dashboard home shows Karbaft's sales funnel (found, scored, per stage, outreach, replies, links opened, won) and which asset tag earned each reply, computed from real CRM rows, with no new sending.

**Architecture:** Extend the existing `crm` module with a few optional fields, three activity kinds and one new entity (`crm_growth_asset`, the attribution key). The funnel is computed in the browser from the generic entity API, the same pattern as «پیگیری‌های امروز», so the server gets no new command. Founder logs manual sends and replies by hand through the existing activity form and sees the funnel move.

**Tech Stack:** Rust (`crates/modules/crm`, SDK test kit), SvelteKit 5 + TypeScript in `web/dashboard` (vitest). `pnpm`, never `npm`.

**Spec:** `docs/superpowers/specs/2026-12-17-revenue-circulation-design.md` §5.2, §5.5, §6 S1, §10 items 1 and 4. Tracking issue #415. This plan covers **S1 only**; S2 to S8 each get their own plan after S1 ships.

**Starts after** the own-sites porting is done and the founder says go (his "go" on 2026-12-17 opened planning; start the build only on his word that porting is finished). Use a fresh worktree off `dev`, `.worktrees/revenue-s1`, branch `feat/415-revenue-s1`; copy `.sid-identity` and `.envrc`, then `direnv allow .`. Disk is tight: check `df -h` first and reuse a warm `target/` worktree if one exists instead of a cold build.

## Global Constraints

- Box: customer space (Karbaft's own instance). Kernel is not touched; if a step seems to need `crates/core`, stop and ask (kernel changes need the `core-change` label).
- Built only on `karb_core::sdk`.
- Persian labels on every field; every field listed in the entity's `x-order`; Persian digits via `faDigits`; RTL; kit tokens only (`pnpm lint:styles`).
- No new dependencies; nothing loaded from another host.
- Personal data stays masked: nothing new goes into `AUDIT_VALUES` that could name a person. `crm_growth_asset.body` is masked.
- No automatic outreach of any kind. S1 sends nothing.
- No SQL migration for fields (entity rows are JSON). The one unique index goes through `m.setup`.
- New enum values are additive; existing stored values (`"note"`, `"call"`, `"meeting"`, `"demo"`, `"message"`) must read back unchanged.
- RAM per site is a measured metric: record it in `docs/metrics.md` at the end.

## Review Focus

Failure modes the spec implies but a happy-path test would miss. Each has a test in the task named in brackets.

1. An opportunity with a missing or unknown stage must count as `discovered`, not vanish or crash the funnel. [Task 3]
2. An activity whose `asset_tag` names no existing asset must still be counted under that tag (shown raw), because assets can be deleted or typed by hand. [Task 3]
3. A business `score` that is out of range, negative or fractional must be rejected by the server; a non-numeric stored score must be ignored by the funnel, not counted as scored. [Tasks 1, 3]
4. Two asset tags that differ only by case must not both exist: the tag pattern is lowercase-only and the unique index rejects a repeat with `tag.taken`. [Task 2]
5. A site with the CRM on but no rows must show a clear empty message with zeros, and a site with the CRM off must show nothing. [Task 4]
6. More than 200 rows of any type must all be counted (the page loader pages). [Task 4]

---

### Task 1: New fields and activity kinds in `crm`

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (`Business` at line 54, `Opportunity` at 232, `ActivityKind` at 296, `Activity` at 314, their `x-order` and `AUDIT_VALUES`)
- Test: `crates/modules/crm/src/tests.rs`

**Interfaces:**
- Produces (JSON fields on stored rows, read by Task 3 and 4):
  - `crm_business.score: Option<i64>`, range 0 to 100; `crm_business.score_reason: String` (max 300).
  - `crm_opportunity.demo_url: String` (max 300); `crm_opportunity.source_campaign: String` (max 100).
  - `crm_activity.asset_tag: String` (max 40, may be empty).
  - `ActivityKind` values on the wire: `note, call, meeting, demo, message, outreach_sent, reply, link_opened`, in that order, with 8 Persian `x-labels`.

- [ ] **Step 1: Write the failing tests** in `src/tests.rs`:
  - `activity_kinds_keep_old_values_and_add_three`: `schema_of::<Activity>()["properties"]["kind"]["enum"]` equals `["note","call","meeting","demo","message","outreach_sent","reply","link_opened"]` and `x-labels` has length 8.
  - `old_activity_kinds_still_deserialize`: `serde_json::from_value::<Activity>` of data with `"kind": "message"` succeeds and `ActivityKind::Message` round-trips to `"message"`.
  - `score_is_a_bounded_integer`: the `score` property schema has `minimum` 0 and `maximum` 100; the new fields appear in each entity's `x-order` (the existing `every_field_is_labelled_and_ordered` test already fails until they do).
  - `new_fields_are_audited_without_personal_text`: `Business::AUDIT_VALUES` contains `"score"` and `"score_reason"`; `Opportunity::AUDIT_VALUES` contains `"demo_url"` and `"source_campaign"`; `Activity::AUDIT_VALUES` contains `"asset_tag"` and still not `"summary"`.

- [ ] **Step 2: Run to verify they fail**
  Run: `cargo test -p karb-module-crm --lib`
  Expected: FAIL (missing fields and variants).

- [ ] **Step 3: Implement in `crates/modules/crm/src/lib.rs`.**
  - `Business`: add `score: Option<i64>` (`#[serde(default)]`, `range(min = 0, max = 100)`, label «امتیاز») and `score_reason: String` (label «دلیل امتیاز», `length(max = 300)`, text widget). Append both to `x-order` (after `usage_restrictions`, before `notes`) and to `AUDIT_VALUES`.
  - `Opportunity`: add `demo_url` (label «پیوند نمایش»), `source_campaign` (label «از کدام کمپین»), placed before `notes` in `x-order`, both in `AUDIT_VALUES`.
  - `ActivityKind`: change `#[serde(rename_all = "lowercase")]` to `"snake_case"` (identical output for the five existing single-word variants) and add `OutreachSent`, `Reply`, `LinkOpened`; extend `x-labels` with «پیام ارسال شد», «پاسخ آمد», «پیوند باز شد».
  - `Activity`: add `asset_tag: String` (`#[serde(default)]`, `length(max = 40)`, label «برچسب پیام»), before `next_follow_up` in `x-order`; add to `AUDIT_VALUES`.

- [ ] **Step 4: Run to verify they pass**
  Run: `cargo test -p karb-module-crm`
  Expected: PASS, including the existing integration tests in `tests/crm.rs`.

- [ ] **Step 5: Commit**
  `git add crates/modules/crm/src && git commit -m "feat(crm): score, demo link, campaign, asset tag and three activity kinds (#415)"`

### Task 2: `crm_growth_asset` entity with a unique tag

**Files:**
- Modify: `crates/modules/crm/src/lib.rs` (new type, `Crm::register`)
- Modify: `crates/server/tests/kernel_invariants.rs` (the `sample` function near line 470, add a `"crm_growth_asset"` arm)
- Test: `crates/modules/crm/tests/crm.rs`, `crates/modules/crm/src/tests.rs`

**Interfaces:**
- Consumes: Task 1 field names (not strictly; independent file region).
- Produces: entity type `"crm_growth_asset"` (table `crm_crm_growth_asset`) with fields `kind` (`message | post | video | landing`), `title`, `tag`, `channel`, `status` (`draft | approved | published | retired`), `body`. Spec §5.2 calls it `growth_asset`; the module prefix makes the type `crm_growth_asset`, so use that name everywhere.

- [ ] **Step 1: Write the failing tests.**
  - In `src/tests.rs`: `growth_asset_is_labelled_and_ordered` (add `schema_of::<GrowthAsset>()` to the list in `every_field_is_labelled_and_ordered`), and `growth_asset_body_is_masked`: `GrowthAsset::AUDIT_VALUES` does not contain `"body"` and contains `"tag"`.
  - In `tests/crm.rs`: `asset_tags_are_unique`: create an asset with tag `"dental-sms-1"`, then a second with the same tag; assert the error is `CommandError::Invalid` with `codes` equal to `[("/data/tag", "tag.taken")]` (mirror the assertion style in `crates/modules/shop/tests/catalogue.rs:72`). Also `asset_tag_must_be_lowercase_slug`: tag `"Dental SMS"` is rejected by the schema pattern `^[a-z0-9][a-z0-9-]{2,39}$`.

- [ ] **Step 2: Run to verify they fail**
  Run: `cargo test -p karb-module-crm`
  Expected: FAIL (`GrowthAsset` undefined).

- [ ] **Step 3: Implement `GrowthAsset` in `crates/modules/crm/src/lib.rs`.**
  - Struct with the six fields above, Persian labels, `x-order`, `x-section = "audience"`, an `x-icon` already used by another entity (reuse `"list-checks"` if no better one exists in the icon set), and `TITLE_FIELD = "title"`.
  - `Entity` impl: `TYPE = "crm_growth_asset"`, `AUDIT_VALUES = ["kind","title","tag","channel","status"]` (body masked).
  - A `SETUP` const with `CREATE UNIQUE INDEX IF NOT EXISTS crm_crm_growth_asset_tag_uq ON crm_crm_growth_asset (json_extract(data, '$.tag'));` and `m.setup(SETUP)` plus `m.entity::<GrowthAsset>()` in `Crm::register`. The index name `<table>_<field>_uq` is what makes the store report `tag.taken`.
  - Doc comment: this is the attribution key; every outgoing message, post and video references one tag.

- [ ] **Step 4: Add the invariants sample** `"crm_growth_asset" => json!({"kind": "message", "title": format!("پیام {n}"), "tag": format!("k1-asset-{n}")})` in `kernel_invariants.rs`.

- [ ] **Step 5: Run to verify they pass**
  Run: `cargo test -p karb-module-crm && cargo test -p karb-server --test kernel_invariants`
  Expected: PASS.

- [ ] **Step 6: Commit**
  `git add crates && git commit -m "feat(crm): growth asset entity with a unique attribution tag (#415)"`

### Task 3: Funnel logic (pure, browser side)

**Files:**
- Modify: `web/dashboard/src/routes/crm/logic.ts` (append after `byStage`, line 282)
- Test: `web/dashboard/src/routes/crm/crm.test.ts`

**Interfaces:**
- Consumes: `OppRow`, `byStage`, `STAGES`, `Stage` already in `logic.ts`.
- Produces:
  - `interface Row { id: string; data: Record<string, unknown> }`
  - `interface Funnel { found: number; scored: number; stages: Record<Stage, number>; outreach: number; replies: number; linksOpened: number; won: number }`
  - `function funnel(businesses: Row[], opps: Row[], activities: Row[]): Funnel`
  - `interface AssetStat { tag: string; title: string; sent: number; replies: number; opened: number }`
  - `function assetStats(activities: Row[], assets: Row[]): AssetStat[]`

Definitions (from the spec): `found` = number of businesses; `scored` = businesses whose `score` is a finite number; `stages` = opportunities per current stage, an unknown or missing stage counting as `discovered`; `outreach`, `replies`, `linksOpened` = number of **distinct opportunities** having at least one activity of kind `outreach_sent`, `reply`, `link_opened`; `won` = `stages.won`. `assetStats` groups activities of those three kinds by non-empty `asset_tag` (`sent` counts `outreach_sent`, `replies` counts `reply`, `opened` counts `link_opened`), takes `title` from the matching asset or falls back to the raw tag, and sorts by `replies` descending, then `sent` descending, then tag.

- [ ] **Step 1: Write the failing tests** in `crm.test.ts` (describe block `funnel`):
  - `counts_found_and_scored`: three businesses, two with numeric scores, one with `score: "x"` and one with `null`; expect `found` 3 and `scored` 2 (build the rows to prove the non-number is ignored).
  - `unknown_stage_counts_as_discovered`: opportunities with stage `"demo"`, `"bogus"` and missing; expect `stages.demo` 1 and `stages.discovered` 2.
  - `counts_distinct_opportunities_per_kind`: two `outreach_sent` activities on `o1` and one on `o2`; expect `outreach` 2.
  - `asset_stats_group_by_tag_and_sort`: activities for tags `a` (1 sent, 1 reply) and `b` (2 sent, 0 reply) plus an activity with tag `ghost` that matches no asset; expect order `a`, `b`, `ghost` (replies desc, then sent desc), `ghost.title === "ghost"`, and activities with an empty tag excluded.

- [ ] **Step 2: Run to verify they fail**
  Run: `cd web/dashboard && pnpm vitest run src/routes/crm/crm.test.ts`
  Expected: FAIL (`funnel` is not exported).

- [ ] **Step 3: Implement `funnel` and `assetStats` in `logic.ts`.** Reuse `byStage` for the stage counts; use a `Set` of opportunity ids per kind.

- [ ] **Step 4: Run to verify they pass**
  Run: `cd web/dashboard && pnpm vitest run src/routes/crm/crm.test.ts`
  Expected: PASS.

- [ ] **Step 5: Commit**
  `git add web/dashboard/src/routes/crm && git commit -m "feat(dashboard): funnel and per-asset statistics logic (#415)"`

### Task 4: The funnel card on the home page

**Files:**
- Create: `web/dashboard/src/routes/crm/Funnel.svelte`
- Modify: `web/dashboard/src/routes/+page.svelte` (render `<Funnel />` right after `<FollowUps />`, line 217; add the import next to line 14)
- Modify: `web/dashboard/src/routes/crm/messages.ts` (add copy under `CRM`)
- Test: `web/dashboard/src/routes/crm/crm.test.ts`

**Interfaces:**
- Consumes: `crmInfo`, `listAll` (`data.ts`), `funnel`, `assetStats` (Task 3), `CRM` copy, `faDigits` from `$lib/components/digits`, `STAGES` and the stage labels from `enumLabels(info.crm_opportunity, 'stage')`.
- Produces: a section with `data-testid="funnel"`; no props.

- [ ] **Step 1: Write the failing tests** (describe `Funnel`, mock `modules` and `listEntities` as the `FollowUps` tests do at `crm.test.ts:150`):
  - `shows_counts_and_assets`: businesses (2), opportunities (stages demo and won), activities (one `outreach_sent` and one `reply` with tag `dental-1`), asset titled «پیامک دندان‌پزشک»; the card shows the Persian-digit counts and the asset row with its title and reply count.
  - `counts_every_page`: `listEntities` returns `next` once, 200 businesses on page one and 5 on page two; the card shows 205 found (Persian digits).
  - `empty_crm_says_so`: CRM on, no rows anywhere; the card is present, shows zeros and the empty message.
  - `shows_nothing_when_crm_is_off`: `modules` returns `[]`; no `funnel` test id.

- [ ] **Step 2: Run to verify they fail**
  Run: `cd web/dashboard && pnpm vitest run src/routes/crm/crm.test.ts`
  Expected: FAIL (`Funnel.svelte` missing).

- [ ] **Step 3: Implement `Funnel.svelte`** following `FollowUps.svelte`'s structure: load once in `$effect`, `try/catch` to hide on failure, hide when `crmInfo()` is null. Show: a row of counts (found, scored, the nine stages that have a count above zero in pipeline order, outreach, replies, links opened, won), then up to five asset rows from `assetStats`, then a link to `{base}/crm`. Copy goes in `messages.ts` (plain Persian: title «قیف فروش», empty text «هنوز داده‌ای نیست. کسب‌وکارها را وارد کنید و هر پیام را با یک برچسب ثبت کنید.»). Use kit tokens only.

- [ ] **Step 4: Run all dashboard gates**
  Run: `cd web/dashboard && pnpm vitest run && pnpm check && pnpm lint:styles`
  Expected: all PASS, no type or style errors.

- [ ] **Step 5: Commit**
  `git add web/dashboard && git commit -m "feat(dashboard): sales funnel on the home page (#415)"`

### Task 5: Acceptance check, metrics and PR

**Files:**
- Modify: `docs/metrics.md` (one row in the RAM table)

- [ ] **Step 1: Run the workspace gates.**
  Run: `cargo fmt --check && cargo clippy -p karb-module-crm -p karb-server --all-targets -- -D warnings && cargo test -p karb-module-crm && cargo test -p karb-server --test kernel_invariants`
  Expected: all PASS. Do not cold-build the whole workspace in a new worktree (disk).

- [ ] **Step 2: Walk the acceptance on a local site** (spec §10 item 1): start a local site with the CRM on, import the sample CSV, create one asset with tag `dental-1`, log an `outreach_sent` and a `reply` activity with that tag on one opportunity, open the home page. Expected: the funnel shows the true counts and `dental-1` with 1 sent, 1 reply. Capture one screenshot for the PR.

- [ ] **Step 3: Record RAM.** Measure idle RSS of the local release build as the other rows in `docs/metrics.md` do and add one row dated today.

- [ ] **Step 4: Open the PR** to `dev` titled `feat(crm): revenue funnel and attribution, S1 (#415)`, body with the screenshot, the count of files touched outside `crates/modules/crm` and `web/dashboard` (expected: `kernel_invariants.rs`, `docs/metrics.md`), and `Refs #415`. Tick S1 on #415 only after merge.

---

## Self-review

- **Spec coverage:** §5.2 fields for S1 (score, score_reason, demo_url, source_campaign, asset_tag, three kinds, growth asset) are Tasks 1 and 2; §5.5 funnel is Tasks 3 and 4; §10 item 1 is Task 5 step 2 and item 4 (gates, metrics, files outside) is Task 5. Left to later plans on purpose: `do_not_contact` (S4), the API importer (S2), demo trigger (S3), anything that sends.
- **Names:** `crm_growth_asset` is used in every task (the spec's `growth_asset` is a short form); `outreach_sent`, `reply`, `link_opened` are identical in Tasks 1, 3 and 4; `funnel`/`assetStats` signatures match between Tasks 3 and 4.
- **Proportion:** the plan is shorter than the code it describes; bodies appear nowhere.
