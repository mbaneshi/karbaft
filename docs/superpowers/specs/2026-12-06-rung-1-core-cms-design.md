# Rung 1: dashboard-first core CMS — design

Issue: [#3](https://github.com/mbaneshi/svelte-rust-stack/issues/3) · Vision: [VISION.md](../../../VISION.md) · Status: approved 2026-12-06

## Intent

The WordPress-core equivalent as one Rust binary, built so the **dashboard is the control center**. Everything the app needs (settings, content, integration keys) is read and written in the dashboard, and the app applies changes immediately: no file edits, no restart. It runs real sites from the start (dideeno first, then the project site and the surveying office), and the kernel is extracted from what they need ([KERNEL.md](../../../KERNEL.md)).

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
- **One instance per site:** its own data directory (SQLite database plus media). Several instances run side by side on one server, and Caddy routes each domain to its instance. Multi-tenancy is rung 7.
- **No single-site assumptions:** the data directory, port, domain and base URL all come from config, never hardcoded, and nothing is global. Moving to multi-tenancy in rung 7 should mean adding a tenant lookup, not rewriting.
- **Auth:** password (argon2) and an opaque `httpOnly` session cookie. The user model is OIDC-shaped (`sub`, claims, scopes).
- **Media:** a `Blob` port with two adapters, local disk and ArvanCloud S3.
- **Logs:** `tracing` with JSON output. The log viewer reads the recent structured logs.
- **Deploy targets:** `cloud` (Docker and Caddy on an ArvanCloud VM) and `onprem` (the same binary as a systemd service). Release builds for Linux x86_64 and aarch64, statically linked with musl.

## Rich-text editor

Not left fully to the builder, because RTL and mixed Persian/English text break in most editors. Whatever editor is chosen must pass this test: a Persian paragraph containing an inline English word and a number displays correctly right-to-left, both in the editor and on the published page, and every zero-width non-joiner (نیم‌فاصله) is preserved exactly.

## Moving dideeno in, without lock-in

dideeno today is Astro + MDX with git as its CMS, deployed by a self-hosted GitHub Actions runner with docker-compose, and live since late November 2026. Google is indexing it now.

- **`import mdx`:** maps frontmatter to post fields and the body to Markdown. MDX components that can't be converted are listed in an import report, never silently dropped.
- **Old URLs keep working:** a `redirects` table serves 301s, and a test fetches every URL in dideeno's old sitemap and expects a 200 or a 301 that resolves to one.
- **The project site's URLs are kept too.** It's a static page on `gh-pages` today, and its URLs go into the same `redirects` table when it moves.
- **`export md`:** writes all content back out as Markdown with frontmatter. That makes leaving git-as-CMS reversible.

## Not in v1

- A dynamic schema builder (new tables from inside the dashboard). A new collection means a new Rust struct.
- A drag-and-drop page builder.
- Languages other than Persian.
- WordPress (WXR) import.
- SMS beyond the test button, OTP login, bots, AI features, the shop, the plugin runtime.

## Decided at review

- **Spam protection without foreign services:** a honeypot field, per-IP rate limiting, and a self-hosted proof-of-work captcha (ALTCHA), with its widget vendored into the binary. reCAPTCHA and hCaptcha are out: they're blocked or unreliable in Iran, and they break the no-foreign-dependencies rule.
- **Permission names use `collection:action`** (for example `posts:write`). One `admin` role is seeded and permissions stay coarse for now. Finer roles later need no migration.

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
6. Three sites run in production on this binary, in this order: the project site, then dideeno (with every old URL working), then the surveying office site.

## Stop condition

If dideeno isn't live within 4 weeks of starting, cut the scope in half.
