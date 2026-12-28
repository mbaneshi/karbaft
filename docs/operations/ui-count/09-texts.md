# Interface count, part 9 of 10: texts written in the code (#670)

1. Base `train/v0.18.37` at `a76d408cc`; reading only. Not counted again: the dashboard texts of `docs/operations/2026-12-28-handover-module-texts.md` (3df2c4ac1) and the two `debt_guard.rs` numbers (`LANGUAGE_LINES_OUTSIDE_THE_KERNEL` 78, `CLOSED_LANGUAGE_LINES` 47), taken as they are.
2. Texts a person reads, written directly in the three places: 2,021 Persian, 240 Arabic, 121 Portuguese and 320 English-looking literals. Of the Persian ones 405 have no twin found: 28 in `themes/`, 138 in `crates/server/src`, 239 in `crates/modules/*/src`.
3. Where a twin exists it is mostly not beside the text: 1,554 Persian texts have an English twin and 1,531 a Portuguese one, most of them through the dashboard's server-name dictionaries (1,521 keys per language), which are keyed by the Persian sentence itself.
4. Descriptions that fell behind are few: the 15 views have 2 properties the component takes and no Definition describes, 12 component properties no Definition can reach, and 23 defaults that live only in the component; the 57 catalog entries have 2 undescribed properties; 31 site blocks have 1 described field no template reads.
5. Not compared: blocks that modules bring (appointments, shop, licenses), the `storefront` theme's five block templates, and English texts in Rust beyond a rough count (the rule cannot tell a page text from a log line). No security or privacy point was found in this part.

Every number below comes from one of three scripts in `docs/operations/ui-count/09-scripts/`, run from the repository root at the base commit.

## Table a: texts written in the code

Command: `python3 -I docs/operations/ui-count/09-scripts/texts.py . themes/default themes/storefront crates/server/src $(ls -d crates/modules/*/src)`

What counts as one text: one string literal in a `.rs` file, or one text run or `aria-label`/`title`/`alt`/`placeholder`/`content`/`value` attribute in an `.html` template, that holds letters of a language. Comments, `tests/` folders, `fixtures`, and everything from the first `#[cfg(test)] mod` to the end of a file are left out. Persian and Arabic are told apart by their own letters; a text in Arabic script with none of them is counted as Persian. A Persian text has an English or Portuguese twin when (1) the same sentence is a key in `web/dashboard/src/lib/messages/{en,pt}/server-names.json` or `web/dashboard/src/routes/*/names/{en,pt}.json`, or (2) one of the next three literals within eight lines is in that language, or (3, Portuguese only) its key is in a file of the same place that holds Portuguese. "With twin" below means an English twin; the Portuguese count is beside it.

| Place | Persian texts | Persian only | With twin (en / pt) | Other languages written here (ar / en / pt) | Example of a Persian-only text |
|---|---|---|---|---|---|
| `themes/default` | 30 | 28 | 2 / 2 | 0 / 0 / 0 | `themes/default/plans.html:2` |
| `themes/storefront` | 0 | 0 | 0 / 0 | 0 / 16 / 0 | - |
| `crates/server/src` | 372 | 138 | 174 / 234 | 135 / 142 / 112 | `crates/server/src/admin.rs:202` |
| `crates/modules/aliases/src` | 9 | 0 | 9 / 9 | 0 / 0 / 0 | - |
| `crates/modules/appointments/src` | 259 | 12 | 245 / 247 | 2 / 9 / 9 | `crates/modules/appointments/src/block.rs:20` |
| `crates/modules/blocks/src` | 336 | 0 | 336 / 336 | 0 / 42 / 0 | - |
| `crates/modules/channels/src` | 24 | 0 | 24 / 24 | 1 / 3 / 0 | - |
| `crates/modules/charges/src` | 35 | 7 | 28 / 28 | 3 / 10 / 0 | `crates/modules/charges/src/ledger.rs:12` |
| `crates/modules/crm/src` | 292 | 59 | 233 / 233 | 1 / 8 / 0 | `crates/modules/crm/src/first_contact.rs:29` |
| `crates/modules/faq/src` | 7 | 0 | 7 / 7 | 0 / 0 / 0 | - |
| `crates/modules/fleet/src` | 97 | 11 | 86 / 86 | 1 / 2 / 0 | `crates/modules/fleet/src/demo.rs:71` |
| `crates/modules/journeys/src` | 18 | 18 | 0 / 0 | 0 / 0 / 0 | `crates/modules/journeys/src/definitions.rs:9` |
| `crates/modules/knowledge/src` | 34 | 0 | 34 / 34 | 1 / 2 / 0 | - |
| `crates/modules/leads/src` | 23 | 2 | 21 / 19 | 2 / 2 / 0 | `crates/modules/leads/src/lib.rs:102` |
| `crates/modules/licenses/src` | 43 | 31 | 12 / 12 | 0 / 3 / 0 | `crates/modules/licenses/src/compare_page.rs:53` |
| `crates/modules/redirects/src` | 9 | 0 | 9 / 9 | 0 / 0 / 0 | - |
| `crates/modules/seo/src` | 30 | 0 | 30 / 30 | 0 / 0 / 0 | - |
| `crates/modules/shop/src` | 373 | 97 | 276 / 193 | 94 / 78 / 0 | `crates/modules/shop/src/address.rs:8` |
| `crates/modules/studio/src` | 7 | 2 | 5 / 5 | 0 / 1 / 0 | `crates/modules/studio/src/brand.rs:68` |
| `crates/modules/work/src` | 23 | 0 | 23 / 23 | 0 / 2 / 0 | - |
| **all** | **2021** | **405** | **1554 / 1531** | **240 / 320 / 121** | |

Notes on table a:

- `crates/modules/all`, `cad`, `content` and `mcp` hold no text of this kind and are left out of the table.
- `themes/default`: 28 of its 30 Persian texts are in three templates that do not go through `t()`: `plans.html` (11), `receipt.html` (13), `whats-new.html` (3), and one in `blocks/footer.html`. Listing: add `--list` to the command and read the `ONLY` lines.
- `themes/storefront`: 16 English texts in five templates, no Persian; no twin was looked for in the other direction.
- `crates/server/src`: the Persian-only texts sit mostly in `plans.rs` (25), `sample_text.rs` (17), `render.rs` (16, of which 12 are the Jalali month names), `brief.rs` (15), `opening.rs` (7), `engine_alerts.rs` (6). Command: the one above with `crates/server/src --list`, then `grep ONLY | cut -f2 | cut -d: -f1 | sort | uniq -c | sort -rn`.
- `journeys` (18 of 18) and `licenses` (31 of 43) are the modules with the largest share of Persian-only texts; `crm` (59) and `shop` (97) have the most in number.
- The English column is a rough count: a literal that starts with a capital letter, has two or more words and no code marks. In Rust it also catches error and log lines, so it is an upper bound, not a finding.
- Weak points of the rule, so the numbers are not read as exact: a twin found by rule 2 may be a neighbour that is not its translation; a Persian sentence the server composes from parts (`"{} روز"`) can never match a dictionary key and is counted as Persian only.

## Table b: descriptions against what the piece really takes

### The 15 views (`crates/server/src/views/*.json`) against their Svelte component

Command: `python3 -I docs/operations/ui-count/09-scripts/props.py . views`. The component of each view type and its adapter are read from `web/dashboard/src/lib/view/registry.ts`; a property the adapter fills from the read (`view/adapters.ts`) is not a gap and was taken out by hand, with the adapter's lines as the reference.

| Piece | Property in the component, not described | Described, not in the component | Wrong type or default |
|---|---|---|---|
| `stat-card` (StatCard) | - | - | defaults only in the component: `previous` null, `format` 'number', `better` 'up', `compare` true |
| `report-panel` (ReportPanel) | `onretry`, `emptyIcon` | - | defaults only in the component: `status` 'ready', `error` '', `emptyTitle`, `level` 2 |
| `list-detail` (ListDetail) | `q`, `visible`: no Definition can set them and the adapter does not pass them (`adapters.ts:63-83`) | - | defaults only in the component: `pageSize` 25, `searchable` true |
| `entity-form` (EntityForm) | `autofocus`, `onsaved`: not passed by the adapter (`adapters.ts:85-90`) | - | - |
| `data-table` (DataTable) | `visible`, `sort`, `desc`, `filters`, `selected`, `reload`, `empty`, `onrowopen`: not passed by the adapter (`adapters.ts:54-61`) | - | default only in the component: `pageSize` 50 |
| `line-chart` (LineChart) | - | - | defaults only in the component: `format` 'number', `height` 220, `area` false |
| `bar-chart` (BarChart) | - | - | defaults only in the component: `orientation` 'horizontal', `format` 'number', `height` 220 |
| `donut-chart` (DonutChart) | - | - | defaults only in the component: `format` 'number', `size` 180 |
| `inbox-list`, `host-list`, `request-list` (StatusList) | - | - | default only in the component: `note` null |
| `wallet-figures` (WalletFigures) | - | - | default only in the component: `note` null |
| `view-stack`, `view-grid`, `view-section` | - | - | - |

No view describes a property its component lacks, and no described choice list differs from the component's.

### The catalog entries (`web/dashboard/src/lib/**/*.catalog.ts`) against their component

Command: `python3 -I docs/operations/ui-count/09-scripts/props.py . catalog`. It reports 57 entries: 42 carry a `props` list, 15 name a view Definition instead (`definition:`) and are covered by the table above. 8 entries are listed; the other 34 with a `props` list came out equal.

| Piece | Property in the component, not described | Described, not in the component | Wrong type or default |
|---|---|---|---|
| `patterns/Conversation` | `readonly` | - | `context` is described as `{ type: 'page'; id: string } \| null`, the component takes `ChatContext \| null` |
| `patterns/ScreenGuide` | `shown` | - | - |
| `FilePicker` | - | - | `name`: described `string (bindable)`, component `string` (a note inside the type, not a different type) |
| `ToggleGroup` | - | - | `items`: described in full, the component names it `Item[]` (same shape, written twice) |
| `data/HistoryDiff` | - | - | `columns`: described in short (`Record<field, { label?, kind? }>`), component `Record<string, { label?: string \| null; kind?: ColumnKind }>` |
| `patterns/OnboardingChecklist` | - | - | `onconfirm`: described `(key) => Promise<void>`, component `(key: OnboardingStep['key']) => Promise<void>` |
| `LanguageSwitch`, `Toaster` | the component takes no properties | - | - |

### The site blocks against their template

Command: `python3 -I docs/operations/ui-count/09-scripts/blocks.py .`. It reads the 31 block definitions of `crates/modules/blocks/src/lib.rs` (18) and `layout.rs` (13), the fields of their props structs (`props.rs`, `layout_props.rs`), and what `themes/default/blocks/<block>.html` reads from `block.props`, one level into lists. 27 blocks came out equal.

| Piece | Property in the template, not described | Described, not in the template | Wrong type or default |
|---|---|---|---|
| `stage` | - | `arrange`: read by no template and no Rust file; it has one choice (`fan`) | - |
| `form` | - | `target`: read by the server, not the template (`crates/server/src/action.rs`) | - |
| `booking` | - | `service`: read by the server (`crates/server/src/booking.rs`); the template reads the prepared `b.service` | - |
| `frame` | - | `chip`, `note`, `tone`: read by the parent's template through `block.frames` (`themes/default/blocks/stage.html:8-15`), not by `frame.html` | - |

No template reads a field its block does not describe.
