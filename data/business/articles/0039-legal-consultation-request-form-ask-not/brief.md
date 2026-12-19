# Brief: art:0039 — a legal consultation request form, what to ask and what not to

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0039 |
| category / cluster | industries / legal-professional |
| title_fa | فرم درخواست مشاوره حقوقی: چه بپرسیم و چه نپرسیم |
| title_en | A legal consultation request form: what to ask and what not to |
| slug | legal-consultation-request-form-ask-not |
| atlas_refs | fam:legal;pack:law-office;ind:isic-6910;arch:A1;geo:ir |
| persona / market / languages | lawyer / geo:ir / fa;en;ar |
| stage / intent | solution / commercial |
| keyword_fa | فرم مشاوره حقوقی |
| solution / tiers | sol:law-office / T2;T3 |
| claim_status | available |
| capabilities | cap:forms_leads |
| cta / priority | demo / P0 |
| notes | administrative only: no legal advice |

## Reader and problem
A lawyer or law-office manager: "People send long stories by message and I still lack the basics."

## Outline (H2)
1. هدف فرم چیست؟ (identify, triage, urgency)
2. چه بپرسیم (name and mobile, area, city, deadlines, short description, meeting type)
3. چه نپرسیم (documents, national ID, full story, opposing party beyond need, financial data)
4. متن بالای فرم: سه جملهٔ لازم (with a sample text)
5. پس از رسیدن درخواست (follow-up checklist)
6. فرم درخواست در سایت کاربافت (only Karbaft section)
7. قدم بعدی

## Key points
- The form sets up a first meeting; it is not advice and does not create an engagement.
- Ask the deadline question; it decides priority.
- Data minimisation: what you do not collect you do not have to protect.

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| Form fields today: name, mobile, message (no selects, checkboxes, uploads) | feat:forms.lead-form (limit stated) |
| Consent tick on the compact variant, stored with the request | feat:forms.consent |
| Protection from automated and repeated sends | feat:forms.anti-spam |
| Request list with status | feat:leads.inbox |
| Bale or SMS alert per request | feat:leads.owner-alert |
| Deleted after two years; earlier on a person's request | feat:leads.retention (730 days); feat:privacy.retention |
| One database per office | feat:deploy.cloud ("one process and one database per business") |
| Per-service text questions on sites that include booking | feat:booking.questions (law-office demo tested per feat:booking.online notes) |

Not claimed: custom fields (feat:forms.custom-fields `coming`), staff routing (feat:leads.assign `vision`), conversion of a request into a CRM record (feat:leads.to-crm `vision`).

## Facts to re-check at writing time
- Advertising and client-communication rules of the Iranian Bar Association (کانون وکلای دادگستری) and of the judiciary's lawyers centre (مرکز وکلا، کارشناسان رسمی و مشاوران خانواده); whether "free first consultation" wording or fee mentions are allowed. See art:0038.
- Whether Iranian data rules require any specific notice on a contact form (the privacy page wording).

## Internal links
- karbaft.ir: /contact. The law-office demo is not listed on /demo today: do not link.
- Articles: art:0038 (what bar rules allow on a lawyer's site), art:0041 (following a prospective client to a signed engagement), art:0359 (consent), art:0047 (accounting office intake form).

## CTA
demo/consult: design your office's form with us through /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (47 chars): فرم درخواست مشاورهٔ حقوقی: چه بپرسیم، چه نپرسیم
- Meta description (146 chars): فرم درخواست مشاوره در سایت وکیل چه اطلاعاتی بخواهد تا جلسهٔ اول مفید باشد، و چه اطلاعاتی را نباید از راه فرم گرفت. با یک نمونه متن برای بالای فرم.
- Slug: legal-consultation-request-form-ask-not

## FAQ candidates
- فرستادن فرم یعنی وکالت پذیرفته شده؟
- مدارک را از راه سایت بگیرم؟
- درخواست‌ها تا کی نگه داشته می‌شوند؟

## Do not say
- No legal advice; no statements of what the law requires.
- No document upload, custom fields or automatic replies.
- No visitor assistant (FD-47); no prices.
