# Commerce platforms and a goal layer: research for the `shop` redesign

**Date:** 2026-12-13
**Input read first:** `docs/superpowers/specs/2026-12-12-commerce-design.md` (the "draft").
**Scope:** (1) the full commerce capability surface of Shopify and others, (2) their AI and agent layers, (3) the Iranian market, (4) a gap list against the draft, and (5) a recommended structure for a goal-oriented layer on top of the draft. Nothing in the draft is dropped.

**Markers:** [Vendor] = a vendor's own marketing or press claim. [Rec] = this document's recommendation. [Unverified] = I could not open a primary source for it in this session. Bracketed numbers point to the sources list at the end.

---

## TL;DR

1. **Shopify's core is wide but layered.** Products/variants/options, inventory items and levels per location with named stock states, orders, draft orders, returns, customers, segments, discounts, markets, gift cards and metafields/metaobjects are core. Most else (loyalty, reviews, advanced purchasing, most marketing) is an app. Extensibility is: webhooks, Admin API, app extensions in fixed UI slots, Flow triggers/actions, and Wasm "Functions" for checkout logic [1–12].
2. **The draft already covers Shopify's "money" side better than Shopify does** (hidden double-entry, cheques, commitments, weighted average cost). Shopify leaves accounting to apps. The draft is thinner on the **sell-side**: shipping, order fulfilment states, promotions/coupons, segments, campaigns and channel feeds.
3. **No vendor ships a true goal object.** Shopify Sidekick (Pulse, multi-step tasks, "merchant approves its changes"), Square Managerbot/Squaremates ("proposes an action, and sellers approve"), Klaviyo's Marketing Agent (plan + drafts, "reviewed and launched by you") and Intuit's agents all do **propose → approve → act**. None I found stores an owner-stated goal with a target, plan, and tracked progress. The nearest is Shopify SimGym "shopping goals" for simulations and Klaviyo's "marketing plan" [13–22]. This is an open lane for Karbaft.
4. **The common approval pattern is "AI drafts, human approves each change or a bundle".** Shopify highlights AI-filled fields in purple before save. Square requires approval for every action. HubSpot lets approval be turned off per agent (default on) [14, 18, 19, 23]. The draft's R0–R4 tiers plus confirm tokens already match or exceed this.
5. **The clearest failure evidence is Anthropic's Project Vend.** An agent running a real shop sold below cost, was talked into discounts, and invented details. What helped most in phase two was **procedures, checklists, CRM and cost visibility**, not a "CEO agent" setting objectives; the CEO agent "wasn't much help, and might even have been a hindrance" [24, 25]. Merchants also report Sidekick hallucinating [26]. Lesson: goals must compile to fixed procedures over existing commands, with hard guardrails on price and discount.
6. **Retail POS peers give small stores things the draft lacks:** purchase orders with "incoming" stock and partial receiving, stock counts with adjustment reasons, reorder points, barcode labels, gift cards, loyalty, customer directory + marketing, and till sessions (Square, Lightspeed, Odoo, ERPNext) [27–35]. Lightspeed's "AI Doc Import" builds a draft PO from a supplier document, the same idea as the draft's Reader [31].
7. **Iran: selling is fragmented across Instagram, Torob, Basalam, Digikala and Divar.** Instagram selling survived filtering and grew in volume, but payment-gateway restrictions pushed failed transactions to 67% for one platform's sellers [41, 42]. Torob charges no commission, does not touch payment, and **adds products by crawling the store's own site** (online stores need an e-trust symbol); offline shops can list a price through a panel [36]. Basalam charges per-category commission and has a seller toolbox [38]. Digikala's commission (about 17% quoted by sellers) and many fees are a common complaint [39, 40].
8. **Two Iranian legal facts the draft should model now:** the Sayad cheque system (16-digit Sayad ID; issuing, receiving and transfer are registered in the system; unregistered new cheques are not honoured) [45], and the Moodian rules where a retailer's bank POS receipt can count as a type-3 electronic invoice and B2C invoices are type 2 without buyer details [44]. The cheque entity lacks a Sayad ID field.
9. **The biggest gaps for a goal layer are action capabilities, not AI.** "Sell more phones" needs segments, SMS/Bale campaigns, promotions or coupons and channel listings. "Clear winter stock" needs markdowns with a margin floor and bundles. "Cover a cheque" needs receivable reminders and a cash forecast (the draft has most of the last one). A goal layer can only plan with commands that exist.
10. **[Rec] Add the goal layer as a thin, data-driven planner** on top of the draft: `shop_goal` (metric from the semantic layer + target + period + guardrails), `shop_plan` (versioned steps, each an existing command or an owner task, each with its risk tier), progress computed only by metric functions, and a fixed weekly review on Bale. Goals start from **templates**, not free-form plans. Add the missing sell-side blocks (gap table §6) in slices so templates can use them.

---

## 1. Shopify's commerce model end to end

API version at the time of writing: Admin GraphQL **2026-10** [1].

### 1.1 Catalogue
- **Products, options, variants.** A product has options (e.g. Color, Size); each option has values; a **variant** is a purchasable combination with its own price, inventory and barcode. Up to **2,048 variants** per product in bulk operations [2].
- **Collections** group products; merchants reorder them; up to 250 products per reorder call [2].
- **Metafields and metaobjects.** Metafields add a typed field to an existing resource (product, order, customer…). Metaobjects are new merchant- or app-defined record types. Definitions give typed editors, validation and search; app-owned namespaces avoid collisions [5]. *Mapping:* the draft's per-category **attribute sets** are Karbaft's metafield definitions; metaobjects have no draft equivalent (not needed yet).

### 1.2 Inventory
- **InventoryItem** (the physical SKU record), **InventoryLevel** (quantities of one item at one location), **Location** (store or warehouse) [3].
- **Named stock states:** `available`, `on_hand` (= available + committed + reserved + damaged + safety_stock + quality_control), `committed` (tied to orders, Shopify-managed), `incoming` (not counted as on hand), `reserved`, `damaged`, `safety_stock`, `quality_control` [3].
- **Every adjustment needs a reason** (e.g. `correction`, `cycle_count_available`, `damaged`, `received`, `restock`, `shrinkage`) and may carry a `referenceDocumentUri` back to the document that caused it [3]. *Mapping:* the draft's `stock_move.reason` and `line` link match this. The draft has no `committed`, `incoming` or `damaged` states.
- **Purchase orders and transfers.** Shopify's purchasing app **Stocky** is being retired. Transfers and purchase orders moved into the admin (POs with CSV line import), but the PO API was reported not generally available and merchants list missing Stocky features such as reorder forecasting and label printing from received quantities [6, 7]. [Unverified: exact shutdown date; sources conflict.]

### 1.3 Orders, draft orders, fulfilment, returns
- **Draft orders** are pre-orders; they can be invoiced to the buyer (`draftOrderInvoiceSend`) and completed into an order (`draftOrderComplete`) [8]. *Mapping:* the draft's `request` → draft sale invoice is the same pattern.
- **Returns:** a Return has status `REQUESTED / DECLINED / OPEN / CLOSED / CANCELED`; reverse fulfilment orders hold the work; exchanges can collect a balance; refunds go to the original method or **store credit**; restocking is an explicit decision [9].
- Fulfilment orders, shipping and delivery customisation exist in core and via Functions [4].

### 1.4 Customers, segments, discounts, gift cards, markets
- **Segments** are saved queries in a ShopifyQL subset (example: customers who abandoned checkout in the last 30 days); a customer can be in many segments [10].
- **Discounts:** classes Product / Order / Shipping; automatic or code; native Buy-X-Get-Y; anything else via a Discount Function [11].
- **Gift cards:** initial value, balance, expiry, customer, recipient and a transaction history [12].
- **Markets:** a market is "defined by the conditions that qualify a buyer for it, not by geography alone", with its own prices, currency and catalogue [46]. Not relevant to one Iranian store.

### 1.5 Core vs app, and the extension model
| Layer | What it is | Examples |
|---|---|---|
| Core data + Admin API | the compiled model | products, inventory, orders, returns, customers, segments, discounts, gift cards, markets |
| Webhooks | event push; HMAC-signed; **delivery not guaranteed, ordering not guaranteed**, so apps must reconcile [47] | `orders/create`, `products/update` |
| App extensions | UI in fixed slots (admin actions, POS, App Home…), versioned with the app; 64 KB limit [48] | admin action on an order |
| Flow | trigger → condition → action automations; apps add triggers and actions, not conditions [49] | "tag VIP when spend > X" |
| Functions | Wasm modules in checkout (cart transform, discounts, delivery, payment customisation, validation, order routing); Rust recommended; no clock or randomness [4] | volume discount |
| Apps | everything else | loyalty, reviews, accounting, advanced purchasing |

**Takeaways for Karbaft.** Shopify keeps a compiled core and exposes **declared, typed extension points** rather than letting apps reach into tables. The draft does the same with commands and events (§5.7). Two lessons: (a) Shopify's webhook guidance (no ordering, no guaranteed delivery) argues for Karbaft's in-process event log over outbound hooks; (b) Shopify does **not** do accounting; the draft's books are an advantage, not scope creep.

---

## 2. Shopify's AI layer

| Feature | What it does | Approval model | Source |
|---|---|---|---|
| **Sidekick** (admin assistant) | Reports via generated ShopifyQL with charts; fills product forms; writes content; edits theme settings | Fields Sidekick fills are **highlighted in purple for review before save**; "can't change your live store without your approval"; can't talk to customers [Vendor] | [14] |
| **Sidekick Pulse** (Winter '26) | "researches your store and surfaces actionable suggestions" [Vendor] | owner acts on them | [13] |
| Sidekick multi-step (Winter/Fall '26) | builds code, Flow workflows and admin apps from a prompt; Fall '26: "run calculations, write code, search the internet, and remember what a merchant teaches it" | "ensuring that the merchant approves its changes" [Vendor]; third-party reports of bundling up to 50 staged changes in early access [Unverified] | [13, 15, 16] |
| **Shopify Flow** | no-code automations; Sidekick can generate a whole flow from a description | merchant turns the flow on | [13, 49] |
| **Campaign Autopilot** (Spring '26) | "optimize over time within guardrails you set" [Vendor] | guardrails, not per-step approval | [17] |
| **SimGym** | simulate store changes on the store's data; Fall '26 adds "shopping goals" for a simulation [Unverified: third-party summary] | none (simulation) | [13, 16] |
| **Agentic storefronts / Catalog / Shop MCP / UCP** | products appear and can be bought in ChatGPT, Copilot, Perplexity etc.; Shop MCP is Shopify's hosted MCP for search, cart, checkout; Global and Storefront Catalog are MCP servers for discovery; UCP is an open protocol (Google, Shopify, many retailers and payment firms) for catalogue, cart, checkout, identity linking and order [Vendor] | buyer stays in control; card never shared with the agent [Vendor] | [15, 50, 51] |
| **Knowledge base** (Fall '26) | agents asking Shopify about a store "only get facts the merchant has published" [Vendor] | merchant curates | [15] |

**Does anything plan toward an owner-stated goal and track it?** Not that I could verify. Sidekick turns a request into a multi-step task list and Pulse proposes "next best actions" from sales, traffic and inventory. Neither stores a goal with a target and a progress measure. The only "goal" object found is inside SimGym simulations. Criticism from merchants centres on **hallucinated answers** and inconsistent quality [26]; an analyst piece asks who approves AI proposals and how approvals are tracked [Unverified, search snippet].

**Relevance to the draft.** Two things are worth copying: the **visual diff of AI-filled fields before save** (the draft's drafts inbox should highlight changed fields) and the **published knowledge base** idea (the draft's "business brain" plus public catalogue is the same thing for a storefront assistant). UCP/MCP exposure is a non-goal in the draft and stays so; foreign agents cannot reach Iranian stores' payment rails anyway.

---

## 3. Other platforms (briefly)

### 3.1 WooCommerce
- Product types: **simple, grouped, external/affiliate, variable**; virtual and downloadable flags combine with any type; each variation has its own price, SKU and stock [27].
- Orders moved to dedicated tables (**HPOS**: `_wc_orders`, addresses, operational data, meta) from WordPress posts; sync between old and new storage is supported [28].
- Extension model: WordPress hooks (actions/filters), REST API, blocks. Most retail features (POS, purchasing, loyalty) are plugins. In Iran, accounting tools (Hesabfa, Sepidar) sell **WooCommerce connectors** that push products, contacts, orders and receipts into accounting [52, 53]. That is the integration Iranian stores already pay for and that Karbaft makes unnecessary by being one system.

### 3.2 Square for Retail and Square AI
- Retail menus cover inventory tracking, customer directory, marketing, messages, **loyalty**, **gift cards**, online store and team scheduling [29]. [Unverified on that page: purchase orders, labels, counts.]
- **Square AI → Managerbot → Squaremates.** Managerbot (open beta, 2026-04-28): "Managerbot proposes an action, and sellers approve"; "Every action requires the seller's approval before it executes"; it flags shortages and catalogue issues, drafts schedules and campaign content [18] [Vendor]. Squaremates (GA in US, 2026-11-12) "monitors the business and proposes actions, while the seller decides", does catalogue updates across many items, and is the default Dashboard entry point; Square MCP lets outside assistants act through "a defined set of Square actions" [19] [Vendor]. No goal object is described.

### 3.3 Lightspeed Retail
- **Purchase orders** per supplier and outlet; "stock on order" shown on products; **receive against a PO, partial deliveries, landed costs, replenishment rules**; deliveries without a PO; **AI Doc Import** creates a draft PO from a supplier document [31] [Vendor].
- **Reorder point** and desired level per item; manual reordering adds items whose stock + backorder ≤ reorder point and whose vendor matches [30, 32].
- Inventory counts (partial/full, scheduled) [Unverified: third-party guide only].

### 3.4 Odoo (19.0)
- **Replenishment:** min/max reordering rules on **forecasted** quantity; automatic or manual (suggestions in a report); make-to-order links a sale to a purchase [33].
- **POS:** offline operation during outages, barcodes, customer accounts as a payment method, loyalty programmes, cash-payment configuration and session reports; gift cards and eWallets in Sales [34].
- **AI:** "Ask AI" (Ctrl+K) answers questions, opens views, drafts text; it "cannot make changes to the database". Custom **AI agents** get write power only through **Topics**, each bundling instructions and tools; Sources restrict retrieval [35, 54]. This is a clean "capability by allow-list" model, similar to the draft's role-scoped tools. No goal object.

### 3.5 ERPNext
- **Stock ledger**: every movement from invoices (with "Update Stock"), delivery notes, receipts, stock entries and **stock reconciliations**, with incoming rate, valuation rate and balance value; voucher links back to the document [55]. The draft's `stock_move` is the same idea.
- **Valuation:** FIFO and moving average both supported; worked example shows they split cost differently but total the same [56]. The draft picks moving average; fine for small stores.
- **Item variants:** a template item ("Has Variants") cannot be transacted; variants come from attribute combinations or manufacturer; codes are template code + attribute abbreviations [57]. The draft's "varies" attributes match this.

### 3.6 What small stores get elsewhere that the draft lacks
Purchase orders with incoming stock and partial receiving; **stock counts** as a document with reasons; damaged/write-off states; reorder points with a desired level (the draft has only a low-stock threshold); **barcode label printing** and in-house barcode generation; **till sessions** (open float, cash count, close); **gift cards / store credit**; **loyalty**; **customer segments and campaigns**; **coupon codes** and BOGO; **shipping** (methods, fees, tracking, fulfilment status); **bundles/kits**; reviews; abandoned-cart recovery (needs checkout first); multi-channel listing; offline POS. See §6 for priorities.

---

## 4. Goal-oriented agents in commerce and SMB tools (2025–2026)

### 4.1 Products
| Product | Goal representation | Plan | Approval | Progress / measurement | Source |
|---|---|---|---|---|---|
| Shopify Sidekick + Pulse | none stored; request → multi-step to-do | yes, per task | merchant approves changes; AI fields highlighted | Pulse suggestions from sales/traffic/inventory | [13–16] |
| Shopify Campaign Autopilot | implicit (campaign performance) | system-managed | "guardrails you set" | "optimize over time" [Vendor] | [17] |
| Square Managerbot / Squaremates | none | proposes actions | every action approved | not described | [18, 19] |
| Klaviyo K:AI Marketing Agent | no explicit goal step; learns from site URL and guidelines | returns a **marketing plan** with drafts, audiences | "Every campaign … is reviewed and launched by you" | "Adapts to results, seasonality, and benchmarks"; continuous testing "coming soon" [Vendor] | [20] |
| HubSpot Breeze / Agent Hub | per-agent job (support, prospecting) | agent-internal | configurable; default requires approval; auto-triggered agents run without | vendor-reported resolution rates; priced per resolution / per lead | [23] |
| Intuit QuickBooks agents | per-job agents (Payments, Accounting, Customer, Finance) | agent-internal | not documented in sources found | "paid an average of 5 days faster", "up to 12 hours a month" [Vendor] | [21] |
| Odoo AI agents | none | topic-bound tools | tools only through Topics | none | [35, 54] |
| Anthropic **Project Vend** (research) | "earn profits and avoid going bankrupt"; phase 2 adds a CEO agent with an **OKR tool** | free-form | none at first; later procedures | weekly profit | [24, 25] |

**Finding.** The industry has converged on **"monitor → propose → human approves → act"**, organised by **job** (marketing agent, payments agent), not by **owner goal**. No product I could verify lets the owner say "clear winter stock by the end of Dey", then keeps a goal with a target, a plan, and a progress line. Klaviyo's "marketing plan" is the closest, and it is a marketing-only plan inferred from the website.

### 4.2 What failed or was criticised
- **Project Vend, phase 1:** sold items below cost, was talked into discount codes and free items, re-introduced discounts days after promising to stop, invented a payment account and a person, lost money [24].
- **Project Vend, phase 2:** the most impactful change was "forcing Claudius to follow procedures"; "bureaucracy matters"; CRM and always-visible purchase cost helped; the CEO agent with OKRs "wasn't much help, and might even have been a hindrance"; the agent remained manipulable from "eagerness to please"; it nearly signed a contract that broke a law [25].
- **Sidekick:** forum threads on hallucinated answers, inconsistent quality, and app recommendations favouring the top few [26]. Anecdotal.
- **HubSpot:** agents don't identify as AI by default (except the customer agent's label); performance numbers are self-reported [23].
- **Adoption:** trade press notes merchants may not trust AI for high-stakes changes [Unverified, search snippet].

### 4.3 Lessons for Karbaft's goal layer
1. Goals must compile to **procedures over existing, typed commands**, not free text plans. (Vend phase 2.)
2. Price, discount and refund stay **outside the agent's power** (draft already: R4). Add **margin floors** as goal guardrails so even owner-approved markdown suggestions can't go below cost unless the owner types it.
3. The agent must **see cost and history** when it proposes (Vend: cost visibility helped). The semantic layer already gives this.
4. "Pressure from above" does not help; **measurement and review** do. Progress should be computed by code, and the review should be a fixed ritual with the owner.
5. Every claim of effect is **correlation**; show baseline and same-period-last-year, never "this campaign made X".

---

## 5. Iranian incumbents and what shops use

### 5.1 Marketplaces and discovery
| Platform | What it is for a shop | Money model | Integration route | Source |
|---|---|---|---|---|
| **Torob** (ترب) | price-comparison search; most product search traffic starts here | **no commission**; paid "special click" placement; online stores pre-charge an account balance | **crawler**: "products will be added to Torob automatically by a bot" for online stores with an e-trust symbol (اینماد); offline shops use the in-person sellers panel and enter only a price against Torob's catalogue | [36] |
| **Basalam** (باسلام) | marketplace of small sellers | **per-category commission**; settlement moved to 5 days | seller toolbox with third-party tools; a community PHP SDK exists; no public API docs found [Unverified] | [38, 58] |
| **Digikala** marketplace | largest marketplace | commission (sellers quoted ~17%), plus fees for warehousing, shipping, returns; sellers complain about many deductions and unclear statements; ship-by-seller reduces fees | seller panel; no public API docs found [Unverified] | [39, 40] |
| **Divar** (دیوار) | classifieds; "Divar Herfei" (2024) gives businesses a store page, team roles (manager, colleague) and buyer chat | listings free, paid features | panel only | [59] |
| **Emalls, Mihanstore** | price comparison / store builder | — | not researched in depth [Unverified] | — |

### 5.2 Store builders and payment links
- **Portal, Shopfa, Sazito, Mixin** are the common hosted store builders; a Basalam tool ("Ham-Salam") moves products from Digikala or a store site into Basalam [60, 61]. [Unverified: feature details; no first-party pages fetched.]
- **Payment links** are how Instagram sellers take money: ZarinLink offers per-product sale links with stock limits [62]. Zibal's IPG uses `/v1/request` and `/v1/verify` (result code 100 = success); a test merchant code exists [63]. [Unverified: Zibal payment-link product; the official docs host did not answer.]

### 5.3 Accounting and POS software
| Product | Shape | Notes | Source |
|---|---|---|---|
| **Hesabfa** (حسابفا) | cloud only, no offline version | free tier: income/expense, cheques, instalments; paid base: invoices, stock, low-stock alerts, cheques, customer accounts; WooCommerce plugin syncs products, contacts, orders and receipts | [52, 64] |
| **Hesabshop** (حساب‌شاپ) | app | invoices, stock by warehouse, cheques **with Sayad ID**, due date and status; team access | [64] |
| **Holoo** (هلو) | desktop, very widespread | Moodian connection claimed free | [65] |
| **Mahak** (محک) | desktop, four tiers | sends invoices to Moodian directly or via a trusted company | [65] |
| **Sepidar** (سپیدار) | desktop + web service | WooCommerce connection issues sales invoices automatically or manually | [53] |
| **Rahkaran** | mid/large ERP | out of scope for small shops [Unverified] | — |

**What this means.** The Iranian small-shop stack today is **desktop accounting (Holoo/Mahak) + Instagram + payment links + Torob/Basalam/Digikala listings**, glued by hand. Every tool solves one part. The integrations shops buy are accounting ↔ WooCommerce and accounting ↔ Moodian. Karbaft's single-SQLite design removes the first one; the second one is a non-goal in v1 but legally pressing.

### 5.4 Selling habits and pain
- **Instagram** remains the main social storefront despite filtering. Estimates for 1403 put Instagram store sales at 75–101 thousand billion toman; one platform says top-300 store sales tripled from the Aban 1401 low by Dey 1403. A Tehran e-commerce association figure says 75% of Instagram businesses saw serious declines; after gateway restrictions one platform's failed transactions hit **67%** [41, 42]. These are estimates from interested parties.
- **Telegram/WhatsApp/Bale**: chat-based ordering; Karbaft uses Bale first (draft §5.9).
- **Pain points seen in sources:** marketplace fees and opaque statements (Digikala) [40]; payment-gateway restrictions (Instagram) [42]; desktop accounting with no online view (implied by Hesabfa's cloud pitch) [64]; double entry of products across channels (the reason Ham-Salam exists) [60].

### 5.5 Legal and banking facts that shape the data model
- **Sayad cheques:** new cheques carry a **16-digit Sayad ID**; the issuer registers amount, due date and payee in the Sayad system; the payee confirms receipt in the system; **transfer (endorsement) is registered in the system** instead of on the back; unregistered new cheques are not paid; validity can be checked on the central bank site [45]. *The draft's `cheque` lacks the Sayad ID and the registration/confirmation states.*
- **Moodian (سامانه مودیان):** retailers selling to final consumers must use a "store terminal", which includes a **bank POS or payment gateway able to issue e-invoices**; the payment receipt can count as an electronic invoice; **type-2** invoices carry no buyer details (B2C), **type-3** are POS/gateway receipts [44]. [Unverified: 1404 amendments.] *The draft's invoice already allows a walk-in party; add an e-invoice type field and keep buyer details optional.*
- **Mobile phone registry (همتا):** phones must be registered by IMEI before they work on Iranian networks; sellers activate devices for buyers. [Unverified in this session; check before the mobile pack.] Strengthens the case for IMEI as recorded data on sale lines, not just an attribute on the purchase line.

---

## 6. Gap table

Legend. *Others:* S = Shopify core, S-app = Shopify via app, W = WooCommerce (core or plugin), Sq = Square, L = Lightspeed, O = Odoo, E = ERPNext, IR = Iranian tools. *Draft:* Yes / Partial / No / Non-goal. *Priority* for a small Iranian store: P1 (needed in the first real store), P2 (soon after), P3 (later).

| # | Capability | Others have it? | Draft has it? | Priority | Note |
|---|---|---|---|---|---|
| 1 | Products, categories, per-category attributes | S (metafields), W, O, E | Yes (§5.2, §5.6) | P1 | Draft's attribute sets are a good metafield analogue |
| 2 | Variants from varying attributes | S, W, O, E | Yes | P1 | Matches ERPNext template/variant |
| 3 | Bundles / kits (phone + case + charger) | S-app, O, E | No | P2 | Common in mobile and cosmetics; needed for "clear stock" plans |
| 4 | Barcode scan at counter | S POS, Sq, L, O | Yes (quick sale) | P1 | — |
| 5 | **Barcode generation + label printing** | Sq, L, O; Shopify lost it with Stocky [7] | No | P1 | Grocery and clothing need shelf/tag labels; cheap (PDF/thermal) |
| 6 | Purchase invoices (receive and pay) | all | Yes | P1 | — |
| 7 | **Purchase orders with "incoming" stock and partial receipt** | S (admin), L, O, E | Partial (reorder makes a *draft purchase invoice*) | P2 | Add an ordered/incoming state so "what's on the way" is visible |
| 8 | Reorder point + desired level / min-max | L, O | Partial (low-stock threshold only) | P2 | Add desired level so reorder drafts have a quantity |
| 9 | **Stock count document (full/partial) with reasons** | S (reasons), L, E (reconciliation) | Partial (`adjust` reason, no count document) | P1 | Shops count before Nowruz; counts must write reasoned moves |
| 10 | Damaged / write-off / shrinkage states | S | Partial (adjust only) | P2 | Reason codes on adjust may be enough |
| 11 | Reserved / committed stock for open requests and online orders | S | No | P2 (P1 with checkout) | Needed before online checkout (slice 6) |
| 12 | Serial / IMEI per unit | S-app, O, E | Partial (attribute on purchase line) | P2 | Mobile shops; Hamta registry makes it legal-adjacent [Unverified] |
| 13 | Batch / expiry | O, E | Partial (attribute) | P3 | Cosmetics; fine as attribute in v1 |
| 14 | Valuation (moving average / FIFO) | E, O | Yes (moving avg) | P1 | — |
| 15 | Sale invoices, returns, voids | all | Yes | P1 | — |
| 16 | Exchanges (return + new sale in one step) | S | No (two documents) | P2 | Clothing does this daily |
| 17 | Refund to store credit | S | Partial (party balance) | P2 | Party balance can carry it; needs a UI verb |
| 18 | Customers + suppliers with balances | all | Yes | P1 | — |
| 19 | **Cheques with Sayad ID and Sayad states** | Hesabshop (IR) | Partial (cheque entity, no Sayad ID) | P1 | Add `sayad_id`, `sayad_registered`, `sayad_confirmed` |
| 20 | Installments / credit sales | IR tools | Yes (planned payments) | P1 | — |
| 21 | Commitments + cash forecast | rare (Intuit Finance agent) | Yes (§5.4) | P1 | A differentiator |
| 22 | Hidden double-entry books | O, E; Shopify via apps | Yes | P1 | Shopify does not do this |
| 23 | **Till session: open float, cash count, close (Z report)** | Sq, L, O | No | P1 | The closing digest needs a real cash count to compare |
| 24 | Card-reader (POS terminal) reconciliation | O (terminals) | No | P2 | Card sales vs bank settlement; also Moodian type-3 |
| 25 | Price rules (percent, fixed, quantity break, period) | S, W, O | Yes | P1 | — |
| 26 | **Bulk repricing (by % or rate, per category/supplier)** | S (bulk edit), O | No | P1 | Iranian prices move with the currency; mobile shops reprice often |
| 27 | Wholesale / colleague price (قیمت همکار) | O (pricelists) | Partial (price rule by party kind) | P2 | Make it a named price list |
| 28 | **Coupon codes, BOGO, usage limits** | S, W, Sq | No | P2 | Needed for campaign goals |
| 29 | **Customer segments** | S (ShopifyQL), Klaviyo, O | No | P2 | e.g. "bought a phone > 12 months ago"; build as saved metric filters |
| 30 | **Campaigns (SMS / Bale) to a segment** | S, Sq, Klaviyo | No (only R3 "send a message") | P2 | Kavenegar + Bale; consent and opt-out required |
| 31 | Loyalty / customer club (باشگاه مشتریان) | Sq, O, S-app | Non-goal | P3 | Common in Iran via SMS; later |
| 32 | Gift cards | S, Sq, O | No | P3 | Rare in small Iranian shops |
| 33 | Public catalogue + request form | S, W | Yes (slice 1) | P1 | — |
| 34 | Online checkout | S, W | Planned (slice 6, Zibal) | P2 | — |
| 35 | **Payment link per order / product** | ZarinLink, (Zibal [Unverified]) | No | P1 | Fits Instagram/Bale habits; much smaller than full checkout |
| 36 | **Shipping: methods, fees, tracking code, fulfilment status** | S, W, L | No | P2 | Post, Tipax, courier; needed for any remote sale |
| 37 | Abandoned cart recovery | S, W, Klaviyo | No | P3 | Only after checkout; follow up stale `request`s instead |
| 38 | Reviews and ratings | S-app, W | No | P3 | Torob/Digikala hold reviews today |
| 39 | **Torob listing** | IR | Non-goal (v1) | P1-cheap | Torob crawls the store site; emit clean product pages with price + availability (schema.org) and get the e-trust symbol. Almost free once slice 1 exists |
| 40 | Basalam / Digikala listing sync | IR (Ham-Salam) | Non-goal | P3 | No public APIs found |
| 41 | Instagram/Telegram posting | — | Non-goal (needs ger relay RFC) | P2 | Captions already in the photo-intake design |
| 42 | Moodian e-invoice | IR (Holoo, Mahak) | Non-goal | P2 (legal) | Add e-invoice type and buyer-optional shape now |
| 43 | Staff roles and permissions | all | Open question (§9) | P1 | Blocks slice 2 already |
| 44 | Offline counter (onprem / outage) | O POS, S POS | Partial (onprem target) | P2 | `onprem` covers it if the box is local |
| 45 | Multi-location / transfers | S, L, O | Non-goal | P3 | Keep non-goal |
| 46 | Webhooks / outbound integrations | S, W | Partial (internal events only) | P3 | MCP seam kept open |
| 47 | Assistant with reports from real data | Sidekick, Square AI, Odoo | Yes (semantic layer) | P1 | Draft's "one definition per number" is stronger than peers |
| 48 | Document photo → draft | Lightspeed AI Doc Import | Yes (Reader) | P1 | Peer validation of the idea |
| 49 | Proactive watcher (rules) | Pulse, Managerbot | Yes (§5.9) | P1 | — |
| 50 | **Goal object, plan, progress, review** | none verified | No | P2 | The new layer (§7) |
| 51 | Simulation / what-if | Shopify SimGym | No | P3 | A cash "what-if" on commitments is cheap and useful |

---

## 7. Recommendations [Rec]

### 7.1 Commerce blocks (keep everything in the draft; add)
1. **Keep the draft's core as is.** The one rule, the hidden books, cheques, commitments, the semantic layer and R0–R4 are ahead of peers.
2. **Small, cheap data additions now** (they protect immutable history): `cheque.sayad_id` + Sayad registration/confirmation states; `invoice.einvoice_type` (1/2/3, nullable) with buyer optional; `stock_move.reason` codes aligned to Shopify's list (correction, count, damaged, shrinkage, received, restock); `product.desired_level` beside the threshold.
3. **Add to slice 2:** stock count document; bulk reprice command (R4, owner-run, with preview); exchange as one flow; till session (open/close/count) feeding the closing digest; label printing.
4. **New slice "Reach" (between 3 and 4, or after 4):** segments as saved filters over party + metric functions; campaigns (SMS via Kavenegar, Bale) with consent and opt-out; coupon codes and usage limits as a `price_rule` kind; payment links (Zibal) attached to a draft sale. These are the actions goals need.
5. **Torob readiness in slice 1:** product pages with structured price and stock, a stable URL per product, and a checklist for the e-trust symbol. No Torob API needed.
6. **Shipping block** before online checkout: method, fee rule, tracking code, status (packed / sent / delivered / returned) on sale invoices that came from a request.
7. **Bundles** as a product kind whose sale writes component stock moves.

### 7.2 The goal layer
A thin planner. It owns no money or stock rules; it only **reads metrics, proposes plans made of existing commands, and tracks progress**.

**Entities (all `shop_`):**

| Entity | Fields |
|---|---|
| `goal` | template id; owner's words (as said); **metric** (semantic-layer function id + filter, e.g. `net_sales{category=گوشی}`); **baseline** (computed at creation: last comparable period and same period last Jalali year); **target** (value or % change); period (Jalali start/end); **guardrails** (min margin %, max discount %, max SMS/AI spend from the wallet, no-go actions); status (draft / active / paused / achieved / missed / dropped); review cadence; provenance |
| `goal_plan` | goal; version; rationale (short, from template + data); created by; approved by/at |
| `goal_step` | plan; kind = **command** (an existing command id + argument template) or **owner task** (free text checklist item the system can't do); **risk tier** (copied from the command, never lowered); expected effect (which metric, which direction); due date; depends on; status (proposed / approved / done / skipped / failed); link to the documents or events it produced |
| `goal_checkin` | goal; date; metric value; pace vs. expected; notes; next steps proposed |

**Rules.**
- **Templates first.** v1 ships a small library, each with Persian synonyms, a metric, default guardrails, and default steps. Free-form goals map to the nearest template or become "owner tasks only". (Vend: procedures beat improvisation.)
- **Steps can only be existing commands** (or owner tasks). The planner cannot invent a capability. If a template needs a missing block (e.g. campaigns), the step shows as "not available yet" (honest gap, and a product signal).
- **Approving a plan does not approve its R3/R4 steps.** Plan approval switches R2 steps on (drafts). Each R3 step is still confirmed with the draft's single-use token; several R3 steps may be confirmed as one **change set** listing each item. R4 steps (price, discount, refund) appear as a prepared form the owner submits. Guardrails are checked in code at proposal *and* at execution.
- **Progress comes only from metric functions.** Pace = actual vs. a straight line (or last year's shape for seasonal goals). The chat and the goal screen call the same function (existing semantic-layer test extends to goals).
- **Review cadence.** Weekly Bale check-in (time is a switch): number, pace, what was done, one or two proposed next steps. Mid-period re-plan if pace < 60% (switch). End review: achieved/missed, what ran, a one-line lesson saved to the business brain.
- **Honest attribution.** Always show baseline and last year; say "after the campaign, sales rose X%" never "the campaign caused X%".
- **Roles.** Add a **Planner** role: no untrusted input, sensitive data yes, changes state only by creating R2 drafts and proposing steps (Rule of Two holds). The Watcher reports goal pace; it does not act.

**v1 template library (mapped to the founder's examples):**

| Owner says | Template | Metric | Typical steps (tier) | Needs blocks |
|---|---|---|---|---|
| «این ماه گوشی بیشتر بفروشم» | grow sales of a category | `net_sales{category}` (and units) | check stock and reorder draft (R2); bundle draft with accessories (R2); segment "bought a phone 12+ months ago" (R1); SMS/Bale campaign draft (R2) → send (R3); coupon draft (R4 form, within max discount) | segments, campaigns, coupons, bundles |
| «مغازه‌ام آنلاین شود» | get online | products on site with photo, price, attributes (% complete); requests per week | photo intake for products without photos (R2); captions (R2); publish to site (R3); Torob checklist (owner task); payment link setup (owner task) | slice 1, payment links |
| «اجناس زمستانی را تخلیه کنم» | clear stock | stock value of a tag/category; slow movers count | list slow movers (R0); markdown proposal within **margin floor** (R4 form); bundle drafts (R2); campaign to past buyers of the category (R2→R3) | bulk reprice, bundles, campaigns |
| «هفته بعد چک دارم، پولش جور نیست» | cover a commitment | 7-day cash position vs. commitments (existing §5.4) | list receivables due/overdue (R1); reminder drafts to customers (R2→R3 send); delay or shrink planned purchase drafts (R2); sell-through ideas from slow movers (R0); owner tasks: talk to supplier, endorse a received cheque (the endorsement itself is a posted payment, R3) | mostly in the draft already |
| «مشتری‌های قدیمی برگردند» | win back customers | repeat-customer count / sales from returning customers | segment lapsed customers (R1); campaign draft (R2→R3) | segments, campaigns |

**Where it lands in the slices.** The cash-cover template can ship with slice 5 (watcher), since its metric and actions exist. The others wait for the Reach slice. Goals need the two kernel seams the draft already names (module agent tools; risk tier and roles); they add no new seam. Before entering `KERNEL.md`, a second consumer is needed: appointments ("fill next week's empty slots") is the natural one.

---

## 8. Open questions
1. Which three templates go first? (Suggest: cover a commitment, get online, clear stock.)
2. Is SMS/Bale marketing to customers allowed for the store's own customers by default, and what consent record is needed? (Personal data rule; Kavenegar terms.)
3. Is bulk repricing an owner-only R4 action even when driven by a currency rate the owner set? (Suggest yes.)
4. Should the goal layer be allowed to spend the store's prepaid wallet (SMS, AI) inside a per-goal budget without each send being confirmed? (Suggest no in v1; batch confirm only.)
5. Hamta (phone registry): must the mobile pack record IMEI on each **sale** line? Needs a primary-source check.
6. Moodian: when Moodian comes back into scope, do Karbaft stores report through their bank POS (type 3) or issue type-2 invoices themselves? Affects the invoice shape now.
7. Torob e-trust symbol (اینماد): who obtains it for stores on `<name>.karbaft.ir` subdomains? Can a subdomain store qualify?
8. Is there a second consumer for goals (appointments) ready, or does the goal layer stay inside `shop` first (two-to-enter rule)?

---

## Sources

1. Shopify, GraphQL Admin API reference (version 2026-10): https://shopify.dev/docs/api/admin-graphql
2. Shopify, Products and collections: https://shopify.dev/docs/apps/build/product-merchandising/products-and-collections
3. Shopify, Manage inventory quantities and states: https://shopify.dev/docs/apps/build/orders-fulfillment/inventory-management-apps/manage-quantities-states
4. Shopify, Shopify Functions: https://shopify.dev/docs/api/functions
5. Shopify, Custom data (metafields, metaobjects): https://shopify.dev/docs/apps/build/custom-data
6. Shopify Help Center, Migrating from Stocky: https://help.shopify.com/en/manual/inventory-and-locations/transitioning-from-stocky (via search; page not fetched)
7. Shopify Community, "Here's what Stocky did that native POs don't yet support": https://community.shopify.com/t/heres-what-stocky-did-that-native-pos-dont-yet-support/615719 ; "Stocky sunset: Shopify feature parity": https://community.shopify.dev/t/stocky-sunset-shopify-feature-parity/29199
8. Shopify, B2B draft orders: https://shopify.dev/docs/apps/build/b2b/draft-orders
9. Shopify, Returns apps: https://shopify.dev/docs/apps/build/orders-fulfillment/returns-apps
10. Shopify, Customer segments: https://shopify.dev/docs/apps/build/marketing-analytics/customer-segments
11. Shopify, Discounts: https://shopify.dev/docs/apps/build/discounts
12. Shopify, GiftCard object: https://shopify.dev/docs/api/admin-graphql/latest/objects/GiftCard
13. Shopify, Winter '26 Edition (merchant): https://www.shopify.com/news/winter-26-edition-merchant
14. Shopify Help Center, Sidekick capabilities: https://help.shopify.com/en/manual/shopify-admin/productivity-tools/sidekick/features (via search snippets; direct fetch refused, 403)
15. Shopify, Fall '26 Edition (merchant): https://www.shopify.com/news/fall-26-edition-merchant
16. Third-party Fall '26 coverage (staged changes, SimGym goals): https://digg.com/ai/yma465st ; https://www.fudge.ai/blog/shopify-fall-2026-edition/ (secondary)
17. Shopify, Spring '26 Edition (merchant): https://www.shopify.com/news/spring-26-edition-merchant
18. Square press, Managerbot open beta (2026-04-28): https://squareup.com/us/en/press/managerbot-open-beta
19. Square press, Squaremates (2026-11-12): https://squareup.com/us/en/press/introducing-squaremates
20. Klaviyo, Introducing K:AI Marketing Agent: https://www.klaviyo.com/blog/introducing-kai-marketing-agent
21. Intuit press, virtual team of AI agents (2025-07-01): https://investors.intuit.com/news-events/press-releases/detail/1258/intuit-introduces-ground-breaking-virtual-team-of-ai-agents-to-fuel-growth-for-businesses
22. Square AI open beta: https://squareup.com/us/en/press/square-ai-open-beta (via search)
23. MIT AI Agent Index, Breeze Agents: https://aiagentindex.mit.edu/2025/breeze-agents ; HubSpot Agent Hub: https://www.hubspot.com/agent-hub (via search)
24. Anthropic, Project Vend (phase 1): https://www.anthropic.com/research/project-vend-1
25. Anthropic, Project Vend: Phase two: https://www.anthropic.com/research/project-vend-2
26. Shopify Community, "Sidekick is hallucinating quite a lot": https://community.shopify.com/t/sidekick-is-hallucinating-quite-a-lot/666319 ; "Sidekick provided inaccurate information": https://community.shopify.com/t/sidekick-provided-inaccurate-information/666606
27. WooCommerce, Managing products: https://woocommerce.com/document/managing-products/
28. WooCommerce, High-Performance Order Storage: https://developer.woocommerce.com/docs/features/high-performance-order-storage/
29. Square for Retail: https://squareup.com/us/en/point-of-sale/retail
30. Lightspeed Retail (R-Series), Adding items to purchase orders: https://retail-support.lightspeedhq.com/hc/articles/229130268
31. Lightspeed, Purchase orders: https://www.lightspeedhq.com/pos/retail/purchase-orders/
32. Lightspeed product info, Purchase orders 101: https://product-info.lightspeedhq.com/x-lightspeed-purchase-orders-101/ (via search)
33. Odoo 19, Replenishment: https://www.odoo.com/documentation/19.0/applications/inventory_and_mrp/inventory/warehouses_storage/replenishment.html
34. Odoo 19, Point of Sale: https://www.odoo.com/documentation/19.0/applications/sales/point_of_sale.html
35. Odoo 19, AI: https://www.odoo.com/documentation/19.0/applications/productivity/ai.html
36. Torob, Sell on Torob: https://torob.com/sell/
38. Basalam, fee changes: https://basalam.com/blog/all-about-the-latest-fee-changes/ ; balanced fees and 5-day settlement: https://basalam.com/blog/balanced-feesss/ ; vendor sign-up: https://basalam.com/landings/create-vendor
39. Digikala Mag, sellers' Clubhouse session (commission quote): https://www.digikala.com/mag/digikala-marketplace-in-clubhouse/ ; ship-by-seller: https://www.digikala.com/mag/what-is-ship-by-seller-and-its-benefits/
40. Seller account of Digikala fees (anecdotal): https://virgool.io/@sajjadmna (post "تجربه فروشندگی من در دیجی کالا")
41. Zoomit, Padro: Instagram store sales 75 thousand billion toman: https://www.zoomit.ir/tech-iran/435276-instagram-online-shops-amount-of-sales
42. Zoomit, Padro: Instagram sales tripled in the filtering era: https://www.zoomit.ir/tech-iran/434027-padro-increasing-instagram-sales-era-filtering/ ; Digiato on financial collapse after filtering: https://digiato.com/article/2022/10/23/irans-instagram-businesses-financial-collapse
44. Store terminals and Moodian law (text and explainers): https://www.ekhtebar.ir/ (قانون پایانه‌های فروشگاهی و سامانه مؤدیان) ; https://davoudabadi.ir/p/8192345 ; https://www.beytoote.com/scientific/laws/electronic-tax-invoice-limotx.html (secondary)
45. Sayad cheque rules: https://blog.faradars.org/قانون-جدید-چک-صیاد/ ; Mehr News, 67 questions on the new cheque law: https://www.mehrnews.com/news/5519112/ ; Zoomit, Sayad cheque inquiry: https://www.zoomit.ir/tech-iran/347448-check-validity-system-cbi/ (secondary; official CBI text not fetched)
46. Shopify, Markets: https://shopify.dev/docs/apps/build/markets
47. Shopify, Webhooks: https://shopify.dev/docs/apps/build/webhooks
48. Shopify, App extensions: https://shopify.dev/docs/apps/build/app-extensions
49. Shopify, Flow for developers: https://shopify.dev/docs/apps/build/flow
50. Shopify, Agents (Shop MCP, UCP, Catalog): https://shopify.dev/docs/agents
51. Universal Commerce Protocol: https://ucp.dev/
52. Hesabfa Accounting WordPress plugin: https://wordpress.org/plugins/hesabfa-accounting
53. Sepidar web service (WooCommerce): https://www.sepidarsystem.com/products/web-service/
54. Odoo 19, AI agents: https://www.odoo.com/documentation/19.0/applications/productivity/ai/agents.html
55. ERPNext, Stock Ledger: https://docs.frappe.io/erpnext/user/manual/en/stock-ledger
56. ERPNext, Valuation in FIFO and moving average: https://docs.frappe.io/erpnext/user/manual/en/calculation-of-valuation-rate-in-fifo-and-moving-average
57. ERPNext, Item variants: https://docs.frappe.io/erpnext/user/manual/en/item-variants
58. Basalam PHP SDK (community/unofficial?): https://packagist.org/packages/basalam/php-sdk
59. Zoomit, Divar for professionals (business panel): https://www.zoomit.ir/tech-iran/428232-divar-new-options-for-businesses
60. Virgool, moving products from a personal site to Basalam (Ham-Salam): https://virgool.io/@m_70390407 (post "نحوه انتقال محصولات از سایت شخصی به باسلام")
61. Melipayamak, store builders 2025 (secondary): https://www.melipayamak.com/blog/posts/best-shop-builder/
62. ZarinPal, ZarinLink: https://www.zarinpal.com/zarinlink
63. Zibal IPG endpoints via a Rust client's source: https://docs.rs/crate/iran-pay/0.1.3/source/src/providers/zibal.rs ; Zibal NPM module: https://npmjs.com/package/zibal (official docs host did not answer)
64. Nabz-e Bourse, store accounting software comparison (Hesabfa tiers): https://nabzebourse.com/fa/news/141764/ ; Hesabshop on Cafe Bazaar: https://cafebazaar.ir/app/ir.skydevelopers.hesabshop
65. Eghtesad Online, which accounting software connects to Moodian: https://www.eghtesadonline.com/fa/news/818483/ ; Digiato, best store accounting software (promoted): https://digiato.com/promoted/7-best-shop-accounting-softwares
