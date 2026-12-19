# Payment, receipt and invoice options (Iran lane first, then the foreign lane)

**Status.** Research draft (consultancy only). Nothing here is decided, built or activated. The founder chooses the route (FD-37). Prices and legal texts are the founder's.
**Date.** 2026-12-18 (27 Azar 1405). Code read from `dev-latest` (read-only). GitHub was not used, so issues #175, #197, #319, #517 and PR #543 are cited only as other repo documents describe them. The ZarinPal code was read from local commit `69b16d1` (branch `origin/worktree-agent-aef665aa411725929`).
**Labels.** **[official]**: from the provider's or authority's own page. **[secondary]**: from news, blogs or consultants, so check before relying on it. **[code]**: read in the repo. **[inference]**: my reading, not stated by a source. **[unknown]**: not found.
**Related.** `2026-12-10-catalog-zibal-readiness.fa.md` (Zibal and eNamad checklist; not repeated here), `2026-12-18-first-commercial-loop-readiness.md` (blockers), ADR 0003 (money), ADR 0011 (immutable documents), ADR 0029 (foreign lane).

---

## 1. Summary

1. **Taking money online is built for one provider per site.** Zibal is built and tested against a stub. ZarinPal is written but not merged (PR #543), and a site config may set `[zibal]` or `[zarinpal]`, never both **[code]**. What is missing is live merchant credentials, the published terms and refund pages, and (for plan checkout) visitor SMS sign-in (#319).
2. **What the buyer gets today is a payment receipt, not a tax invoice.** The receipt page (`themes/default/receipt.html`) shows the plan, a receipt number, the amount, Jalali dates and the bank reference. It has no seller identity, no economic or national ID, no buyer details, no VAT line and no tax ID **[code]**. A Moadian queue exists (`einvoice_pending`, `plan_purchase.einvoice_ref`) but no adapter **[code]**.
3. **The Moadian obligation depends on Karbaft's legal form. This is the biggest open fact.** For 1405, an individual (sole trader) with annual sales under 120 billion rial is exempt from issuing type 1 and type 2 e-invoices. **Legal persons (companies) are excluded from that exemption** (circular 200/1405/11, 13 Ordibehesht 1405) **[secondary]**. Until the end of 1405, a receipt from a card reader or payment gateway linked to the seller's tax file counts as an e-invoice (type 3), if all sales carry one VAT rate **[secondary]**.
4. **The VAT rate for 1405 is 10%.** The budget bill proposed 12%, which was not kept in the final law **[secondary, consistent across sources]**. Whether Karbaft must charge it, and whether the `pack.json` prices include it, is open (#175).
5. **A card transfer is legal, but it leaves the weakest record.** No gateway receipt means no type-3 e-invoice. The money is still taxable income. In code, only a **wallet** credit can be recorded by hand (audited CLI). A **plan purchase** paid by card cannot be marked paid, so it gets no receipt number and no entitlement **[code]**.
6. **The foreign lane has no payment code at all.** Every amount in the engine is `amount_rial` (ADR 0003 plans a currency, but there is no `Money` type yet). US-linked processors (Stripe, PayPal) bar persons resident in or citizens of Iran **[official, Stripe]**. Who invoices a Dubai client, and from which entity, is a legal-structure question this document does not answer.

---

## 2. What the code does today

| Area | What happens | Where |
|---|---|---|
| Provider seam | `PaymentProvider` has `request`, `verify` and `inquire`. A site holds **at most one** payment provider, and a payment stays bound to the provider that issued its track id. | `crates/core/src/capability/payments.rs` |
| Zibal | `POST /v1/request` (amount in rial, `orderId` = our reference), payer goes to `/start/{trackId}`, then `POST /v1/verify` (100 = ok, 201 = already verified, confirmed by inquiry) and `/v1/inquiry`. The merchant id is redacted from logs and errors. The sandbox merchant is `zibal`. | `crates/providers/zibal/src/lib.rs` |
| ZarinPal (PR #543, unmerged) | API v4 with `currency: "IRR"`. Verify needs the amount, so the adapter keeps `authority → (amount, reference)` and recovers it after a restart from `unVerified.json`. The callback reads `Authority` as well as `trackId`. Setting both `[zibal]` and `[zarinpal]` is a startup error. | commit `69b16d1`: `crates/providers/zarinpal/src/lib.rs`, `crates/server/src/app.rs`, `crates/server/src/pay.rs` |
| Two purposes | **Top-up**: a site owner adds credit to the site's prepaid wallet (FD-20) through `POST /v1/wallet/topup`, then returns to `/admin/wallet`. **Purchase**: an end user buys a plan through `POST /plans/{slug}/buy`, then lands on `/plans/receipt/{id}`. Both use one `payment_intent` table (`purpose`). | `crates/server/src/pay.rs`, `crates/server/src/plans.rs`, migrations `0012`, `0017` |
| Callback and verification | `GET /pay/callback` trusts none of its own fields. It finds the intent by track id and asks the gateway to verify. If the amount or order id differs from the intent, nothing is credited. The intent moves `created → redirected → verified | failed | expired`, and `verified` is set once, so a replayed callback cannot credit twice. | `crates/core/src/payment.rs` (`settle`, `settle_intent`) |
| Reconciliation | Every 60 s, intents open for more than 15 min are settled or expired. The reconciler does not run without a provider. | `crates/server/src/pay.rs` (`spawn_reconciler`) |
| Wallet credit | A verified top-up credits the wallet **in the same transaction**. `ledger_entry` is append-only (triggers block update and delete), and a top-up `ref` is unique, so the same credit is never added twice. | migration `0011_wallet.sql`, `crates/core/src/wallet.rs` |
| Purchase grant | In the verifying transaction: `receipt_no` (next number in the site's sequence), `paid_at`, the bank `ref_number`, an entitlement with start and end dates, and the event `plan_purchase.paid` (amount and receipt number, "the Moodian adapter's trigger"). Name, price, duration and quotas are copied at checkout. | `crates/core/src/plans.rs` (`grant_tx`) |
| Stored proof | `payment_intent`: `track_id`, `ref_number`, `card_mask`, `verified_at`. `plan_purchase`: `receipt_no`, `paid_at`, `ref_number`, refund fields, `einvoice_ref` (always empty). | migrations `0012`, `0017` |
| Receipt shown to the buyer | Plan name, receipt number, status, amount (toman), order and payment dates (Jalali), bank tracking number, validity, refund, links to the `terms` and `refund` pages when they exist. Only the buyer can see it. | `themes/default/receipt.html`, `crates/server/src/plans.rs` (`receipt_ctx`) |
| Invoice document | **None.** No صورتحساب, no seller or buyer tax identity, no VAT. ADR 0011 (immutable, gapless documents) is a decision with no code. There is no Moadian adapter. | `crates/core/src/plans.rs` header, `docs/roadmap/integrations.csv` (`moadian` parked) |
| Refund | Money goes back outside the engine (gateway panel or card transfer). `plans.refund` records it once, with a note, and revokes the entitlement. No gateway refund API is called. | `crates/core/src/plans.rs` (`RefundPurchase`) |
| Manual card transfer | **Wallet:** `karb wallet topup <rial> --ref <bank tracking no> --config …`. It runs as `operator:cli`, writes an audited `topup` ledger row, ignores a repeated ref, and cannot be reached by an agent or over `/v1`. **Plans:** there is no command to mark a purchase paid by card transfer, so such a sale gets no receipt number or entitlement in karb. I did not read #197 (GitHub was off-limits) and found no code for it. | `crates/server/src/main.rs` (`WalletCommand::Topup`) |
| Limits | Top-ups and plan prices run from 10,000 to 500,000,000 rial (1,000 to 50 million toman). Zibal refuses amounts below 1,000 rial and above its own limit. | `crates/core/src/payment.rs`, `plans.rs` |
| Callback domain | The callback is `base_url + /pay/callback` of **each site**. A gateway account is tied to one domain (see §3.1), so a clinic's own site cannot use Karbaft's merchant account. **[code + inference]** | `crates/server/src/app.rs:575` |

**Which flow Karbaft would use to sell to a clinic [inference]:** a plan on **karbaft.ir** (the clinic owner buys as an end user of karbaft.ir, `sites/karbaft.ir/pack.json`, six draft dental plans from 5 to 70 million rial). Plans are drafts and nothing is on sale (FD-47). This needs SMS sign-in on karbaft.ir (#319). Metered AI and SMS usage on the clinic's own site goes through that site's wallet. Today that wallet can only be credited by the operator CLI, because the gateway would have to sit on the clinic's domain.

---

## 3. Research findings (Iran)

### 3.1 Payment gateways (IPG)
- **eNamad is required for any gateway.** Shaparak has required it of all merchants since Azar 1400, through a bank PSP or an intermediary **[Zibal blog, 1404-03-17]**. Gateways also ask for a tax-file tracking code **[secondary, rade.ir; see the 2026-12-10 report]**. The eNamad on karbaft.ir must be in the same name as the gateway applicant **[secondary]**.
- **One gateway, one domain.** The start page, referrer and callback must be on the registered domain **[ZarinPal blog citing Shaparak; assumed for Zibal]**.
- **Zibal fee:** 1% per transaction, minimum 2,000 and maximum 20,000 toman, **plus 10% tax on the fee**, from 1 Khordad 1405. Settlement is automatic and daily (transactions before about 21:00 are paid the next working morning) **[official: zibal.ir/ipg, zibal.ir/blog/transaction-fee-update-1405; settlement time secondary]**.
- **ZarinPal fee:** 0.5%, capped at 16,000 toman, plus a fixed 500 toman. The first month has no ZarinPal fee, only Shaparak's. Settlement is automatic one day after the transaction, by 17:00, or on a chosen schedule **[official: zarinpal.com/payment-gateway, read 2026-12-18]**. The page does not say whether tax is added to the fee **[unknown]**.
- **Which is cheaper:** on Karbaft's plan sizes (0.5 to 7 million toman), both fees hit their caps. Zibal costs 20,000 toman + 10% ≈ 22,000 toman per sale; ZarinPal costs 16,500 toman. The difference is small **[inference]**.
- **Refunds through the gateway:** neither official page read here describes a refund API or its fee **[unknown]**. The code assumes refunds happen outside the engine.
- **What the buyer receives:** the gateway's result page and the bank's tracking number (`refNumber`), and usually a bank SMS **[inference]**. Karbaft's receipt page adds the receipt number and dates.

### 3.2 Direct debit (پرداخت مستقیم)
- This is a mandate for recurring withdrawals from the customer's account, for subscriptions and instalments. In ZarinPal's API, a mandate runs **at least 30 days**, with a daily amount cap and a daily count cap **[official: zarinpal.com/docs/directDebit]**.
- **Fee:** 10,000 rial fixed + 1%, capped at 60,000 rial per successful debit **[ZarinPal official page, as quoted in search results; the landing page returned 404 on 2026-12-18]**.
- It fits monthly hosting (5 to 12 million rial a month) well. It needs its own merchant activation, and there is no adapter or seam for it in the code (the provider trait has no mandate concept).

### 3.3 Card-to-card
- It is legal, and many small Iranian sellers use it. A 1404 directive that cut off card transfers for people with no tax file above 200 transactions or 10 billion rial a month was **annulled by the Administrative Justice Court** (ruling 1404/1/26, reported 1404/3/5) **[secondary: Tabnak, Fararu]**. Reports of current per-card daily caps conflict **[unknown]**.
- **Tax:** income received by card is taxable business income. Large turnover on a personal account without a tax file draws a tax review **[secondary]**. A card transfer is **not** a terminal receipt, so it is not a type-3 e-invoice **[inference]**.
- **Proof for the buyer:** only the bank's transfer slip, plus whatever invoice Karbaft writes.

### 3.4 Moadian (سامانه مودیان) and invoices
- **Invoice types:** type 1 carries the buyer's details (required when the buyer is a business or legal entity, with the buyer's economic number). Type 2 has no buyer details (B2C). Type 3 is a card-reader or gateway receipt with a unique tax number and no buyer details **[secondary; the official field list is the e-invoice guideline on intamedia.ir, not read here]**.
- **1405 exemption from types 1 and 2:** applies to taxpayers whose total 1405 sales are under **120 billion rial** and who were exempt through 1404 or started in 1405. It is lost from the second period after the threshold is crossed and never comes back. **Excluded:** legal persons (chapter 5, part 3 of the Direct Taxes Act), some medical, paramedical and pharmacy trades, lawyers, gold and jewellery, mineral sellers, and polluters (circular 200/1405/11, 13 Ordibehesht 1405) **[secondary: mahaksoft, ravihesab, Mehr]**.
- **Gateway receipt as an invoice:** until the end of 1405, a card-reader or gateway receipt counts as an e-invoice if the seller sells one kind of good or service, or if everything carries the same VAT rate **[secondary; the circular text was not read]**. This works only if the gateway or terminal is linked to the seller's tax file **[secondary: zharfban "اتصال پرونده"; inference]**. A business buyer that wants VAT credit needs a type-1 invoice, not a receipt **[secondary]**.
- **VAT 1405:** 10% (tax plus tolls) **[secondary: rahbarhesab, zharfban; the official gazette was not read]**. Web design, programming, licences and hosting are generally subject to VAT. Exemptions for software services exist only in narrow, certified cases (knowledge-based, approved) **[secondary, conflicting]**.
- **Which fields a صورتحساب must hold** (general practice, to confirm against the intamedia guideline): seller's name, national ID or economic number and address; buyer's details for type 1; a unique serial number and the tax ID; date; a description and identifier of each item; quantity, unit price, discount, VAT rate and amount, and total; the payment method.
- **Medical buyers [inference]:** clinic owners are in an excluded trade for their **own** sales. That does not change what Karbaft must issue, but it means clinics are used to e-invoicing and may ask for a type-1 invoice.

### 3.5 Consumer protection and site rules
- **E-Commerce Act, art. 37:** in a distance sale, the consumer has at least **7 working days** to withdraw with no penalty and no reason. The period cannot be shortened by contract, only lengthened. The exception commonly cited for services (service started with the consumer's agreement before the 7 days end) comes from implementing rules that were not read here. Art. 69 fines a breaching supplier 10 to 50 million rial **[secondary: vakilik.com, imna.ir]**.
- **Effect on the drafts [inference]:** "cancel up to 24 hours before the session" (consult-session) and "full refund before work starts" (deposits) in `pack.json` need a lawyer's check against art. 37. A monthly hosting plan whose service starts at once likely needs an explicit consent clause.
- **eNamad site requirements:** an own domain (no subdomain), stable hosting, verifiable owner details, a **landline and postal address**, terms, returns and contact pages, and SSL for two stars. The 1-star fee is 175,000 toman for 2 years **[Zibal blog, 1404-03-17]**. Some sources say a virtual business licence (پروانه کسب مجازی) is now needed for starred eNamad in many sectors **[secondary, conflicting]**. The 2026-12-10 report found that karbaft.ir's contact page had no landline or address, and that `/terms` and `/refund` returned 404.

---

## 4. Foreign lane (UAE client, ADR 0029): facts only

- **Sanctions:** Stripe's restricted-country policy covers persons located in, resident in or **citizens of** Iran **[official: stripe.com/legal/restricted-businesses]**. PayPal settled with OFAC over Iran-linked transactions **[secondary: McDermott]**. Incorporating in the UAE is unlikely to remove the screening these processors apply to Iranian owners **[inference]**. UAE banks and acquirers screen beneficial owners too **[inference]**.
- **UAE tax:** VAT is 5%. Registration is mandatory for resident businesses above AED 375,000 of taxable supplies a year (voluntary from AED 187,500), and the threshold generally does not apply to non-residents. A tax invoice needs the supplier's name, address and TRN, a sequential number, VAT in AED and the rate used if invoiced in another currency. A simplified invoice is allowed up to AED 10,000 **[secondary: accounting firms citing Executive Regulation art. 59]**.
- **Code:** no foreign payment adapter, and no currency other than rial in the payment or plan tables. ADR 0029 picks providers per client, behind the same adapter seam. ADR 0003 requires every amount to be stored with a currency code, but there is no `Money` type yet.
- **What this document cannot advise on:** which entity invoices the Dubai client; whether an Iranian person or entity may receive the money and through what channel; foreign-exchange repatriation; US, EU or UAE sanctions exposure; double tax. All of these need a sanctions or tax lawyer.

---

## 5. Options table

| Option | Requirements | Cost to Karbaft | Time to activate | Proof the customer gets | Tax and receipt adequacy | Code readiness | Risks |
|---|---|---|---|---|---|---|---|
| **A. Card transfer + manual invoice** | A bank account in the seller's name, a written proposal, and an invoice template (seller details, line items, VAT line if registered) | None (bank fees only) | Now | Bank slip + Karbaft's PDF or paper invoice | Not a type-3 e-invoice. Fine as a manual invoice **only** if the seller is exempt from types 1 and 2 (an individual under the threshold). A company would still have to register the sale in Moadian. Income is taxable. | **Wallet:** built (CLI `wallet topup --ref`, audited). **Plan purchase:** none, so no receipt number and no entitlement in karb. | Turnover on a personal account draws tax review; an invoice error by hand; no audit trail in karb for setup sales; the customer may see it as less professional |
| **B. Zibal IPG** | eNamad (same name), tax tracking code, ID documents, IBAN, terms and refund pages live, a priced product on the site; for plan checkout, SMS sign-in (#319) | 1% (min 2,000, max 20,000 toman) + 10% tax on the fee | Merchant activation: [unknown] days, after the documents are accepted | Gateway result page, bank tracking number, Karbaft's receipt page (receipt number, dates) | Counts as a **type-3** e-invoice through the end of 1405 if the gateway is linked to the tax file and all sales carry one VAT rate [secondary]. Not enough for a business buyer that wants a type-1 invoice. | **Built** (stub-tested; sandbox only, #319) | Domain rule: karbaft.ir only; a shutdown of the intermediary; merchant suspended if site content does not match |
| **C. ZarinPal IPG** | The same as Zibal. The merchant is reported approved (#517). | 0.5% (max 16,000 toman) + 500 toman; first month free of the ZarinPal fee | Merchant done (per #517). Merging #543 needs `core-change` and a sandbox check | Same as B | Same as B | **PR #543** (unmerged; excludes Zibal on the same site) | Same as B. Only one provider per site, so switching from Zibal to ZarinPal is a config choice, not both at once. |
| **D. Direct debit (ZarinPal)** | A separate direct-debit activation; the customer signs a mandate of at least 30 days with daily caps | 10,000 rial + 1% (max 60,000 rial) per debit | [unknown] | Mandate confirmation + a record of each debit | Same as a gateway receipt [inference; unconfirmed whether a debit counts as type 3] | **None** (the trait has no mandate; a new seam is needed) | A new design surface; mandate cancellation; a bank-side failure on renewal |
| **E. Formal Moadian invoice (type 1 or 2)** | Registration in Moadian, a tax memory ID (شناسه یکتای حافظه مالیاتی), sending through a trusted company (شرکت معتمد) or direct API; signing keys | A trusted-company fee [unknown] + accountant time | Weeks [inference] | An official e-invoice with a tax number | **Fully adequate**, and required if Karbaft is a legal person or loses the exemption | **Hook only**: the `plan_purchase.paid` event, the `einvoice_pending` queue and `einvoice_ref`. No adapter, no invoice document (ADR 0011 unbuilt). | The legal form decides whether it is required now; per-tenant keys if offered to clinics later |
| **F1. Foreign: bank transfer to a non-Iranian entity** | An entity and bank account abroad that may lawfully serve the client; an invoice in AED or USD with VAT treatment | Bank and FX fees | Depends on the entity: [cannot advise] | Invoice + SWIFT or local transfer record | UAE tax invoice rules if the entity is UAE-registered | **None** (no currency support) | Sanctions and KYC; legal structure (outside scope) |
| **F2. Foreign: card acquirer or PSP abroad (Stripe or UAE acquirers)** | Merchant onboarding with beneficial-owner KYC | Typically 2 to 3% + a fixed fee [unverified] | Weeks, if accepted | Card receipt + invoice | As F1 | **None** (a new provider behind the seam on a `foreign` lane site, ADR 0029) | US-linked processors bar Iranian citizens and residents; account closure and fund freeze |
| **F3. Foreign: the client pays in rial or through informal channels** | — | — | — | — | — | — | **Not recommended to explore without a lawyer** (sanctions, AML, no valid invoice) |

---

## 6. Recommended sequence for the first customers

**This is a recommendation. The founder decides.**

1. **Before any money (days):** the founder and an accountant confirm the **legal form** (individual or company) and the **tax-file and VAT status**. These two facts choose between "a receipt is enough" and "Moadian is required now". At the same time, publish the terms and refund pages after a lawyer reads them against art. 37, and add a landline and address to karbaft.ir (eNamad and gateway checks).
2. **First one to three customers (now):** **option A**, sold by quote under the single pilot offer (first-commercial-loop readiness §2). Use a numbered invoice from a fixed template with the seller's details and a VAT line if registered. Record each sale in the CRM. Where the customer also pre-pays wallet credit, record it with `karb wallet topup <rial> --ref <bank tracking no>`, which is audited. If the seller is a company, file the sale in Moadian (through a trusted company or an accountant) from the start.
3. **As soon as #543 merges and SMS sign-in is verified on karbaft.ir:** switch karbaft.ir to **option C (ZarinPal)**. The merchant is already approved, and the fee is a little lower at these amounts. Keep Zibal as the fallback provider: one config line, not both at once. Before the first live sale, run one live low-amount purchase and one refund-recording drill. Confirm with ZarinPal and the accountant that the gateway is linked to the tax file, so its receipt counts as type 3 until the end of 1405.
4. **Before 1406, or as soon as volume or the legal form requires it:** plan **option E**, a Moadian adapter reading `einvoice_pending`, plus a minimal invoice document (ADR 0011), sent through a trusted company. The type-3 concession has an end date (end of 1405), so this has a deadline even for an exempt individual if the concession is not extended [secondary].
5. **Monthly hosting at scale:** evaluate **option D** after about 10 recurring customers prove the need. Until then, a monthly gateway payment link works.
6. **Foreign lane:** no payment work until a lawyer answers §7 (F questions). Then choose a provider per ADR 0029 and add currency support (ADR 0003 `Money`) before any adapter.

**Smallest code gap that would help step 2 (for later authorisation, not done here):** a `plans.record_offline_payment` owner or operator command. It would mark a purchase paid by card transfer with the bank reference, assign the receipt number and grant the entitlement, so karb holds every sale and the Moadian queue sees it.

---

## 7. Questions for an accountant or lawyer

**Tax and invoicing (accountant):**
1. Is Karbaft selling as an individual (sole trader) or a company? Does it have an active tax file, an economic number and a tax tracking code?
2. Is the seller registered for VAT, or called to register? Must the 10% be charged on setup, hosting and AI-usage credit? Are the draft `pack.json` prices VAT-inclusive?
3. Does the 1405 exemption from type 1 and 2 invoices (circular 200/1405/11) apply to Karbaft? If it is a company, what is the cheapest compliant path: a trusted company or the direct API?
4. Is a ZarinPal or Zibal receipt linked to the tax file a valid type-3 e-invoice for **services** sold online in 1405? What happens after the end of 1405?
5. Is prepaid wallet credit (FD-20) taxed and invoiced when it is paid or when it is consumed? Is it a deposit or a sale?
6. Can a clinic (a medical trade, excluded from the exemption) demand a type-1 invoice from Karbaft, and must Karbaft then issue one?
7. Do any of Karbaft's services qualify for a VAT exemption (software, knowledge-based)? Is it worth pursuing?
8. Card transfers to a personal account: what turnover is safe, and how should the transfers be documented for an audit?

**Consumer and e-commerce law (lawyer):**
9. How does art. 37 (7 working days to withdraw) apply to a consultation session, a setup deposit and monthly hosting that starts at once? What consent wording keeps the drafts lawful?
10. Is a clinic owner buying for the clinic a "consumer" under the E-Commerce Act, or is this a B2B sale outside art. 37?
11. Does starred eNamad for karbaft.ir now require a virtual business licence for software and web services?
12. May one merchant account (Karbaft's) collect payments on behalf of clinic sites, or must each clinic hold its own gateway and eNamad?

**Foreign lane (sanctions and corporate lawyer):**
13. Which entity may invoice and receive payment from the Dubai client, in which currency and through which bank, given Iranian ownership?
14. Can that entity use Stripe, a UAE acquirer or a UAE bank account? What disclosures are required?
15. Does that entity need UAE VAT registration (non-resident rules)? What are the invoice and record-keeping duties?
16. How may funds be brought to Iran lawfully, and how is the income taxed in Iran?

---

## Sources (read 2026-12-18)

- Zibal gateway tariff and settlement: https://zibal.ir/ipg ; https://zibal.ir/blog/transaction-fee-update-1405/
- Zibal on eNamad (dated 1404-03-17): https://zibal.ir/blog/enamad/
- ZarinPal gateway tariff and settlement: https://www.zarinpal.com/payment-gateway
- ZarinPal direct-debit docs: https://www.zarinpal.com/docs/directDebit/ ; landing page (404 on 2026-12-18): https://www.zarinpal.com/landing/direct-debit/
- Fee comparisons (secondary): https://rgb.ir/blog/payment-gateway-fees-compared/ ; https://www.mobinhost.com/mag/best-iranian-payment-gateways/ ; https://www.rade.ir/ipg/703609-زیبال/
- Moadian exemption 1405 (secondary): https://www.mahaksoft.com/115108/electronic-invoice-exemption-1405/ ; https://ravihesab.com/circulars/tax-circulars/200-1405-51 ; https://www.mehrnews.com/news/6954306/
- Gateway or card-reader receipt as e-invoice to end of 1405 (secondary): https://parsehnoovin.com/card-reader-electronic-invoice-1405/ ; https://posinja.com/pos-receipt-electronic-invoice-1405/ ; https://zharfban.com/blog/pos-card-reader-tax-1405/
- Invoice types and fields (secondary): https://hesabdanan.com/learning-articles/types-of-electronic-invoices/ ; https://movadian.com/blog/قواعد-اقلام-اطلاعاتی-صورتحساب/
- VAT 1405 = 10% (secondary): https://rahbarhesab.com/questions/faq-value-added-tax-vat-rate-in-the-year-1405/ ; https://zharfban.com/guides/vat-1405/
- VAT on software and hosting (secondary, conflicting): https://nesagholikhani.com/راهنمای-جامع-مالیات-شرکت-نرم-افزاری/ ; https://rayanmohaseban.com/computer-company-tax/
- Card-transfer cap annulled (secondary): https://www.tabnak.ir/fa/news/1307786/ ; https://fararu.com/fa/news/868825
- E-Commerce Act art. 37 and 69 (secondary): https://vakilik.com/laws/view/MTM3MDA ; https://www.imna.ir/news/814703/
- Stripe restricted countries: https://stripe.com/legal/restricted-businesses ; PayPal OFAC settlement: https://www.mcdermottlaw.com/insights/paypal-settlement-highlights-ofac-risks-for-money-services/
- UAE VAT registration and invoices (secondary): https://www.hawksford.com/insights-and-guides/vat-registration-uae ; https://taxadvisors.ae/guides/vat-tax-invoices-uae/

**Not reached:** the official texts on intamedia.ir, tax.gov.ir, enamad.ir and shaparak.ir (no official page came up in search). Every Moadian and VAT figure above should be checked against them, or by the accountant, before it is relied on.
