# Commerce: configurable, AI-native selling for every store

**Box:** 3 (customer space, one SQLite per store). **Module:** `shop` (`crates/modules/shop`), one crate (founder, 2026-12-12). **Status:** written 2026-12-12; slice 1a built in #230 and its public pages in #245 (ADR 0026) on the founder's "build without more questions" (2026-12-13). No formal approval of the whole design is recorded.
**Related:** founder decisions 2026-12-12 (store sites: catalogue + request form first, online payment later); E1 expressiveness results (money needs compiled code; data, refs and constraints work at runtime; no compiled "person"); `KERNEL.md` (two consumers to enter); appointments v2 spec (`docs/superpowers/specs/2026-12-12-appointments-design.md`, branch `docs/appointments-design`); aiautobiz v2 research (`~/aiautobiz.irv2/docs/research/2026-12-12-agent-governance.md`, `…-ai-engine-gateway-runtime.md`).

## 1. Intent

Karbaft has many store customers: mobile shops, clothing, grocery, cosmetics and more. Each is a whole small business, not just a website. It has products, customers, wholesale suppliers, a till, cheques and installments, and often an Instagram page or an old site. Today it runs on paper, chat and memory.

We build the **commerce foundation once** and configure it per store, the way appointments became "configurable slot booking for every industry". Think "Amazon for one store", run by that store, with AI at the centre. The owner runs the business mostly by talking (typed chat in v1; voice later) and by showing:

- «فروش امروز چقدر بود؟ این هفته؟ سود این ماه؟ قسط بعدی کی است؟»: answered from real data, with links to the documents behind each number.
- A photo of the wholesaler's invoice becomes a draft purchase. A photo of the daily sales note becomes draft sales. A photo of a product becomes a draft product with title, category, attributes, description and a caption.
- At closing time the owner gets a short Bale digest; the system warns before a cheque falls due with too little cash.

Three properties, in this order: a **solid core** (compiled, never configured), **configurable** (data, not code), **extensible and AI-native** (the aiautobiz v2 governance model applied to commerce).

## 2. Goals, non-goals, anti-goals

**Goals**
- One foundation that serves at least four very different store types (proof set, §5.10) with pack data and switches only, no per-store code.
- Products with category, code, price, photos and **per-category attributes**; import from a spreadsheet or an old site export.
- Purchase and sale invoices, returns and expenses. Posting moves stock and money.
- Customers and suppliers with history and balance; payments, cheques and commitments with due dates.
- Chat on the dashboard and on Bale; photo intake; a proactive daily digest and warnings.
- A public catalogue with a request form; later online checkout through Zibal.
- `cloud` and `onprem`, Persian RTL, Jalali dates, toman shown over stored rial.

**Non-goals (v1)**
- سامانه مودیان (founder: not now). The invoice shape must not block it later.
- Multi-warehouse, multi-currency, manufacturing, payroll, loyalty programmes.
- Posting to or reading from Instagram/Telegram/WhatsApp (needs the ger relay RFC); Torob/Divar feeds.
- A general accounting package for accountants; a user-editable chart of accounts.
- MCP exposure to outside agents (aiautobiz E4); the seam is kept open, not built.
- Voice input: no speech-to-text capability or Iranian provider exists yet; parked until one is chosen (needs its own RFC).

**Anti-goals** (it fails even if it works)
- The owner has to understand debit and credit.
- A number in chat differs from the same number on a screen.
- The AI changes stock or money, or prices, without the owner's approval.
- A posted document is silently edited, so history no longer explains today's stock or cash.
- A counter sale is slower than writing it in the notebook.
- A new store type needs a developer.

## 3. Constraints
- Kernel rules: compiled module crate; entity store, commands, event log; every write is a command; `Autonomy` per command.
- Two to enter, three to freeze: invoices, stock and the books stay inside `shop`. Where this design needs a kernel seam, it names the other consumer.
- Money is integer rials (K11). Quantities are integers of thousandths (1 kg = 1000).
- Customer data is personal data: masked in lists, audited export, retention rule, redaction before any AI call.
- AI only through AvalAI or the local model; every call through the agent turn, so it is metered in `ai_invocation` and charged from the store's prepaid wallet (FD-20).
- No real money or customer data on a public host before H0's exit test. Until then each slice is proven on seeded demo stores.
- Name clash: core's `wallet` and `ledger_entry` are Karbaft billing the store. The store's own books use the `shop_` prefix.

## 4. Approaches considered
- **A. One `shop` module crate, layered inside** (core → configuration → AI surface). **Chosen by the founder, 2026-12-12.** Follows the kernel rule; fastest to real stores; cheap to split later.
- **B. Separate modules from day one** (`catalog`, `inventory`, `invoicing`, `ledger`). Rejected: freezes boundaries before any store has used them.
- **C. Runtime-defined tables** declared per store. Rejected for money and stock (E1); **kept for product attributes**, where E1 showed runtime data works (§5.6).

## 5. Design

### 5.1 The one rule
**Invoices and payments are the only way stock and money change.** Posting writes its stock movements and journal entries in one transaction. Every report, screen and chat answer reads movements and the journal through one set of metric functions (§5.8). Posted documents are immutable; fixes are returns or voids that write reversing entries. Drafts are freely editable.

### 5.2 Data (all tables `shop_`)

| Entity | Main fields | Notes |
|---|---|---|
| `category` | name, parent (2 levels), order, **attribute set** | attributes per category (§5.6) |
| `product` | name, code (unique SKU), barcode, category, unit, sale price, photos, active, on site, low-stock threshold, description, **attributes** (JSON, validated by the category's set), provenance | average cost and last cost are derived |
| `variant` | product, attribute values that vary (e.g. size, colour), own code/barcode, optional price override | only when the category marks attributes as varying; stock is per variant |
| `party` | kind (customer / supplier / both), name, phone (personal data), notes, opening balance | built-in «مشتری گذری» for walk-in sales |
| `invoice` | kind (sale / purchase / sale_return / purchase_return / expense), number (per kind, assigned at posting), party, Jalali date, status (draft / posted / void), source (dashboard / chat / bale / photo / storefront / import), discount, notes, original invoice, provenance, idempotency key | |
| `invoice_line` | invoice, product or variant (empty for expense lines), description, quantity, unit price, line discount, tax rate (default 0), expense category | |
| `stock_move` | product or variant, quantity ±, unit cost, line, reason (purchase / sale / return / adjust / opening) | append-only |
| `payment` | direction, party, method (cash / card / transfer / cheque / installment), amount, due date, status (planned / done / cancelled), cheque, invoice | planned = a commitment |
| `cheque` | direction (received / issued), number, bank, due date, amount, party, status (in hand / issued / endorsed / deposited / cleared / bounced / returned), endorsed-to party | |
| `journal_entry`, `journal_line` | date, document; account, amount ± | append-only, balanced; never shown to the owner |
| `request` | storefront request: items, name, phone (personal data), message, status | public intake; converted to a draft sale invoice |
| `price_rule` | scope (all / category / product / party kind), kind (percent / fixed / quantity break), period | applied when a draft is priced; the applied rule is stored on the line |

**Provenance** (on product, invoice, payment): `made_by` (person or agent role), `source_ref` (photo id, chat message id, import row), `approved_by`, `approved_at`, `edited_before_approval` (bool). Feeds earned autonomy (§5.9) and "where did this come from?".

### 5.3 The books (hidden double-entry)
A fixed, small chart of accounts, seeded: cash, bank/card, cheques receivable, cheques payable, receivables, payables, inventory, sales, sales returns, VAT payable, cost of goods sold, expenses (by category), owner's equity, opening balance. One fixed posting recipe per document kind.

- **Cheques** (Iranian practice): posted when they change hands, not when they clear. Issuing lowers the supplier's balance and raises cheques payable; clearing moves it to bank. A received cheque raises cheques receivable; endorsing it to a supplier (خرج چک) moves it to that supplier; a bounce reverses the step and puts the debt back.
- **VAT:** a per-line rate (default 0, per-store default). Present from day one because posted history is immutable.
- **Costing:** weighted moving average per product or variant. **Negative stock** allowed with a warning by default (a store must never be blocked at the counter); a switch forbids it.

### 5.4 Commitments («تعهدات مالی»)
Every `payment` with status planned, and every issued cheque not yet cleared. Reminders to the owner via `notify::owner` (Bale/SMS, PR #209). The proactive agent compares the next 7 days of commitments with cash and expected income (§5.9).

### 5.5 Screens
- **Quick sale** (counter): search/scan, quantity, total, payment method, post. Walk-in by default. Target: three-line cash sale under 15 seconds.
- Products, categories and attribute sets (generated forms; the product form shows the category's attributes); CSV import with preview and duplicate check by code.
- Purchases, returns, expenses; customers and suppliers with balances; payments, cheques and commitments.
- **Today:** sales, cash in, low stock, commitments this week, drafts waiting for approval.
- **Inbox of drafts:** everything an agent made, with its source (the photo, the message) beside it; approve, edit, reject.

### 5.6 Configuration layer (data, not code)
What varies between stores lives in data, seeded by packs and owned by the dashboard ("manifests seed, the dashboard owns"):

- **Attribute sets per category:** each attribute has a key, Persian label, synonyms, type (text / number / choice / boolean / date), unit, required, shown on site, **varies** (creates variants), searchable. A mobile shop's «گوشی» set has brand, model, storage, colour (varies), IMEI-tracked (bool), warranty months. A clothing «پیراهن» set has size and colour (both vary), material. Grocery «برنج» has weight per pack and brand. Validation uses the same JSON Schema machinery as entities (`x-label`, `x-order`, `x-widget`), so generated forms render them.
- **Units** with decimal scale and Persian names; **price rules**; numbering per kind; default tax rate.
- **Runtime switches:** negative stock; prices on site; staff may see cost and profit; reminder timing; quick-sale default payment; digest time; which agent roles are on; per-kind earned-autonomy thresholds.
- **Packs** (`packs/<store-type>/`) seed categories, attribute sets, units, switches, sample products with media (pack media, #210) and the business-brain text.

### 5.7 Extensibility
- **Events:** posting and state changes emit events (`shop.sale.posted`, `shop.purchase.posted`, `shop.stock.low`, `shop.cheque.due`, `shop.request.created`, …) in the event log. The proactive agent, notifications and future modules subscribe; nothing calls into `shop` internals.
- **Commands are the API:** every action is a command with a JSON Schema, usable by the dashboard, the agent, Bale and (later) MCP.
- **Channels are adapters** over one catalogue and one stock: site (slice 1), Bale (slice 4), later Instagram, Torob, Zibal checkout.
- **Public surface seam:** blocks are core-only today and core must not read module tables. The appointments spec (§4, option B) deferred a module public-blocks-and-routes seam until "the product catalogue needs public pages (second consumer)". This is that consumer. **Ownership:** the appointments lane builds its `booking` block the existing core way (its option A) and does not build the seam. Shop slice 1 builds the seam as its own first PR (FD-23: shared seams land first), records it in `KERNEL.md` as proposed with an ADR, and a follow-up moves `booking` onto it, which is the second-consumer proof.

### 5.8 Semantic layer (one definition per number)
Metrics are Rust functions over movements and the journal, each with a Persian name, synonyms and a description: sales, returns, net sales, gross profit, stock value, stock of X, low stock, slow movers (no sale in N days), receivables, payables, cash position, commitments in range, top products, top customers. Periods are Jalali; weeks start Saturday. **Screens and agent tools call the same functions**; a test asserts equality. Every answer carries the list of documents behind it, so chat can link them.

### 5.9 AI-native surface

**Two seams this needs** (today the agent turn offers only built-in reads and the page commands in `SIMULATED_COMMANDS`; every write is a dashboard changeset; module commands are never offered and there is no in-chat confirm):
1. **Module agent tools:** modules register read commands, metrics and draft commands as tools; an Ask-tier write is confirmed in chat with a single-use token bound to its exact arguments, recorded in the event log. Other consumer: appointments' tool table (its §5.8).
2. **Risk tier and agent roles** (aiautobiz E1): `risk_tier` on commands, per-role agent actors, role pause, a global pause. Other consumer: the aiautobiz drafter/researcher roles and appointments.
3. **Image input on the `ai` capability:** `Message.content` is text-only today. Adding image parts is a capability change (adapter plus the local-model contract); it has one consumer (the Reader), so it is shaped as an adapter extension, not a new primitive, and needs the founder's provider decision (§9).
Seams 1 and 2 enter `KERNEL.md` as proposed, each with an ADR, in slice 4. **Photo channels:** dashboard upload in v1; photos sent on Bale follow once the hub carries images (hub work, box 1).

**Risk tiers for commerce** (aiautobiz R0–R4, A0–A4):

| Tier | Commerce examples | Agent may |
|---|---|---|
| R0 | metrics, catalogue reads, public stock | silently (A3) |
| R1 | party reads (phone redacted), balances | silently, role-scoped |
| R2 | create/edit **drafts** (invoice, product, payment), tags, reminders | act and report (A2) |
| R3 | post an invoice or payment, convert a request, send a message to a customer | owner confirms each (A1); may become earned (A4) per kind |
| R4 | change prices or price rules, void, refund, cheque bounce, delete, switches, payments through a gateway | never; the owner does it |

**Earned autonomy (A4):** per document kind and source (e.g. "sale drafts from the note photo"), after N consecutive approvals with no edits (default 30, a switch), the owner may opt in to auto-post that kind. One edited or rejected draft resets the count. Never for R4.

**Agent roles (Rule of Two: at most two of untrusted input, sensitive data, power to change state):**

| Role | Untrusted input | Sensitive data | Changes state | Tools |
|---|---|---|---|---|
| **Bookkeeper** (owner's chat and voice) | no (owner only) | yes | drafts; R3 with confirm | metrics, reads, drafts, post-with-confirm |
| **Reader** (photos: supplier invoice, sales note, product photo) | yes | no | no | extraction only, to a fixed JSON schema; its output becomes drafts through code, never through free text |
| **Watcher** (proactive) | no | yes | no (only notifies the owner) | metrics, events, `notify::owner` |
| **Storefront assistant** (later) | yes (visitors) | no (public catalogue only) | creates a `request` only | public catalogue and stock |

**Photo intake pipeline:** image stored as media → Reader extracts to a fixed schema (supplier, date, lines: name, code, quantity, unit price, totals) → code matches lines to products by code, barcode, then Persian-normalised name and synonyms → a draft invoice with unmatched lines flagged and the photo shown beside it → owner edits and approves. A line never matched is never invented into a product without an R2 draft product the owner sees.

**Proactive watcher (rules, not free-form):** daily closing digest on Bale (time is a switch); cheque or installment due within 2 days; 7-day cash shortfall against commitments; stock below threshold with a draft purchase to the usual supplier; slow movers weekly (suggestion only; a discount is R4).

**Budgets and kill switch:** every AI call is metered and charged from the store's wallet (hold → capture); per-store daily AI cap with Bale alerts at 50/80/100%; `/pause agents` from Bale stops all roles for that store.

**Audit:** event log fields per agent action as in aiautobiz §3.6: actor role, run id, command, risk tier, decision and reason, approver, time to approve, edited, source refs, model and cost. Never prompts, replies or customer phones.

**Business brain:** the pack seeds the brain text (what the store sells, its words); the owner edits it; the agent reads it each turn.

### 5.10 Proof set (Claude's pick; founder may swap)

| | Mobile shop | Clothing | Grocery | Cosmetics |
|---|---|---|---|---|
| Hard case | serial/IMEI per unit, warranty, accessories | size × colour variants, seasons | weight units, many cheap items, fast counter | expiry dates, brands, many look-alike names |
| Units | عدد | عدد | کیلو, بسته, عدد | عدد |
| Varies | colour, storage | size, colour | none | shade |
| Must work by pack only | yes | yes | yes | yes |

IMEI tracking and expiry dates are attributes in v1 (recorded on the purchase line and shown), not per-unit stock tracking; full lot/serial stock is a W item if a real store needs it.

## 6. Slices
Order changed on 2026-12-22 (the founder: "yes, buyer's side first"): the buyer's side comes first (catalogue, then cart and order, then online payment), before invoices and stock. The other slices keep their numbers.

1. **Catalogue + configuration:** categories, attribute sets, products, variants, photos, CSV import, the four packs, the public-surface seam, `product_grid` and product page, request form → `request`. (Founder's "catalogue first".)
- **1b. Cart and order:** a cart, checkout and an order the owner moves through its states; payment by card-to-card or on delivery (`docs/superpowers/specs/2026-12-22-shop-step2-cart-order-brief.md`).
- **1c. Online payment** through Zibal.
2. **Invoices and stock:** parties, sale/purchase/return/expense invoices, quick sale, stock moves, average cost, price rules, low stock.
3. **Money:** payments, cheques, commitments and reminders, the books, balances, profit, Today screen, the metric functions.
4. **Talk and show:** the two kernel seams (§5.9), Bookkeeper on dashboard and Bale, Reader with supplier-invoice photo first, then sales note, then product photo; drafts inbox; budgets and pause.
5. **Watcher and earned autonomy:** closing digest, due and shortfall warnings, reorder drafts, A4 opt-in.
6. **Storefront assistant.**

Every slice ships its metric functions and screens together; each is proven on the four demo stores before any real store's data goes in, and only after H0's exit test.

## 7. Testing
- Books: every document kind leaves the journal balanced (property test over random documents).
- Stock: on-hand equals the sum of moves per product and variant; average cost matches a hand table; return and void reverse exactly.
- Semantic layer: screen and tool return identical numbers for a seeded week in each demo store.
- Configuration: each of the four packs applies cleanly; a product missing a required attribute is rejected; adding an attribute to a set needs no migration.
- Jalali periods (Saturday week, month ends, Nowruz).
- AI governance: an R3 tool without a valid confirm token returns `NeedsApproval`; an R4 tool for an agent is denied; a reused or altered confirm token is rejected; a draft never moves stock; Reader output that fails the schema creates nothing; a paused store's agent runs nothing; the same photo submitted twice yields one draft (idempotency key).
- Photo intake eval: a small golden set of supplier invoices and sales notes per demo store; matching accuracy is reported, not gated, in v1.
- Personal data: phone masked in lists and redacted in agent reads; export audited.

## 8. Claude's calls (founder may overrule)
- The proof set: mobile, clothing, grocery, cosmetics.
- Customers and suppliers live in `shop_party`, not `crm` (E1 gap: a contact needs a business). When CRM and shop both need a person, that is the second consumer that promotes a Party primitive.
- Hidden double-entry with a fixed chart; weighted moving average; negative stock allowed with a warning.
- Cheques as their own entity, posted when they change hands, with endorsement.
- Per-line VAT from day one, default 0.
- Variants in v1 (clothing needs them), limited to attributes marked "varies"; serial and expiry as attributes, not tracked stock.
- Price changes and price rules are R4: the agent may suggest, never change.
- Voice is out of v1.
- Photo intake from dashboard upload first; Bale photos after hub support.
- The operator's emergency edit (`daftar::put`) refuses `shop_stock_move`, `shop_journal_*` and posted invoices and lines; a small core change in slice 2, so immutability has no back door.
- Supplier-invoice photo is the first Reader task (highest time saved).
- Earned autonomy threshold 30, per kind and source, reset on any edit.
- Slices 1 and 4 each build a kernel seam with a named second consumer.

## 9. Open, for the founder
- Who uses it day to day: owner only, or owner plus sellers? **Needed before slice 2**: a seller role sets the permissions on post/void/payment commands and cost/profit masking in every metric.
- Photo reading: may photos go to AvalAI vision (the image leaves the store's box and can't be text-redacted), or local model only? Supplier invoices carry little personal data; sales notes may carry customer names.
