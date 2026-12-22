# Shape of the accounts lane: visitors, staff, organisation

Date: 2026-12-22. Status: **draft for the founder**. Documents only; nothing in this note is built. Author: the `accounts` session, at the supervisor's request. Checked against `dev` at `ef3008b`.

A builder holds each pull request against this note; a reviewer checks the pull request against it.

**Builds on, and does not replace:** `docs/superpowers/specs/2026-12-20-roles-staff-and-accounts-design.md` (roles, staff and end-user accounts; its decisions D1 to D5 stand as written there), `docs/superpowers/specs/2026-12-15-phone-code-signin-design.md`, ADR 0014 (identity), ADR 0024 (organisation, site, account), and the cell design in pull request #816 (`docs/superpowers/specs/2026-12-22-cell-design.md`, not merged).

Two numbers in the roles design have moved since it was written: a staff code has 6 digits, and the kernel line limit is 39,452 with about 14 lines free. Every kernel pull request below therefore carries its own claim file.

## 0. The sign-in link in the site chrome (for the `ui` session to agree first)

The public site has a visitor sign-in at `/u/sign-in` and an account page at `/u/account`, and no link to either from the header or the footer. This is the shape of that link. The chrome (`themes/default/blocks/header.html`, `footer.html`, the storefront theme's copies) is the `ui` session's code: nothing here is touched before it agrees.

| | Shape |
|---|---|
| **Where** | The footer, in the row that already holds the privacy link and the admin sign-in link, before the admin link. Both footer variants (`simple`, `columns`) and both themes (`default`, `storefront`). The inline fallback footer in `base.html` gets the same link. |
| **Not the header** | No automatic header item in this step: at 360 px the header has no free room, and an owner can already add `/u/account` to the menu or the header button from the chrome settings. A header item is a later choice for `ui`. |
| **Target** | `/u/account`. A signed-out visitor is sent on to `/u/sign-in` (as today); a signed-in one lands on their account. One link, the same HTML for every visitor, so page caching and the goldens do not depend on who is looking. |
| **The switch** | No new setting. The link shows exactly when visitor sign-in is on for the site (the `[end_users]` section of the site's configuration, read through `state.end_users.enabled()`), passed to the footer template as one boolean by `render_chrome` in `crates/server/src/public.rs`. |
| **A site without visitor sign-in** | Shows nothing, and its footer HTML is byte for byte what it is today. Every existing golden and screenshot stays as it is. |
| **Words** | One wording key `member_login` in `crates/server/src/wording.rs`: fa «ورود کاربران», ar «دخول المستخدمين», en "Sign in". The admin link beside it keeps its own words («ورود مدیر»), so the two are told apart. |
| **Kernel** | None. `ChromeSettings` and `FooterProps` (both in `crates/core`) are not touched. An owner-facing switch to hide the link would need a field there; it is left out until someone asks. |

Open for `ui`: the order of the three footer links, and whether the words should be «حساب کاربری» / "Account" instead (it names the target, where «ورود کاربران» names the act).

## 1. Step 1: visitors

What exists: sign-in by mobile number and SMS code, the account page (masked number, member since, active sign-ins, export, sign out, erase), in the site's theme through `themes/default/member.html`. All of its own text is Persian, written into the template and into `crates/server/src/end_users.rs`. No browser test visits `/u/`.

### 1.1 The sign-in link (needs `ui`'s agreement on section 0)

- **What:** the link of section 0.
- **Where:** `crates/server/src/public.rs` (`render_chrome`), `crates/server/src/wording.rs`, the two footer templates in each theme, `base.html`'s fallback.
- **Guarantees, each with a test:** a site with visitor sign-in on shows the link in both footer variants and both themes; a site with it off renders the same footer bytes as before (the existing goldens pass unrefreshed); the link's words follow the page's language; the link is reachable by keyboard and passes axe.
- **Baselines:** the existing suites run with visitor sign-in off, so none of today's baselines should move. A new spec that turns it on gets its baselines from CI (see "Baselines" at the end).
- **Kernel:** no.

### 1.2 The sign-in and account pages in the site's own look and language (#448)

- **What:** the four steps of `member.html` (number, code, account, erased) speak the site's language, and are pinned by a browser test in both brands, light and dark, at 360 and 1280.
- **Where:** `themes/default/member.html` (text through `t()`, the inline style moved to the theme's stylesheet if `ui` prefers), `crates/server/src/end_users.rs` (its messages through the wording table, dates and digits by language), `crates/server/src/wording.rs`, a new spec in `web/dashboard/e2e-site/`.
- **Fields:** none new. The number field and the code field keep their names, `autocomplete` values and left-to-right direction.
- **Guarantees, each with a test:**
  - Every sentence a visitor can see on the four steps exists in fa, ar and en, and follows the site's base language; a Persian site renders the same words as today.
  - The pages carry the site's header and footer, and no script of their own.
  - The storefront theme renders the same four steps (it has no `member.html` of its own today; the test shows which template it gets).
  - The pages are never cached (`no-store`) and never appear in the sitemap or the search index.
  - Each step passes axe; errors are announced; nothing overflows at 360.
- **What stays out:** a language-prefixed address (`/en/u/...`), a second sign-in method, any change to codes, limits, cookies or sessions.
- **Baselines:** all screenshots of the new spec are new (four steps × two brands × two modes × two widths), made from CI as below.
- **Kernel:** no.

### 1.3 A first member area (needs the founder's decisions AC-1 and AC-2)

- **What:** `/u/account` becomes the member's home: the account facts it shows today, and above them one section per module that holds something of this person's ("my bookings", "my plans and purchases", "my files"). This is stage 3 of the roles design (its decision D4-A).
- **Where:** a small seam in `crates/server` by which a module returns its section for a signed-in subject; the first two sections from modules that already key rows by the subject (plans, stored files); `member.html`.
- **Guarantees, each with a test:** a member sees only rows keyed to their own subject, decided on the server from the session and never from a request parameter; a signed-out visitor gets the sign-in page; a module that is off contributes nothing; erase removes or unlinks each module's rows by its retention rule; no name, number or record text reaches an event or a log.
- **What stays out:** bookings (a booking is not linked to a subject yet: that link is its own pull request in the appointments module), cancelling or editing a record, messages, payments beyond what `/plans` does today.
- **Kernel:** none expected; the builder stops and asks if a kernel line is needed.

### 1.4 Switching visitor sign-in on from the dashboard (later)

Today it is a line in the site's configuration file and needs a restart. Making it a dashboard setting is a kernel change (`config.rs`, settings) and is not needed for the steps above. Parked here so it is not forgotten.

## 2. Step 2: staff

What exists: users, roles as rows with one seeded role (`admin`), password change for a person who knows the old one, a one-time setup link printed by the operator's command line (72 hours, single use), sign-in by phone code for a user with a verified number. What is missing: a screen that lists staff, adding or inviting one, giving a role, deactivating, and a way back in for a person who lost their password that does not need the operator.

The dashboard screen titled "Site users" lists **visitors**, not staff; with visitor sign-in off, no SMS provider, or nobody signed in yet, it is empty and says why.

The design is the roles design's stage 1, cut into pull requests. All of 2.1 to 2.3 change the kernel and wait for the `core-change` label; each carries a claim file.

### 2.1 Deactivate and reactivate a staff user (kernel)

- **What:** `users.active`; commands `users.deactivate` and `users.reactivate`; deactivating ends that user's sessions in the same transaction; every sign-in path refuses an inactive user exactly as it refuses a wrong password or code.
- **Where:** `crates/core/src/auth.rs`, a new migration with a time-based name and its checksum file, `crates/core/src/phone_signin.rs`.
- **Guarantees, each with a test:** a deactivated user's next request fails with a live cookie; inactive and unknown answer alike (same status, same body); a user cannot deactivate themselves; the last active holder of `*:*` cannot be deactivated; an agent is refused; the event names the user by id only.

### 2.2 Roles as an owner's choice (kernel)

- **What:** commands `roles.save`, `roles.delete` (refused while assigned), `users.set_roles`, behind a new permission `staff:manage`; modules declare ready-made roles (`ModuleBuilder::role_template`), copied into `roles` when chosen.
- **Guarantees, each with a test:** a caller without `staff:manage` is refused; an agent never holds it; nobody changes their own roles; a role cannot grant more than its author holds; a template is copied, never linked.

### 2.3 Invite a colleague, and the Staff screen

- **What:** a dashboard page "Staff" for holders of `staff:manage`: the list (name, roles, active, last sign-in), "invite" by mobile number and role, change roles, deactivate. An invite creates the user and a one-time setup link; the link is sent by SMS to that number and shown once to the inviter as a fallback.
- **Where:** a command `users.invite` (kernel, small: it composes `create_user` and the setup link), `web/dashboard/src/routes/staff/`, the menu.
- **Fields:** mobile number (Iranian mobile, normalised as sign-in does), display name (optional), role (one of the site's roles).
- **Guarantees, each with a test:** the link works once and expires; only its hash is stored; the number is never written to an event or a log (last digits only, as phone sign-in does); inviting a number that already belongs to a user changes nothing and answers the same; a role's permissions are shown in words, with the raw strings under "advanced".
- **Baselines:** the Staff screen's dashboard screenshots are new (list, invite form, empty state; light and dark; 360 and 1280), made from CI as below.

### 2.4 "I forgot my password", alone (no kernel change expected)

- **What:** on the dashboard's sign-in page, a link "forgot my password". It leads to the phone-code sign-in that exists; a person who has just signed in by code may set a new password without the old one, for a short window after that sign-in, and all their other sessions end.
- **Where:** `crates/server/src/api/auth.rs` (the password route accepts a recent code sign-in in place of the old password), `web/dashboard/src/routes/` (sign-in and account pages).
- **Guarantees, each with a test:** without a recent code sign-in the old password is still required; the window is minutes, not the session's life; an unknown number answers like a wrong code (as today); the operator accounts that need a password as a second step are not covered by this path and keep the command line; a user with no verified number is told to ask a colleague who manages staff (2.3 can issue them a new link).
- **Also here:** reissuing a setup link, which is designed in `docs/superpowers/specs/2026-12-22-resend-owner-setup-link-design.md` (#355) and built by its own owner; this lane does not duplicate it.
- **Kernel:** none expected. If the "recent code sign-in" mark has to live in `sessions`, that is one column and a kernel change; the builder says so before writing it.

## 3. Step 3: organisation (design only)

Nothing is built in this step. The deliverable is one design note, written after the founder's answers on the cell design.

What stands today: one site is one business with one database (ADR 0020); ADR 0024 names organisation, site and account as three things and adds no column until the first customer with several branches. There is no organisation in the code.

Where it meets the cell design (#816, the one that stands):

- **An organisation is not a table inside a site.** In the cell design it is a tree of cells: a parent cell and child cells, where a child's policy cannot exceed its parent's (its keystone K7). This lane adopts that and proposes no `organisation` table.
- **A person is a user in each cell they belong to; the control room's registry links them** (the cell design's section 8, "Identity"). So "my organisations" and "my sites" are a registry question, and the place a person sees them is the customer portal (#198).
- **Staff, roles and scope stay per cell.** Step 2 is exactly the per-cell part and needs nothing from step 3. "Own records only" is the roles design's D2 and the cell design's K3, written once.
- **Four things, never merged by the system** (the founder's decisions D17 and D18, 2026-12-22): an identity (a way to sign in), a person, a membership (a person's place in one cell) and a customer (a cell's record of someone it serves). A cell may own several sites. Two records become "the same person" only by that person's own act, after each side is verified; a matching mobile number alone links nothing.
- **What the design note must settle:** how a person links their memberships in two cells (their own act, through the registry, each side verified); how a parent cell's manager gets a role in a child cell (a grant the child records and can revoke); what an organisation-wide sign-out or erase means; what the portal shows.
- **Depends on:** the cell design's decisions on the registry and on cells as peers, and #198 coming off hold.

## 4. The founder's decisions

Named AC-1 to AC-6 (accounts), so an answer cannot land on another lane's row.

| | Question | Options | Default if silent |
|---|---|---|---|
| AC-1 | Does the customer portal (#198) come off hold? | off hold now · stays on hold | **stays on hold.** Step 1.3 is the member area on each site, which is not the portal; step 3 waits. |
| AC-2 | Build the first member area (1.3) now? | now, with plans and files · wait for bookings to be linked first | **now**, small. |
| AC-3 | What "reset" means | a person recovering their own password or access (2.4) · the operator wiping and re-seeding users · both | **recovery (2.4).** Nothing destructive is built on this reading. |
| AC-4 | The order | visitors, then staff, then organisation · staff first | **as written.** |
| AC-5 | Kernel room for step 2 | raise the line limit by a named number per pull request · move helpers out of the kernel first | **raise, with the number in each claim file.** |
| AC-6 | The privacy notice's section on visitor accounts is a draft | read and approve · change | needed before visitor sign-in is switched on for any site beyond karbaft.ir. |

## 5. What needs no decision and is built first

1.2 (#448) at once; 1.1 as soon as `ui` agrees to section 0. Each is one pull request, no kernel change, with one fresh reviewer before it is opened. Pull requests in this lane describe guarantees and their tests; anything else found on the way goes to the supervisor in a message.

## 6. Baselines

This session has no Docker, so it cannot render a screenshot baseline itself. CI uploads the browser suites' results (`dashboard-e2e`, `site-e2e`) with the actual image of every failed comparison. A pull request with new or moved baselines lets the comparison fail once, the builder downloads the actual images, looks at each, and commits them as the baselines; the pull request names every file that moved and the reviewer looks at them too.
