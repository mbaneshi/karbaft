# Brief: art:0001 — why patients visit a dental site but do not book

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0001 |
| category / cluster | industries / health-dental |
| title_fa | چرا بیماران سایت مطب دندانپزشکی را می‌بینند ولی نوبت نمی‌گیرند؟ |
| title_en | Why patients visit your dental website but never book |
| slug | patients-visit-dental-website-but-never-book |
| atlas_refs | fam:dental;pack:dental;ind:isic-8620;arch:A2;geo:ir |
| persona / market / languages | dental clinic owner / geo:ir / fa;en;ar |
| stage / intent | problem / informational |
| keyword_fa | نوبت نگرفتن بیمار از سایت دندانپزشکی |
| solution / tiers | sol:dental-clinic / T1;T3 |
| claim_status | available |
| capabilities | cap:site_seo;cap:booking |
| cta / priority | demo / P0 |
| notes | administrative only: no diagnosis, treatment advice or medical records |

## Reader and problem
A clinic owner whose site gets visits but few booking requests. "People look at our site and then phone anyway, or go elsewhere." They want to know what is wrong and what to fix first.

## Outline (H2)
1. بیمار نمی‌داند قدم بعدی چیست (one main action, tap-to-call)
2. اطلاعاتی که برای تصمیم لازم است، در سایت نیست (hours, address, services, first-visit cost, insurance)
3. بیمار نمی‌داند با چه کسی سروکار دارد (trust: real doctors and photos, no hype)
4. سایت روی موبایل کند است یا درست دیده نمی‌شود (incl. foreign fonts and scripts in Iran)
5. راه نوبت گرفتن مبهم یا طولانی است (inquiry vs confirmed booking)
6. درخواست می‌رسد، ولی کسی جواب نمی‌دهد (follow-up)
7. چک‌لیست ده‌دقیقه‌ای
8. کاربافت کجا کمک می‌کند (the only Karbaft section)
9. قدم بعدی (CTA)

## Key points
- Usually several small barriers, not one big reason.
- An appointment request is not a confirmed booking; say which one the site offers.
- Stale information is worse than missing information.
- Self-test on a phone with someone who does not know the site.

## Claims and evidence (all `available` in data/business/features.csv)
| Claim in the draft | Evidence |
|---|---|
| On Karbaft sites that include booking, the patient picks service, provider and free time | feat:booking.online (not in the production `leads` build; worded as "sites that include booking") |
| Optional receptionist approval of each booking | feat:booking.staff-approval |
| Owner alert in Bale or by SMS on a new or cancelled booking | feat:booking.owner-alert |
| Request-form sites: all requests in one list with status; alert on each new request | feat:leads.inbox; feat:leads.owner-alert |
| Analytics shows pages, paths and clicks, without cookies | feat:analytics.reports; feat:analytics.counting |
| Font is served from the site itself, no foreign service | feat:text.rtl-font |
| Hours, team, services, FAQ, gallery blocks | feat:site.blocks |

## Facts to re-check at writing time
- Medical advertising rules of the Iranian Medical Council (سازمان نظام پزشکی), especially before-and-after photos and titles of specialists.
- "Most dental searches happen on phones" is stated without a number; keep it unquantified or source it.

## Internal links
- karbaft.ir: /demo (published), /contact, /blog/seven-patient-questions (post exists in the pack, still unpublished: link only once it is live), /dandanpezeshki (unpublished per FD-47: do not link yet).
- Articles: art:0005 (content checklist), art:0003 (online booking and SMS reminders), art:0415 (inquiry or confirmed booking), art:0004 (missed appointments), art:0525 (cookieless analytics).

## CTA
demo: see the dental demo on /demo; review your current site with us through /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (44 chars): چرا بیمار از سایت دندان‌پزشکی نوبت نمی‌گیرد؟
- Meta description (137 chars): شش دلیل رایج که بیمار سایت مطب را می‌بیند و باز تلفن می‌زند یا سراغ مطب دیگری می‌رود، با یک چک‌لیست ساده برای پیدا کردن مشکل سایت خودتان.
- Slug: patients-visit-dental-website-but-never-book
- Note: Karbaft has no per-page meta description yet (feat:seo.per-page-meta is coming); the description above is for the post body or a later field.

## FAQ candidates
- آیا فرم درخواست نوبت با نوبت‌دهی آنلاین فرق دارد؟
- چند فیلد در فرم نوبت لازم است؟
- چطور بفهمم بازدیدکننده‌ها کجای سایت را رها می‌کنند؟

## Do not say
- No conversion or no-show numbers; no "X% of patients".
- No clinical or treatment advice; no medical records.
- Do not promise every Karbaft site has booking (production build has none).
- No visitor or patient assistant as available (FD-47); no prices.
- No ranking promises.
