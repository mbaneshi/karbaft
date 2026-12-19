# Brief: art:0005 — a content checklist for a dental clinic website

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0005 |
| category / cluster | industries / health-dental |
| title_fa | چک‌لیست محتوای سایت دندانپزشکی: خدمات، پزشکان، ساعت کاری و پرسش‌های پرتکرار |
| title_en | A content checklist for a dental clinic website |
| slug | content-checklist-dental-clinic-website |
| atlas_refs | fam:dental;pack:dental;ind:isic-8620;arch:A2;geo:ir |
| persona / market / languages | dental clinic owner / geo:ir / fa;en;ar |
| stage / intent | education / informational |
| keyword_fa | محتوای سایت دندانپزشکی |
| solution / tiers | sol:dental-clinic / T1;T2 |
| claim_status | available |
| capabilities | cap:site_seo;cap:page_builder |
| cta / priority | read-next / P0 |
| notes | administrative only: no diagnosis, treatment advice or medical records |

## Reader and problem
An owner about to build or rebuild a site: "I do not know what to put on the site beyond a phone number."

## Outline (H2)
1. پیش از شروع: این‌ها را جمع کنید
2. صفحهٔ اصلی
3. صفحهٔ خدمات
4. صفحهٔ پزشکان
5. ساعت کاری و روزهای تعطیل
6. نشانی و راه رسیدن
7. پرسش‌های پرتکرار (links to the seven-questions post instead of repeating it)
8. گالری عکس (consent)
9. صفحهٔ تماس و نوبت
10. نگه‌داشتن محتوا
11. سایت کاربافت با این چک‌لیست چطور ساخته می‌شود (only Karbaft section)
12. قدم بعدی

## Key points
- Printable, page-by-page checklist the clinic can fill with staff.
- Honest prices: first-visit cost clear; final cost after examination.
- One owner of content; review every three months.

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| Ready sections: services, team, hours, gallery, before-after, FAQ, contact, form, booking | feat:site.blocks (booking only on sites that include it: feat:booking.online) |
| Dental starter pack: home, services, booking, about, contact, FAQ; team and gallery added by hand | feat:fleet.packs; packs/dental/pack.json |
| Sample text marked for review | feat:onboarding.sample-content |
| Edit beside live preview, drag to reorder | feat:site.composer |
| Images resized; location metadata stripped | feat:media.image-variants |
| Jalali dates on the public site | feat:text.jalali-dates |
| FAQ block | feat:faq.block (no FAQPage markup: not claimed) |

The row's `cap:page_builder` maps to the composer. The draft does not call it a "page builder" (feat:site.page-builder is `vision`).

## Facts to re-check at writing time
- Medical Council advertising rules (titles, before-and-after photos, claims).
- Whether customer sites ship a published privacy page (FD-43: pack ships an unpublished draft the founder reads first).

## Internal links
- karbaft.ir: /demo, /contact, /blog/seven-patient-questions (once published).
- Articles: art:0001, art:0007 (local SEO for dentists in Shiraz), art:0003, art:0701 (pages a small business site needs).

## CTA
read-next plus demo: dental demo on /demo; /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (45 chars): چک‌لیست محتوای سایت دندان‌پزشکی، صفحه‌به‌صفحه
- Meta description (144 chars): سایت مطب دندان‌پزشکی جز شمارهٔ تلفن چه چیزهایی لازم دارد؟ چک‌لیست صفحه‌به‌صفحهٔ محتوا، از خدمات و پزشکان تا ساعت کاری، نشانی و پرسش‌های پرتکرار.
- Slug: content-checklist-dental-clinic-website

## FAQ candidates
- قیمت خدمات را در سایت بنویسیم یا نه؟
- عکس پیش و پس از درمان را می‌شود گذاشت؟
- چه کسی باید محتوای سایت را به‌روز نگه دارد؟

## Do not say
- No treatment content, outcome promises or comparisons with other clinics.
- No "page builder"; no FAQ rich results; no per-page SEO fields.
- No patient assistant (FD-47); no prices.
