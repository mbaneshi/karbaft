# webcad inside Karbaft: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** On the founder's Mac, an engineer opens `/cad/` on a Karbaft site, signs in by phone, draws, saves, comes back and reopens the drawing.

**Architecture:** A `cad` module declares an app mount; the Karbaft server serves a built NEXUS app behind end-user sign-in. Members get a narrowed view of Karbaft file storage. NEXUS gets a build mode that swaps its two Supabase services for Karbaft HTTP calls.

**Tech Stack:** Rust (axum, sqlx/SQLite), SvelteKit 5 static build, Vitest, Playwright.

**Spec:** `docs/superpowers/specs/2026-12-17-webcad-in-karbaft-design.md`

## Global Constraints

- Two repos: K = `mbaneshi/karbaft` (public, AGPL), N = `distributed-computation/nexus-platform-ir` (Apache-2.0). Karbaft line numbers are from `dev` @ `7f35774`.
- One issue, one worktree branch off `dev` per repo. Land by PR only. Confirm with the founder before any push to K (public).
- Never apply the `core-change` label. The founder does.
- No engineering words in `crates/core` (guardrail F21).
- Cargo feature `cad` is off by default. Without `[apps] cad`, nothing new is served or allowed.
- Members: private small files only, no shares, no `media`, no multipart, 100 MiB (104857600 bytes) each; small upload limit 10 MiB.
- No Supabase, Google sign-in or external error reporting at run time in the karbaft build.
- Never report a save that did not happen.
- No deploy. The slice ends on the Mac.

## Review Focus

- Session expires mid-drawing: save says "signed out", the drawing stays open, saving works after signing in again (Task 5).
- Two tabs save the same drawing: the second is told another copy exists, both are kept (Task 5).
- Shared computer, A's session expired without sign-out, B signs in: B sees none of A's local copies (Task 6).
- Persian names are kept; names with `\ / " < > : * ? |` or a leading dot are refused, not silently renamed (Task 5).
- More than 200 drawings: the list still shows all of them (Task 5).

---

### Task 0: Gates and checkouts

**Files:**
- Create (N): `docs/rfcs/NNNN-karbaft-backend.md` (next free number)
- Create (K): `docs/adr/0027-app-mounts.md`, copies of the spec and this plan under `docs/superpowers/`

- [ ] **Step 1:** File one issue per repo (`claude-issue new`, then `file`). N uses `scripts/new-issue` for its worktree.
- [ ] **Step 2:** Get a K checkout. `~/karbaft` has an empty repo with no remote; inspect its untracked `.gitignore`, then add `git@github.com:mbaneshi/karbaft.git`, fetch, and create a worktree off `origin/dev`. Copy `.sid-identity` and `.envrc`.
- [ ] **Step 3:** In the K worktree run `just dashboard && cargo test --workspace`. Expected: PASS before any change.
- [ ] **Step 4:** Write the N RFC (backend selected at build time; new persistence and security boundary) from `docs/rfcs/TEMPLATE.md`, and ADR 0027 (app mounts: the seam, why, how to reverse it).
- [ ] **Step 5:** STOP until the founder marks the RFC Accepted. N code (Tasks 4-6) may not start before that. K tasks may.

### Task 1: App mount seam and `cad` module (K, core)

**Files:**
- Modify: `crates/core/src/module.rs` (builder ~111-182, boot checks ~190-200 and ~455-465, accessors ~695), `crates/core/src/sdk.rs`, `crates/core/src/config.rs`, `crates/core/tests/architecture.rs:55`
- Create: `crates/modules/cad/{Cargo.toml,module.toml,src/lib.rs}` (start from `just new-karb cad`, then remove the sample entity)
- Modify: `crates/modules/all/{Cargo.toml,src/lib.rs}`, `crates/server/Cargo.toml` (feature `cad`, not in `default`)
- Test: `crates/core/tests/module.rs`, config tests in `config.rs`

**Interfaces:**
- Produces: `pub struct AppMount { pub prefix: &'static str }` (re-exported in `sdk`); `ModuleBuilder::app_mount(&mut self, mount: AppMount)`; `Modules::app_mounts(&self) -> Vec<(String /*module id*/, AppMount)>`; `Config::apps: BTreeMap<String /*module id*/, PathBuf>` (`[apps]`, default empty).

- [ ] **Step 1: Failing tests** in the style of the existing public-page boot tests:
  - `app_mount_is_listed`: a test module mounting `tool` appears in `app_mounts()`.
  - `app_mount_on_reserved_prefix_stops_boot`: prefix `admin` errors.
  - `app_mount_clashing_with_public_page_stops_boot`: same prefix from two modules errors.
  - `page_slug_cannot_take_app_prefix`: creating a page with slug `tool` is refused.
  - `apps_table_defaults_empty_and_parses`: `load("")` has empty `apps`; `[apps]\ncad = "/x"` gives `cad -> /x`.
- [ ] **Step 2:** `cargo test -p karb-core --features testkit` → FAIL (unknown items).
- [ ] **Step 3:** Implement, reusing the `PUBLIC_PREFIXES` claim path for mounts. `cad` registers `AppMount { prefix: "cad" }`, no entities.
- [ ] **Step 4:** Raise `CORE_LINE_BUDGET` to the new actual line count rounded up to the next 10, with a comment naming ADR 0027.
- [ ] **Step 5:** `cargo test --workspace && cargo test -p karb-server --features cad` → PASS. If `system_map` is stale, regenerate as its failure message says.
- [ ] **Step 6:** Commit `feat(core): app mounts for modules, and the cad module`.

### Task 2: Serve the app behind member sign-in (K, server)

**Files:**
- Create: `crates/server/src/app_mounts.rs`, `crates/server/tests/app_mounts.rs`
- Modify: `crates/server/src/app.rs` (router ~500), `crates/server/src/lib.rs`, `crates/server/tests/h0_safety.rs` only if it flags the new route

**Interfaces:**
- Consumes: `app_mounts()`, `Config::apps`, `end_users::MaybeSubject`.
- Produces: `pub fn routes(state: &AppState) -> Router<AppState>`; `GET /{prefix}` and `GET /{prefix}/{*path}`.

- [ ] **Step 1: Failing tests** (temp dir holding `index.html` = `APP` and `a.js`; sign a member in as `tests/end_users.rs` does):
  - `signed_out_is_sent_to_sign_in`: `GET /cad/` → 303, `Location: /u/sign-in?next=%2Fcad%2F` (match the encoding `end_users.rs` uses).
  - `bare_prefix_redirects`: `GET /cad` → 308 `/cad/`.
  - `member_gets_files_and_spa_fallback`: `/cad/a.js` 200 with a JavaScript type; `/cad/deep/link` 200 body `APP`; `/cad/nope.js` 404.
  - `traversal_is_refused`: `/cad/..%2F..%2Fsecret` and `/cad/%2e%2e/secret` → 404; a symlink in the dir pointing outside it → 404.
  - `absent_without_config_or_sign_in_or_dir`: no `[apps]`, no `[end_users]`, or a missing dir → site not-found page; `disabled_module_is_not_found`.
- [ ] **Step 2:** `cargo test -p karb-server --features cad --test app_mounts` → FAIL.
- [ ] **Step 3:** Implement. Serve from disk with `tokio::fs`; canonicalize and require the result to stay under the canonical root; headers `X-Content-Type-Options: nosniff`, `Content-Security-Policy: frame-ancestors 'none'`. Check enablement the way `module_pages.rs` does. Log a warning at boot for a configured directory that is missing.
- [ ] **Step 4:** Same command → PASS.
- [ ] **Step 5:** Commit `feat(server): serve module app mounts to signed-in members`.

### Task 3: File storage for members (K, server and one core query)

**Files:**
- Modify: `crates/server/src/storage.rs:40-70`, `crates/server/src/api/storage.rs`, `crates/server/src/app.rs:~620`, `crates/server/src/end_users.rs` (~650 erase), `crates/server/src/api/end_users.rs:~111`, `crates/core/src/end_user.rs:~510`
- Test: `crates/server/tests/storage_api.rs`, `crates/server/tests/end_users.rs`

**Interfaces:**
- Produces:
  - `#[async_trait] pub trait SubjectResolver { async fn subject(&self, parts: &Parts) -> Option<String>; fn limits(&self) -> Option<MemberLimits> { None } }`
  - `pub struct MemberLimits { pub quota_bytes: u64 }`; `MemberSubjects` implements the trait with `Some(MemberLimits { quota_bytes: 104_857_600 })`.
  - Request header `X-Karb-As: member`: `Caller` skips the dashboard session and resolves the member only (401 without one).
  - Errors reuse `Problem`: `storage.quota_exceeded` 409, `storage.too_large` 413, forbidden 403, 401.

- [ ] **Step 1: Failing tests** with two real members, `[end_users]` and `[apps] cad` set:
  - `member_uploads_lists_downloads_deletes_own_file`.
  - `members_cannot_see_each_others_files`: B's list omits A's file; B's download and delete of its id → 404.
  - `member_is_limited`: `kind=media`, `POST /storage/uploads`, share create and list, `PUT /storage/quota` → 403.
  - `member_quota_is_100_mib`: the upload crossing 104857600 bytes → 409; `GET /storage/quota` reports `max_bytes` 104857600.
  - `member_is_shut_out_of_the_rest_of_v1`: `GET /v1/commands` → 401.
  - `as_member_header_beats_dashboard_session`: with both cookies plus the header, the list holds only the member's files and an upload belongs to the member.
  - `no_apps_no_member_storage`: without `[apps]`, a member gets 401 as today.
  - `erase_removes_files` (member's own page and the operator API) and `inactive_member_with_files_is_kept` while one without files is purged.
- [ ] **Step 2:** `cargo test -p karb-server --features cad --test storage_api --test end_users` → FAIL.
- [ ] **Step 3:** Make the resolver async and update the existing test stubs; their behaviour must not change (`limits()` is `None`). Attach `MemberSubjects` to `state.files` only when `end_users.enabled()` and `config.apps` is non-empty.
- [ ] **Step 4:** Enforce limits in `api/storage.rs` when the caller is a member. On erase, delete every file of the subject first; if a delete fails, do not erase and show the server error.
- [ ] **Step 5:** In `end_user::sweep`, change the stale-account query in place to also require `id NOT IN (SELECT subject_id FROM storage_object WHERE state = 'ready')`.
- [ ] **Step 6:** `cargo test --workspace && cargo test -p karb-server --features cad` → PASS (raise the budget again only if F20 fails).
- [ ] **Step 7:** Commit `feat(storage): narrowed file storage for signed-in members`.

### Task 4: NEXUS karbaft build mode (N)

**Files:**
- Create: `packages/app/src/lib/cloud/backend.ts`, `packages/app/src/lib/cloud/__tests__/backend.test.ts`
- Modify: `packages/app/vite.config.ts`, `packages/app/backendGate.ts` (and its test), `packages/app/svelte.config.js`, `packages/app/src/app.html`

**Interfaces:**
- Produces: `export const backend: 'supabase' | 'karbaft'` from `VITE_NEXUS_BACKEND` (default `supabase`; other values fail the build). Build env: `VITE_NEXUS_BACKEND=karbaft NEXUS_BASE_PATH=/cad`.

- [ ] **Step 1: Failing tests:** gate accepts `karbaft` with no Supabase variables, even for a release; rejects `karbaft` with `VITE_SUPABASE_URL` set (`BACKEND_MIXED`); rejects `VITE_NEXUS_BACKEND=other`; default behaviour unchanged.
- [ ] **Step 2:** `pnpm --filter @nexus/app test` → FAIL.
- [ ] **Step 3:** Implement. `kit.paths.base = process.env.NEXUS_BASE_PATH ?? ''`; use `%sveltekit.assets%/favicon.svg`. Sentry is not initialised in karbaft mode.
- [ ] **Step 4:** Tests PASS; `VITE_NEXUS_BACKEND=karbaft NEXUS_BASE_PATH=/cad pnpm --filter @nexus/app build` succeeds, and `grep -r 'supabase.co\|sentry.io' packages/app/build` finds no configured endpoint.
- [ ] **Step 5:** Commit `feat(app): karbaft backend build mode`.

### Task 5: Auth and drawing storage over Karbaft (N)

**Files:**
- Create: `packages/app/src/lib/cloud/karbaftAuth.svelte.ts`, `karbaftStorage.ts`, `__tests__/karbaft.test.ts`
- Modify: `cloud/storage.ts`, `cloud/supabase.ts` (`cloudConfigured` true in karbaft mode), `stores/AppState.svelte.ts:464-470`, `stores/projectIO.ts` (`cloudAutoSave`, `saveToCloud`), `components/CloudProjectBrowser.svelte`

**Interfaces:**
- Produces:
  - `saveProject(...same arguments, opts?: { replaceId?: string }): Promise<{ id: string; previousGone: boolean }>` on both services (Supabase returns `{ id: projectId, previousGone: false }`).
  - `class NameTakenError extends Error { existingId: string }`, `NameInvalidError`, `SignedOutError`, `TooLargeError`, `QuotaError`.
  - `KarbaftAuthService` with the members `AppState`, `+page.svelte`, `UserMenu` and `SaveDialog` use: `user: {id} | null`, `loading`, `error`, `isAuthenticated`, `uid`, `displayName`, `init()`, `destroy()`, `signOut()`.
- HTTP contract (every call sends `X-Karb-As: member`, `credentials: 'same-origin'`): `GET /u/me`; `POST /u/sign-out`; `GET /v1/storage/files?limit=200&before=<next>` → `{items:[{id,filename,size_bytes,created_at}], next}`; `POST /v1/storage/small?filename=<name>.nexus.json&kind=file` (body JSON) → file; `GET /v1/storage/files/{id}/download` → `{url}`, then fetch `url`; `DELETE /v1/storage/files/{id}`.

- [ ] **Step 1: Failing tests** against a stubbed `fetch`:
  - init with 200 sets `uid`; with 401 navigates to `/u/sign-in?next=%2Fcad%2F`.
  - list follows `next` across pages (250 drawings), shows only `*.nexus.json`, newest first, names without the suffix.
  - a new drawing (id starting `proj_`) uploads and deletes nothing; a re-save uploads then deletes the old id and returns the new id.
  - delete answering 404 gives `previousGone: true` and both files stay.
  - upload failure never deletes the old file; 401, 413, 409 map to `SignedOutError`, `TooLargeError`, `QuotaError`; network failure rejects.
  - a different drawing with the same name throws `NameTakenError`; with `replaceId` it replaces.
  - `نقشه طبقه اول` is accepted; `a/b`, `a:b`, `.hidden`, empty and names over 100 characters throw `NameInvalidError`.
- [ ] **Step 2:** `pnpm --filter @nexus/app test` → FAIL.
- [ ] **Step 3:** Implement. `saveToCloud` assigns the returned id to `app.cloudProjectId`, asks with `confirm()` on `NameTakenError` (cancel means nothing saved and the save reports failure), and shows a persistent toast when `previousGone`. `entityCount` and `layerCount` have no home; the browser hides them in karbaft mode. No cloud autosave timer in karbaft mode.
- [ ] **Step 4:** Tests PASS, including the existing suite (`pnpm --filter @nexus/app test`).
- [ ] **Step 5:** Commit `feat(app): sign-in and drawings through Karbaft`.

### Task 6: Local copies per member (N)

**Files:**
- Modify: `packages/app/src/lib/stores/recovery.ts`, `stores/AppState.svelte.ts` (startup recovery offer ~1300-1345), `cloud/karbaftAuth.svelte.ts`, `packages/file-io/src/persistence.ts` (~14-30)
- Test: `packages/app/src/lib/cloud/__tests__/localCopies.test.ts`

**Interfaces:**
- Produces: `setRecoveryScope(subject: string | null): void` (directory `nexus-recovery-<subject>`, unscoped `nexus-recovery` when null); `clearLocalDrawings(): Promise<void>` (removes `nexus-projects`, its backups and the current recovery directory); `localStorage['nexus:member']`.

- [ ] **Step 1: Failing tests** with a fake OPFS: a copy written as A is not listed as B; sign-out removes A's recovery and projects; booting as B after A without sign-out removes A's saved local projects before any list; A returning after expiry still finds A's recovery copy; Supabase mode paths unchanged.
- [ ] **Step 2:** `pnpm --filter @nexus/app test` → FAIL.
- [ ] **Step 3:** Implement. In karbaft mode the recovery offer and project browser wait for `/u/me` to resolve.
- [ ] **Step 4:** Tests PASS.
- [ ] **Step 5:** Commit `feat(app): keep local copies per member`.

### Task 7: Prove it on the Mac (N, using the K binary)

**Files:**
- Create: `e2e/karbaft/{playwright.config.ts,fake-sms.ts,site.toml.template,round-trip.spec.ts,run.sh}`

**Interfaces:**
- `run.sh <karbaft-worktree>`: builds NEXUS in karbaft mode, `just dashboard && cargo build -p karb-server --features cad`, writes a temp site config (`base_url`/`bind` = `http://127.0.0.1:8099`, `[end_users]`, `[apps] cad = <build dir>`, `[[sms]]` provider `smsgate` with `api_base` = the fake), starts both, runs Playwright, stops only what it started.
- `fake-sms.ts`: answers `POST /message` as `crates/providers/smsgate/src/lib.rs` expects and exposes the last message text at `GET /last`.

- [ ] **Step 1:** Write `round-trip.spec.ts`: open `/cad/` → lands on sign-in; phone `09121234567`, code from `/last`; draw a line `0,0` to `100,0` through the command line (helpers as in `e2e/all-tools.spec.ts`); save to cloud as `خط آزمایشی`; reload; open it from the project browser; assert one entity with those endpoints; sign out; `/cad/` asks for sign-in again. Also assert no request left `127.0.0.1`.
- [ ] **Step 2:** `bash e2e/karbaft/run.sh <path>` → expected PASS; on failure use superpowers:systematic-debugging.
- [ ] **Step 3:** Run it by hand once and show the founder.
- [ ] **Step 4:** Commit `test(e2e): webcad inside Karbaft round trip`.
- [ ] **Step 5:** Open both PRs (confirm before pushing K). The founder applies `core-change`. Do not merge.
