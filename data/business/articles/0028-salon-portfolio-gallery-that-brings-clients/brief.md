# Brief: art:0028 — a salon portfolio gallery that brings in clients

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0028 |
| category / cluster | industries / beauty-wellness |
| title_fa | گالری نمونه‌کار آرایشگاه در سایت: عکس‌هایی که مشتری می‌آورد |
| title_en | A salon portfolio gallery that brings in clients |
| slug | salon-portfolio-gallery-that-brings-clients |
| atlas_refs | fam:beauty;pack:salon;ind:isic-9602;arch:A2;geo:ir |
| persona / market / languages | salon owner / geo:ir / fa;en;ar |
| stage / intent | solution / commercial |
| keyword_fa | نمونه کار آرایشگاه |
| solution / tiers | sol:beauty-salon / T2 |
| claim_status | available |
| capabilities | cap:site_seo;cap:page_builder |
| cta / priority | demo / P0 |
| notes | get client consent for every photo |

## Reader and problem
A salon owner: "My best work is buried in an Instagram feed."

## Outline (H2)
1. گالری برای چه کسی است؟
2. کدام عکس‌ها را انتخاب کنیم
3. عکس خوب چه ویژگی‌ای دارد
4. رضایت مشتری: پیش از هر عکس (central section)
5. گالری را مرتب کنید (by service, by stylist, booking button)
6. سایت و اینستاگرام را به هم وصل کنید
7. چک‌لیست گالری
8. گالری در سایت کاربافت (only Karbaft section)
9. قدم بعدی

## Key points
- Fewer, better, recent photos of your own work only.
- Recorded consent for every photo with a client in it; remove on request.
- Organise by service and by stylist; a booking or contact button after each group.
- The site gallery complements Instagram.

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| Salon pack has a ready "نمونه‌کار" page (placeholder text, photos added by owner) | feat:fleet.packs; packs/salon/pack.json (`gallery` page is a text block) |
| Gallery and before-after sections; one section per category | feat:site.blocks |
| Reorder by drag beside live preview | feat:site.composer |
| JPEG, PNG, WebP uploads | feat:media.uploads (GIF also accepted; SVG not) |
| Resized, location metadata stripped | feat:media.image-variants |
| Gallery has no slider or zoom (stated) | feat:site.blocks limits (#435) |
| On sites that include booking, client picks service, stylist and time; provider label from settings | feat:booking.online; feat:booking.providers; feat:booking.provider-label |

## Facts to re-check at writing time
- Any Iranian rule on publishing images of women clients online for salons (licensing body for beauty salons, اتحادیهٔ آرایشگران زنانه, and content rules for public sites). The draft gives a consent practice, not legal advice.
- The demo text "جای عکس‌ها خالی است" matches demo-salon.karbaft.ir at publication time.

## Internal links
- karbaft.ir: /demo (salon demo), /contact.
- Articles: art:0027 (salon booking without DMs), art:0936 (Instagram only or Instagram plus a site), art:0005 (content checklist pattern).

## CTA
demo: salon demo on /demo; /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (51 chars): گالری نمونه‌کار آرایشگاه: عکس‌هایی که مشتری می‌آورد
- Meta description (149 chars): بهترین کارهای آرایشگاه را از لابه‌لای پست‌های اینستاگرام بیرون بیاورید و با رضایت مشتری و ترتیب درست، در سایت به گالری‌ای تبدیل کنید که مشتری بیاورد.
- Slug: salon-portfolio-gallery-that-brings-clients

## FAQ candidates
- برای گذاشتن عکس مشتری در سایت چه اجازه‌ای لازم است؟
- چند عکس در گالری کافی است؟
- عکس‌های اینستاگرام را می‌شود خودکار به سایت آورد؟ (no; do not claim an Instagram feed)

## Do not say
- No Instagram import or feed (no social integration exists).
- No slider, zoom or video gallery (video block is coming).
- Not "page builder".
- Do not promise booking on every site.
