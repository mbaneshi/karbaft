# Handover: a module brings its own dashboard texts, and the four pieces that join before it

For ent-org. Written 28 December 2026 by session 2. Everything here is on GitHub: `local/module-texts`, `local/module-texts-2`,
`local/share-get`, `local/menu-currencies`, `local/precompress`, and the proved join of all of them, `local/join-5` (head `d07928f71`).

## 1. How a module brings its texts

A module's folder `web/dashboard/src/routes/<module>/` holds:

- `texts.ts` (Persian; exports `MODULE_ID` and `TEXTS`), `en/texts.ts`, `pt/texts.ts` (the same shape, twins found by directory, as the one-language loader expects);
- `names/en.json`, `names/pt.json`: translations of the labels the module's crate sends (read only for the language in use, by `lib/serverNames.ts`).

`TEXTS` (type `ModuleTexts`, `lib/moduleTexts.ts`) may carry: `guides` (keyed by dashboard address), `about` (its sentence on the modules screen),
`needs` (what the owner enters first), `feature` (its name on the usage screen), `inboxSources`. `lib/moduleTexts.ts` finds every module by ONE
`import.meta.glob`, and the shared `GUIDES`, `MODULES.about`, `MODULES.needs`, `USAGE.features`, `INBOX.sources` and the server-name dictionary lay
them over their own. Types did not change; no consumer changed. A module may also bring error codes: `routes/<module>/messages.ts` exporting `PROBLEMS`
is merged by `lib/messages/index.ts`. Where it would connect to a module's crate (session 6's booking words): one comment in `lib/moduleTexts.ts`.

**Never** import a named export through the glob (`import: 'x'` passes vitest and fails the production build). Read the module, then the optional export.

## 2. What is moved, what is left

| Module | State | Where |
|---|---|---|
| crm | guides (6), about, feature, inbox source, 137 server names | `local/module-texts` d8ae01fb9 |
| sales (the desk) | `sales.ts` whole (195 texts) with its twins, by rename | `local/module-texts` 13e95d2e6 |
| appointments (booking) | 14 guides, about, needs, feature, 125 server names, message twins by rename | `local/module-texts-2` 11165c316 |
| shop | 13 guides, about, needs, feature, 77 server names, message twins by rename | `local/module-texts-2` 3b19f21c6 |
| shared files | menu-order comment replaced; `PROBLEMS` glob reads module folders | `local/module-texts-2` edcad374a |

**Left** (the ratchet reminds, see 3): blocks (249 texts), fleet (343 en / 72 pt; Portuguese EXEMPT: our own control room), charges (156 / 20; Portuguese
MISSING, now a named `KNOWN_GAPS` entry with its reason, rial-only screens), mcp (57), seo 23, knowledge 21, licenses 11, leads 8, aliases 7, content 6, faq 6,
redirects 5, studio 4, work 4, journeys 3, cad 2. Also 733 texts already in module folders exist only in Persian: their English and Portuguese twins still lie in
`lib/messages/{en,pt}`. Server-name attribution (732 of 1,507 per language) is an ESTIMATE (a Persian string found in exactly one module crate and in no kernel crate).
Still touched by a new module: its route folder with `menu.ts`; the Rust side; `routes/inbox/logic.ts` if it knows its source by name (the outreach detail lines and
the check in `+page.svelte` are crm's; needs a hook into the page, deliberately not built; belongs to session F's "what waits for a person"); `lib/messages/index.ts`
only for kernel error codes; `fixtures/module-entities.json` (for the guard's count).

## 3. The guards (`web/dashboard/src/lib/`)

- `moduleTexts.test.ts`: per moved module a fixture `messages/fixtures/<m>-same-words.json`, written from the shared files BEFORE the move, in fa/en/pt; the test compares word for word. A language a module lacks is a red test naming the key. English twins in module folders hold no Persian script.
- `moduleTextsInShared.test.ts` + `messages/moduleTextsInShared.json`: the words of one module still in shared files may only fall. After module-texts-2: about 11, needs 0, features 15, guides 10, whole files 462 (were 13 / 2 / 17 / 37 / 657). Lower the JSON when you move more.
- `portuguese-coverage.test.ts`: `KNOWN_GAPS` (charges, with its reason) and `EXEMPT` (fleet).

## 4. The order the pieces join, and what conflicts

All on bundle-5 (`1e2118ab0`); the proved result is `local/join-5`. In this order:

1. `local/menu-currencies` (a screen's currencies in its own `menu.ts`): no conflict.
2. `local/share-get` (one answer shared by asks, `/v1/modules` once instead of 7 times): ONE conflict, `lib/api/modules.ts`, against the bundle's module-ties (the appointments provider word moved to `routes/appointments/adjust.ts`). Resolution: `load()` runs the module folders' adjusters inside share-get's kept answer. **The `find_slots` read must keep `{ read: true }`** (now in `routes/appointments/adjust.ts`, named by `adjust.test.ts`); without it a read counts as a write and the kept list is forgotten with no other test red.
3. `local/precompress` (dashboard files stored compressed, chosen by Accept-Encoding): no conflict. Rust `admin` tests passed on its branch (11); not rerun on the join.
4. `local/module-texts`, then `local/module-texts-2`: no conflict. After step 2, `lib/moduleTies.test.ts` still lists four `money.ts` ties that menu-currencies removed: delete those four lines (red otherwise).

## 5. What the last full run said (`local/join-5` d07928f71)

Unit tests 151 files / 1,877 passed; svelte-check 0 errors; production build ok; the whole Docker browser suite 1,043 passed, no picture changed. NOT run on the join: the Rust
tests beyond building the program (admin tests for precompress), e2e:site. First screen, signed in, Persian, middle of 5, same data: the bare program 3,278 KB / 117 requests -> 839 KB / 103;
behind Caddy with `encode zstd gzip` (how a site really is) 1,002 KB -> 614 KB (-39%), Slow 4G usable 4.96 s -> 4.48 s; precompress alone behind Caddy -10% bytes. Say -39%, not -74%, for a site behind a proxy.
NOT in any of this: `local/locale-loader` (a one-language loader, -6 to -23% first-load JS; it conflicts with the bundle; it is on GitHub as `local/locale-loader` 354e90358, pushed 28 December after this note was first written) and the compression/shared-answer numbers combined with it.

## 6. Two small blog items for ent-org's list (from the #924 first commit, `local/look-join`)

- The day a post shows is the UTC day: at 01:00 in Tehran it shows the day before. The `day` filter in `crates/server/src/render.rs` should use the site's time zone (`state.config.timezone` is in the page context as `tz`).
- A bare `-->` appears on the page when text follows the `<!--excerpt: ... -->` comment on the same line (`themes/default/post.html` splits on the first line only).
