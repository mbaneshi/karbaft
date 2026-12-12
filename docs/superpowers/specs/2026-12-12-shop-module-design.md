# Shop: one small store's whole business, AI-native

**Box:** 3 (customer space, one SQLite per shop). **Module:** `shop` (`crates/modules/shop`), one crate. **Status:** draft for founder approval, 2026-12-12. **Related:** founder decisions 2026-12-12 ("store sites: catalogue + request form first, online payment later"), E1 expressiveness results (money needs compiled code; no compiled "person"), `KERNEL.md` (two consumers to enter), appointments v2 spec (`docs/superpowers/specs/2026-12-12-appointments-design.md` on branch `docs/appointments-design`: tool tiers, and §4 option B naming the product catalogue as the second consumer of a module public-surface seam).

## 1. Intent

A small shop (فروشگاه) is a whole small business, not only a website. It has products, customers, wholesale suppliers, a till, cheques and installments, and often an Instagram page or an old site. Today it runs on paper, chat and memory.

Karbaft gives it digital transformation as a feature set of the product: think "Amazon for one shop", run by that shop, with AI at the centre. The owner runs the business mostly by **talking**: «فروش امروز چقدر بود؟», «این هفته؟», «قسط بعدی کی است؟», «چی دارد تمام می‌شود؟». The system answers from real data. Later, the owner photographs the handwritten daily sales note; the AI drafts the sales, the owner approves, and stock, income and everything downstream follow.

In-person sale is first-class (most small shops sell at the counter). The online storefront and social pages are extra channels over the same products and stock.

## 2. Goals, non-goals, anti-goals

**Goals**
- Products with category, code, price and photos; import from a spreadsheet or old site export.
- Purchase invoices from wholesalers and sale invoices to customers. Posting an invoice moves stock and money.
- Customers and suppliers, with their history and balance (who owes me, whom I owe).
- Payments in and out (cash, card, transfer, cheque, installment), including **future** ones with due dates: the shop's financial commitments.
- Plain-Persian answers in chat for sales, stock, receivables, payables, cash and upcoming commitments, identical to the numbers on screen.
- A public catalogue on the shop's site with a request form (founder decision), later online checkout through Zibal.
- Works in `cloud` and `onprem`, Persian RTL, Jalali dates, toman shown over stored rial.

**Non-goals (v1)**
- سامانه مودیان (national e-invoicing): out of scope for now (founder, 2026-12-12). The invoice data shape must not block it later.
- Product variants (size/colour matrices), multi-warehouse, multi-currency, manufacturing, payroll.
- Posting to or reading from Instagram/Telegram/WhatsApp (needs the ger relay RFC).
- A general accounting package for accountants.

**Anti-goals** (it fails even if it works)
- The owner has to understand debit and credit to use it.
- A number in chat differs from the same number on a dashboard screen.
- The AI changes stock or money without the owner's approval.
- A posted invoice can be silently edited, so history no longer explains today's stock or cash.
- Data entry is slower than the paper notebook for a counter sale.

## 3. Constraints
- Kernel rules: compiled module crate; entity store + commands + event log; every write is a command; agent tools are those commands; `Autonomy` per command (`Auto` / `Ask` / `Never`).
- "Two to enter, three to freeze": invoices, stock and the shop journal stay **inside** `shop`. A piece moves to the kernel only when a second real consumer needs it.
- Money is integer rials (K11). Quantities are decimals with a per-unit scale (see 5.2).
- Customer data is personal data: masked in lists, audited export, retention rule, redaction before any AI call.
- No foreign runtime dependencies. AI through AvalAI or the local model only.
- No real money or customer data on a public host before H0's exit test.
- Name clash to avoid: core already has `wallet` and `ledger_entry` (Karbaft billing the site). The shop's books use the `shop_` prefix and are unrelated.

## 4. Approaches considered
- **A. One `shop` module crate, layered inside** (catalogue → invoices and stock → money → AI). **Chosen by the founder, 2026-12-12.** Follows the kernel rule (one consumer stays inside its module), fastest to a real shop, cheap to split later.
- **B. Separate modules from day one** (`catalog`, `inventory`, `invoicing`, `ledger`). Rejected: freezes boundaries before any shop has used them.
- **C. Runtime-defined tables** declared by the owner or the agent. Rejected: E1 showed money computations need compiled code.

## 5. Design

### 5.1 The one rule
**Invoices and payments are the only way stock and money change.** Posting an invoice writes, in one transaction, its stock movements and its journal entries. Every report and every chat answer reads from movements and the journal, never from a separately maintained counter. That is what keeps chat and screens equal.

Posted documents are immutable. A mistake is fixed by a **return** (credit note) or a **void**, which writes reversing movements and entries. Drafts are freely editable.

### 5.2 Data (all tables prefixed `shop_`)

| Entity | Fields (main) | Notes |
|---|---|---|
| `category` | name, parent (2 levels), order | |
| `product` | name, code (unique, shop-chosen SKU), barcode (optional), category, unit (عدد, کیلو, متر, بسته…), sale price, photos (media refs), active, show on site, low-stock threshold, description | last purchase cost and average cost are derived, not typed |
| `party` | kind (customer / supplier / both), name, phone (personal data), notes, opening balance | one built-in party «مشتری گذری» for walk-in sales |
| `invoice` | kind (sale / purchase / sale_return / purchase_return / expense), number (per kind, sequential, assigned at posting), party, Jalali date, status (draft / posted / void), source (dashboard / agent / storefront / photo), discount, notes, original invoice (for returns) | |
| `invoice_line` | invoice, product (empty for expense lines), description, quantity, unit price, line discount, tax rate (default 0), expense category (expense lines) | |
| `stock_move` | product, quantity (+/−), unit cost, invoice line, reason (purchase / sale / return / adjust / opening) | append-only |
| `payment` | direction (in / out), party, method (cash / card / transfer / cheque / installment), amount, due date, status (planned / done / cancelled), cheque (for method cheque), invoice (optional) | a **planned** payment is a commitment |
| `cheque` | direction (received / issued), number, bank, Jalali due date, amount, party, status (in hand / issued / endorsed to a supplier / deposited / cleared / bounced / returned), endorsed-to party | own entity because one cheque lives through several states |
| `request` | storefront request: products and quantities, name, phone (personal data), message, status (new / converted / closed) | public intake entity; the owner converts it to a draft sale invoice |
| `journal_entry` + `journal_line` | date, document ref; account, amount (+/−) | append-only, balanced per entry; the owner never sees it |

Quantities: a decimal stored as an integer of thousandths (1 kg = 1000), so کیلو and متر work without floats.

### 5.3 The books (hidden double-entry)
A fixed, small chart of accounts, seeded, not editable in v1: cash, bank/card, cheques receivable, cheques payable, receivables, payables, inventory, sales, sales returns, VAT payable, cost of goods sold, expenses (by expense category), owner's equity, opening balance. Each document kind has one fixed posting recipe (sale → receivable/sales and COGS/inventory; payment in → cash/receivable; and so on). The owner sees only the outcomes: sales, profit, cash on hand, who owes me, whom I owe, upcoming commitments.

**Cheques** (Iranian practice, اسناد دریافتنی/پرداختنی): a cheque posts when it changes hands, not when it clears. Issuing one to a supplier lowers what we owe them and raises cheques payable; clearing moves it to bank. A received cheque raises cheques receivable; endorsing it to a supplier (خرج چک) moves it to that supplier's balance; a bounce reverses the step and puts the debt back on the party. **VAT:** each line carries a tax rate (default 0, set per shop); posting credits VAT payable. It is there from day one because posted documents are immutable and adding tax later would mean migrating history.

**Costing:** weighted moving average per product, computed at posting. **Negative stock** (selling before the purchase is recorded) is allowed with a visible warning, because a shop must never be blocked at the counter. A runtime switch can forbid it.

### 5.4 Commitments («تعهدات مالی»)
A commitment is any `payment` with status `planned` (an installment, rent) or any issued `cheque` not yet cleared. Due-date reminders go to the owner through `notify::owner` (Bale/SMS, PR #209) one day before and on the day. «قسط بعدی کی است؟» = the earliest planned outgoing payment. Cheques received with a future date are expected income the same way.

### 5.5 Owner and staff screens (dashboard)
- **Quick sale** (the counter screen): search or scan a product, quantity, total, payment method, post. Walk-in customer by default. Target: a three-line cash sale in under 15 seconds.
- Products and categories (generated lists and forms, photo upload, CSV import with preview and duplicate check by code).
- Purchase invoice entry, returns, expenses.
- Customers and suppliers with balance and history.
- Payments and the commitments list (by due date).
- **Today**: today's sales, cash in, low stock, commitments due this week.

### 5.6 Storefront (public site)
- A core block `product_grid` (by category) and a product page, rendered on the server from `shop_product` where `show on site` is set. No JS needed.
- A **request form** per product or cart (founder decision: catalogue + request form first). Visitors may run only `Auto` intake commands, so the form creates a `shop_request` (rate-limited, retention rule) and notifies the owner. The owner, or the agent with Ask, converts it into a **draft sale invoice** with source `storefront`; nothing moves stock until the owner posts it.
- **The seam:** blocks are core-only today, and core must not read module tables. The appointments spec (§4, option B) deferred a kernel seam for modules to register public blocks and routes until "the product catalogue needs public pages (second consumer)". This is that consumer. Slice 1 therefore builds the seam (`ModuleBuilder` registers a block renderer and public routes), enters it in `KERNEL.md` as **proposed** with appointments' `booking` block as the other consumer, and records it in an ADR. `product_grid` and the product page are shop-owned, not core.
- Online checkout through the existing Zibal payment intent is a later slice.

### 5.7 AI-native surface
**Seam needed first.** Today the agent turn offers only built-in reads (`read__pages`, `read__page`, `read__brain`) and the page commands in `SIMULATED_COMMANDS`; every agent write becomes a changeset approved on the dashboard. Module commands are never offered and there is no in-chat confirm. Slice 4 builds the seam: modules register read commands and drafts as agent tools, and an `Ask` write is confirmed in chat (a single-use confirm token tied to the exact arguments, recorded in the event log). Appointments' tool table (its §5.8) is the other consumer, so it enters `KERNEL.md` as proposed with an ADR. Until slice 4, the read commands below exist and back the dashboard screens, so nothing is written twice.

Every command is an agent tool. Answers come from **read commands** with fixed meaning, never from free SQL, so chat and screens share one definition:

| Tool | Effect | Autonomy |
|---|---|---|
| `shop_sales_summary` (period: today / week / month / custom Jalali) | read | Auto |
| `shop_top_products`, `shop_low_stock`, `shop_stock_of` | read | Auto |
| `shop_balances` (receivables, payables), `shop_cash_position` | read | Auto |
| `shop_commitments` (upcoming planned payments) | read | Auto |
| `shop_find_product`, `shop_find_party` | read; phone masked | Auto |
| `shop_draft_invoice`, `shop_draft_payment` | creates a draft only | Auto |
| `shop_post_invoice`, `shop_record_payment`, `shop_void` | moves stock or money | Ask (owner confirms in chat) |
| `shop_set_switch` | changes a runtime option | Ask |

Weeks start on Saturday. Periods are Jalali.

**Photo of the daily note (later slice):** the owner sends a photo in chat → a vision model reads it → the agent matches lines to products and creates **draft** sale invoices, showing what it could not match → the owner corrects and approves → posting does the rest. Which model reads the photo is open (see §9), because a photo cannot be text-redacted.

### 5.8 Runtime switches
Allow negative stock (default on); show prices on the site (default on); staff may see cost and profit (default off); reminder timing; default payment method for quick sale.

### 5.9 Roles
Owner: everything. **Seller** role: quick sale, drafts, customers, own day's sales; no cost, profit, payables or voids. (The current identity primitive has one `admin` role; the seller role is the first second role. See §9.)

## 6. Slices (each shippable, each to a real shop)
1. **Catalogue:** categories, products, photos, CSV import, `product_grid` block, request form → draft sale invoice. (Matches the founder's "catalogue first".)
2. **Invoices and stock:** parties, sale/purchase/return invoices, quick sale, stock moves, average cost, low stock.
3. **Money:** payments, commitments and reminders, hidden journal, balances, profit, the Today screen.
4. **Talk to it:** the read tools in 5.7, draft tools, Ask-tier posting in chat.
5. **Photo note → drafts.**
6. **Online checkout** through Zibal.

Read commands for a slice's data ship with that slice and back its screens; they become chat tools in slice 4, when the seam exists. Slices 1 and 4 each build a kernel seam (public blocks, module agent tools); the rest stays inside `shop`. Until H0's exit test passes, every slice is checked on a demo shop with seeded data, not real customer data.

## 7. Testing
- Posting recipes: every document kind leaves the journal balanced (property test over random invoices and payments).
- Stock: on-hand = sum of moves; average cost matches a hand-computed table; return and void reverse exactly.
- Read tools and dashboard numbers come from the same function; a test asserts equality for a seeded week.
- Jalali periods (Saturday week start, month ends, Nowruz year change).
- Personal data: phone masked in lists and in agent reads; export audited.
- Agent: an `Ask` tool without confirmation returns `NeedsApproval`; a draft never moves stock.

## 8. Claude's calls (founder may overrule)
- Customers and suppliers live in `shop_party`, not in `crm`. Reason: `crm_contact` needs a business (E1 gap) and a walk-in buyer has none. When CRM and shop both need a "person", that is the second consumer that promotes a **Party** primitive to the kernel (PRIMITIVES #7).
- Hidden double-entry with a fixed chart of accounts, instead of a simple cashbook, so profit, balances and cash always agree.
- Weighted moving average costing; negative stock allowed with a warning.
- Immutable posted documents; fixes by return or void.
- Quantities as integer thousandths.
- Cheques as their own entity, posted when they change hands, with endorsement (خرج چک).
- A per-line tax rate (default 0) and a VAT payable account from day one.
- The storefront form creates a `shop_request`, not an invoice, because visitors may only run `Auto` intake commands.
- Slices 1 and 4 build the two kernel seams (module public blocks, module agent tools) with appointments as the other consumer.

## 9. Open, for the founder
- Which real shop is this first for, and what does it sell? (Decides variants, the seller role's timing, and the seed demo shop.)
- Who uses it day to day: the owner alone, or the owner plus sellers? (Decides whether the seller role is in slice 2 or later.)
- Photo reading: AvalAI vision (photo leaves the shop) or a local model only?
- Variants (size/colour): really out of v1? A clothing or shoe shop needs them early.
