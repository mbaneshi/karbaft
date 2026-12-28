# Wave 0: dashboard-first core CMS — design

> **Historical.** Superseded by the platform spec (`2026-12-06-platform-design.md`) and the Architecture Baseline v1.0 (`docs/architecture/ARCHITECTURE_BASELINE.md`). Kept as the record of wave 0.

Issue: [#3](https://github.com/mbaneshi/svelte-rust-stack/issues/3) · Vision: [VISION.md](../../../VISION.md) · Status: approved 2026-12-06

## Intent

The WordPress-core equivalent as one Rust binary, built so the **dashboard is the control center**. Everything the app needs (settings, content, integration keys) is read and written in the dashboard, and the app applies changes immediately: no file edits, no restart. It runs real sites from the start (sample customer 2 first, then the project site and the surveying office), and the kernel is extracted from what they need ([KERNEL.md](../../../KERNEL.md)).

## Why: cost first

The real driver is cost. About ten apps run today on Supabase, Directus, Next.js and Umami, and the infrastructure bill is too high. So wave 0 is first the engine for the owner's own sites, and a public product second. **Speed to the owner's own sites wins over WordPress import, install UX and docs.** Success is measured as monthly infra cost and RAM per app, before and after ([VISION.md](../../../VISION.md)).

## Terms

- **Wave:** a step of the build order. Wave 0 is this core CMS running the owner's sites. After it, each wave completes one archetype and is done only when a real business of that archetype is live. The order comes from the need matrix in [`docs/roadmap/`](../../roadmap/).
- **Archetype (A1–A7):** businesses grouped by how they operate, not by trade name. A1 is professional services (the surveyor), A2 appointment-based (clinics), up to A7 small manufacturing.
- **Importing the owner's own sites** (MDX, Directus/Supabase) is part of wave 0. WordPress import, the page builder and AI are rows in the matrix that compete for later waves.

## The core idea: one source of truth, everything else generated

```
Rust struct (serde + schemars)
  → JSON Schema + UI metadata (Persian label, widget, group)
  → generic API: /v1/schema, /v1/settings/{group}, /v1/collections/{name}
  → generic Svelte List / Form / Detail, rendered from the schema
  → SQLite
  → on save: settings.changed event → app swaps its live config (arc-swap)
```

A new setting or content type is one Rust struct. Its dashboard page is generated, not hand-built.

## Data

- **`settings`:** one row per group, with columns `group`, `value` (JSON), `version`, `updated_by`, `updated_at`. Each group is validated against its schema on write. The `version` column gives optimistic locking (= a stale save is rejected rather than silently overwriting a newer one).
- **Typed system tables:** `users`, `roles`, `pages`, `posts`, `media`, `menus`.
- **`collections` registry:** fields, widgets and permissions per collection. The dashboard is built from it.
- **`revisions`:** history of every record. **`audit`:** who changed what, and when.
- **Secrets** (Kavenegar, Zibal, AvalAI keys): encrypted at rest and write-only in the UI, shown as `••••1234`. The encryption key lives outside the database, so a copied database leaks nothing:
  - **Where it lives:** a key file with `0600` permissions, or an environment variable.
  - **Backup:** a lost key means every secret is lost for good. The `backup` command warns when the key isn't backed up, and the deploy docs say where the key backup goes. It's kept separately from database backups.
  - **Rotation:** a `rotate-key` subcommand re-encrypts every secret under a new key.

## Dashboard (SvelteKit SPA, embedded in the binary)

- **Shell:** login, an RTL sidebar built from the registry, and a header.
- **Generic components:** `List` (search, filter, cursor pagination), `Form` (rendered from the schema) and `Detail`.
- **Ten widgets, no more:** text, rich text, number, money, Jalali date, select, relation, image/file, boolean, secret.
- **v1 pages:**
  - site settings: name, logo, colors, domain, SEO defaults
  - integrations: SMS, payment and AI keys, each with a test button
  - users and roles
  - pages and posts
  - media
  - menus
  - log and audit viewer

## Public site (carried over from the first draft)

- **Rendered in Rust with minijinja.** Templates load at runtime, not compile time, so themes can be switched, installed or edited from the dashboard without recompiling. A `theme.changed` event reloads the template environment live, the same way settings reload. minijinja is sandboxed (no filesystem or process access from templates), and only `admin` can edit templates. The sandbox doesn't stop a runaway loop, so every render runs with a minijinja **fuel** limit (= a cap on how much work one render may do). A template that hits it fails that one page and the server keeps serving. askama was rejected because every template change would mean a rebuild.
- **Interactive parts are Svelte islands.** The request form and anything else interactive are small Svelte components, compiled to web components, embedded in the binary and mounted into server-rendered pages. Pages still work without JavaScript, and there's still no Node at runtime.
- **Persian SEO:** meta tags, canonical URLs, `sitemap.xml`, `robots.txt`, Open Graph, JSON-LD and RSS. Persian slugs and Jalali dates.
- **Themes:** a default theme. Logo, colors and fonts come from settings as CSS variables, and a site can override any template.

## Platform (carried over)

- **One binary.** Subcommands: `serve`, `migrate`, `user add`, `backup`, `rotate-key`, `import mdx`, `export md`.
- **One instance per site:** its own data directory (SQLite database plus media). Several instances run side by side on one server, and Caddy routes each domain to its instance. Multi-tenancy is a later wave.
- **No single-site assumptions:** the data directory, port, domain and base URL all come from config, never hardcoded, and nothing is global. Moving to multi-tenancy in a later wave should mean adding a tenant lookup, not rewriting.
- **Auth:** password (argon2) and an opaque `httpOnly` session cookie. The user model is OIDC-shaped (`sub`, claims, scopes). SMS OTP login is added as an option in M4, once the SMS driver exists.
- **SMS driver in wave 0:** a `Sms` port with a Kavenegar adapter (and the second gateway once it's named), used for the test SMS and OTP. The form builder and the Bale bot belong to the growth layer (wave 1).
- **Media:** a `Blob` port with two adapters, local disk and ArvanCloud S3.
- **Logs:** `tracing` with JSON output. The log viewer reads the recent structured logs.
- **Deploy targets:** `cloud` (Docker and Caddy on an ArvanCloud VM) and `onprem` (the same binary as a systemd service). Release builds for Linux x86_64 and aarch64, statically linked with musl.

## Plugins: compile-time crates

A plugin is a Rust crate compiled into the binary and switched on in settings. M2 defines the **minimal hook set**: register routes, register a settings group or collection, add dashboard menu entries, inject into public page `head` and `body`, and subscribe to events. Nothing beyond what the first two plugins need.

- **The first real plugin is self-hosted analytics,** replacing Umami. It counts page views server-side, with no cookies and no foreign scripts, and shows them in the dashboard.
- **The page builder** is a matrix row; whenever it's built, it's a plugin too.
- WASM plugins (other languages, installed at runtime) stay in [PARKING.md](../../../PARKING.md).

## Manifests (designed now, built in wave 1)

- A **distro preset** (one per archetype, versioned in the repo) plus a per-business **manifest** describe a setup in YAML.
- `apply manifest` **seeds** the database. It's idempotent (= running it twice changes nothing the second time) and shows a diff preview before applying.
- After that, **the dashboard owns the state.** `export manifest` writes the current state back to YAML for review and reproduction.
- Distro upgrades are **offered, never auto-applied.**
- Wave 0 only has to keep this possible: every setting is a schema-described group, so it can be seeded and exported later.

## Rich-text editor

Not left fully to the builder, because RTL and mixed Persian/English text break in most editors. Whatever editor is chosen must pass this test: a Persian paragraph containing an inline English word and a number displays correctly right-to-left, both in the editor and on the published page, and every zero-width non-joiner (نیم‌فاصله) is preserved exactly.

## Moving the owner's sites in

**Cost inventory first.** Before migrating anything, a script lists, per server: app, RAM, CPU and dependencies (auth, database, CMS, analytics), from `docker stats` and the compose files. Sites migrate in order of savings.

- **Sample customer 1** (Supabase + Directus content site) is likely the biggest saving. It migrates with sample customer 2 or before it, which means an importer from Directus as well as from MDX.
- **Sample customer 2** is already cheap (static Astro), so it matters for proving the engine, not for savings.
- **Never move host and engine at the same time.** A migrated site stays on its current server, and the old stack keeps running in parallel until sign-off.

Sample customer 2 today is Astro + MDX with git as its CMS, deployed by a self-hosted GitHub Actions runner with docker-compose, and live since late November 2026. Google is indexing it now. After migration it stays on that same server.

- **`import mdx`:** maps frontmatter to post fields and the body to Markdown. MDX components that can't be converted are listed in an import report, never silently dropped.
- **Old URLs keep working:** a `redirects` table serves 301s, and a test fetches every URL in sample customer 2's old sitemap and expects a 200 or a 301 that resolves to one.
- **The project site's URLs are kept too.** It's a static page on `gh-pages` today, and its URLs go into the same `redirects` table when it moves.
- **`export md`:** writes all content back out as Markdown with frontmatter. That makes leaving git-as-CMS reversible.

## Not in v1

- A dynamic schema builder (new tables from inside the dashboard). A new collection means a new Rust struct.
- A drag-and-drop page builder.
- Languages other than Persian.
- WordPress (WXR) import, install UX and public docs: they come after the owner's sites are moved.
- SMS beyond the test button, OTP login, bots, AI features, the shop, the plugin runtime.

## Decided at review

- **Spam protection without foreign services:** a honeypot field, per-IP rate limiting, and a self-hosted proof-of-work captcha (ALTCHA), with its widget vendored into the binary. reCAPTCHA and hCaptcha are out: they're blocked or unreliable in Iran, and they break the no-foreign-dependencies rule.
- **Permission names use `collection:action`** (for example `posts:write`). One `admin` role is seeded and permissions stay coarse for now. Finer roles later need no migration.

## Guardrail

If the walking skeleton (M1) takes more than two weeks, drop the generic schema-driven dashboard and hand-build the pages instead.

## Approaches considered

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| A | **Schema-driven dashboard** | The generic layer costs more up front, but every later module gets its admin pages for free | **Chosen** |
| B | Hand-built dashboard pages | Fastest for the first 2–3 pages, then every module repeats the work | Rejected |
| C | Adopt Directus or similar | A mature admin quickly, but it's Node, a second service, and breaks the one-binary rule | Rejected |

## Calls made by Claude (check these)

- Optimistic locking on settings, and an encryption key kept outside the database.
- The quote-request form is a `requests` collection. Its fields are name, phone, property location, service type and message.
- Request notifications: an unread count in the dashboard. Email or SMS alerts come later.
- The surveying office site is a new site on the same ArvanCloud server, running as its own instance.

## Left to the builder

Crate layout (keep it small: one core crate, one web crate, the dashboard, the islands), the Markdown and Jalali crates, which rich-text editor (within the test above), the dashboard component library, the CSS approach, and the test strategy (with a strong bias to integration tests against real SQLite).

## Acceptance test

1. Rename the site in the dashboard: the public site shows the new name without a restart.
2. Enter a Kavenegar key: the "send test SMS" button delivers a message.
3. Write and publish a post: it appears on the site and in `sitemap.xml`.
4. All three changes appear in the audit log under your name.
5. The rich-text editor passes the mixed Persian/English/ZWNJ test.
6. The owner's sites run in production on this binary: the project site, sample customer 1 and sample customer 2 (every old URL working, ordered by the cost inventory), then the new surveying office site.
7. Idle RAM and RAM under light load are recorded per site, next to what the old stack used.

## Stop condition

> **Amended 2026-12-06:** M2–M5 are replaced by row 1 of [`docs/PRIMITIVES.md`](../../PRIMITIVES.md), split into 1a (go-live scope) and 1b (after go-live). The deadline stays 2027-01-03, but it now means the surveying office site runs on this binary and has recorded one real lead. Moving the owner's sites onto this binary is parked; their cost is handled by server migration outside it ([ADR 0018](../../adr/0018-own-infra-cost.md)). The original text below is kept for history.

If the first migrated site isn't live within 4 weeks of starting, cut the scope in half.
