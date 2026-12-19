# Brief: art:0087 — mobile shops, showing stock and today's phone prices on the site

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0087 |
| category / cluster | industries / retail |
| title_fa | موبایل‌فروشی: نمایش موجودی و قیمت روز گوشی‌ها در سایت |
| title_en | Mobile shops: showing stock and today's phone prices on the site |
| slug | mobile-shops-showing-stock-todays-phone-prices-site |
| atlas_refs | fam:mobile-electronics;pack:mobile-shop;ind:isic-4741;arch:A3;geo:ir |
| persona / market / languages | mobile shop owner / geo:ir / fa;en;ar |
| stage / intent | solution / commercial |
| keyword_fa | قیمت روز گوشی |
| solution / tiers | sol:mobile-shop / T2;T3 |
| claim_status | available |
| capabilities | cap:catalog |
| cta / priority | demo / P0 |
| notes | prices are updated by hand; no live feed |

## Reader and problem
A mobile-shop owner: "Prices change daily and customers call to ask the price of each model."

## Outline (H2)
1. چرا قیمت را در سایت بگذاریم؟
2. چه چیزی برای هر گوشی بنویسیم (model, storage, colour, price, in stock, warranty and registry, real photo)
3. روال به‌روزرسانی قیمت (fixed time, one owner, best sellers first, mark out of stock, last-updated date)
4. یک جمله که دردسر را کم می‌کند (price confirmed on the call)
5. از سایت تا فروش (request form, phone confirmation)
6. چند اشتباه رایج
7. کاتالوگ موبایل‌فروشی در کاربافت (only Karbaft section, with limits)
8. قدم بعدی

## Key points
- Hiding prices does not remove the calls; a daily routine and an honest note do.
- Out of stock must be marked at once.
- Warranty and registry status matter as much as price.

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| On Karbaft sites that include the catalogue: price, photos, category, in-stock flag; attribute sets per category | feat:shop.catalogue (not in the production `leads` build: worded "sites that include the catalogue") |
| Public product list and product pages | feat:shop.public-pages |
| Products section on any page | feat:shop.products-block |
| Product structured data | feat:seo.jsonld-product |
| Purchase request form; owner alerted | feat:shop.request-form; crates/modules/shop/src/request.rs (`notify::owner`, same path as feat:leads.owner-alert) |
| Dashboard works on phones | feat:dashboard.mobile |
| Mobile-shop starter pack and demo | feat:fleet.packs; karbaft.ir /demo |

Limits stated: prices one at a time (feat:shop.bulk-price-edit `vision`); one price per product, no variants (feat:shop.variants `vision`); in-stock is yes/no (feat:shop.stock `coming`); no checkout (feat:shop.checkout `vision`, FD-42).

## Facts to re-check at writing time
- Current rules on phone registry (رجیستری، سامانهٔ همتا) and warranty disclosure for sellers.
- Whether consumer-protection or guild rules require price labels to match in-store prices (اتحادیهٔ فروشندگان تلفن همراه, سازمان حمایت).

## Internal links
- karbaft.ir: /demo (mobile-shop demo), /contact.
- Articles: art:0721 (online store or catalogue with request form), art:0549 (catalogue with purchase request instead of checkout), art:0385 (from request form to a confirmed order by phone), art:0871 (Instagram selling).

## CTA
demo: mobile-shop demo on /demo; /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (56 chars): قیمت روز گوشی در سایت موبایل‌فروشی: موجودی و به‌روزرسانی
- Meta description (136 chars): قیمت گوشی هر روز عوض می‌شود و مشتری برای هر مدل تماس می‌گیرد. چطور موجودی و قیمت روز را در سایت نشان بدهید، بی‌آنکه قیمت کهنه دردسر شود.
- Slug: mobile-shops-showing-stock-todays-phone-prices-site

## FAQ candidates
- قیمت‌ها خودکار به‌روز می‌شوند؟ (no, by hand)
- مشتری می‌تواند آنلاین پرداخت کند؟ (not yet)
- برای حافظه‌ها و رنگ‌های مختلف چه کنم؟

## Do not say
- No live price feed, no Torob feed (feat:provider.torob `vision`), no stock counts, no checkout, no shipping.
- Do not promise the catalogue on every site.
