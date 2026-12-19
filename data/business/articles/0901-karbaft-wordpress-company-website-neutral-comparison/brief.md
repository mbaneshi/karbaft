# Brief: art:0901 — Karbaft or WordPress for a company website

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/09-comparisons.csv)

| Field | Value |
|---|---|
| id | art:0901 |
| category / cluster | comparisons / vs-wordpress |
| title_fa | کاربافت یا وردپرس برای سایت شرکتی: مقایسه بی‌طرفانه |
| title_en | Karbaft or WordPress for a company website: a neutral comparison |
| slug | karbaft-wordpress-company-website-neutral-comparison |
| atlas_refs | web:business-site;geo:ir |
| persona / market / languages | small business owner / geo:ir / fa;en;ar |
| stage / intent | comparison / commercial |
| keyword_fa | وردپرس یا کاربافت |
| solution / tiers | sol:professional-site / T1;T2 |
| claim_status | available |
| capabilities | cap:site_seo;cap:forms_leads |
| cta / priority | demo / P0 |
| notes | checked 2026-12-18: feat:site.pages; feat:forms.lead-form; re-check competitor facts at writing time; no raw competitor material in the repo |

**Title change proposed:** the draft says «یک مقایسهٔ منصفانه» instead of «بی‌طرفانه», because Karbaft is a party to the comparison (the karbaft.ir post `clinic-website-cost-1405` says the same: «ما در این مقایسه بی‌طرف نیستیم»). The CSV `title_fa` is unchanged; founder to decide.

## Reader and problem
"Everyone says WordPress; I don't know whether it suits me."

## Outline (H2)
1. وردپرس چیست (only facts from wordpress.org)
2. کاربافت چیست
3. مقایسه، موضوع‌به‌موضوع (table, limits included)
4. وردپرس برای چه کسی مناسب‌تر است
5. کاربافت برای چه کسی مناسب‌تر است
6. اگر الان سایت وردپرسی دارید (no importer, no redirects)
7. پنج سؤال برای تصمیم
8. قدم بعدی

Note: as a comparison, Karbaft appears throughout the table by nature; there is no separate promotional section.

## Claims about WordPress (source each at writing time; no raw copies in the repo)
| Claim | Source to check |
|---|---|
| Free and open source (GPL) | wordpress.org/about/license |
| Needs hosting and a domain | wordpress.org/about/requirements |
| Themes and plugins, thousands of each, free and paid | wordpress.org/plugins, wordpress.org/themes |
| Updates, backups and security are the site owner's job (or their host's) | wordpress.org documentation on updating and backups |
| Persian version exists | fa.wordpress.org |
| Jalali dates "usually through a plugin" | soft wording; check fa.wordpress.org and the plugin directory |

No market-share figures, no named plugins, no security-incident claims.

## Claims about Karbaft (all `available` unless stated as a limit)
| Claim | Evidence |
|---|---|
| Pages from ready blocks with live preview; no free-form design | feat:site.pages; feat:site.blocks; feat:site.composer; feat:site.page-builder (`vision`, stated as not available) |
| Revisions | feat:site.revisions (not in the table; available) |
| Built-in lead form (name, mobile, message), inbox, Bale/SMS alert | feat:forms.lead-form; feat:leads.inbox; feat:leads.owner-alert |
| RTL, Jalali dates, font on the site | feat:text.rtl-font; feat:text.jalali-dates |
| Cookieless built-in analytics | feat:analytics.counting |
| Daily backup; upgrades with automatic rollback | feat:ops.backup; feat:ops.deploy |
| Assistant proposes, you approve; charged to prepaid wallet | feat:assistant.changesets; feat:wallet.ai-metering |
| No plugin marketplace (compile-time modules) | feat:platform.modules |
| Export: one table at a time as CSV; full export not yet | feat:ops.table-export; feat:ops.full-export (`coming`) |
| Hosting in Iran | feat:deploy.cloud; FD-38 |

Stated as limits: custom domain not ready (feat:deploy.custom-domain `coming`; sites run as `<name>.karbaft.ir`, FD-38/FD-42); no WordPress import (feat:ops.wordpress-import `vision`); no owner-editable redirects (feat:site.redirects `coming`).

**Dropped:** "Karbaft is open source". The kernel is AGPL-3.0 per `.claude/CLAUDE.md`, but whether the code is publicly available is not established here. Founder to confirm before any open-source claim.

## Facts to re-check at writing time
- All WordPress rows above.
- Custom-domain status at publication (#196 domain move, FD-48).
- The /dandanpezeshki page and pricing text promise «دامنهٔ اختصاصی»: conflicts with feat:deploy.custom-domain `coming` (see README open checks).

## Internal links
- karbaft.ir: /demo, /contact, /blog/clinic-website-cost-1405 (once published).
- Articles: art:0907 (Iranian site builders or Karbaft), art:0934 (agency site or platform: who maintains it), art:0501 (editing your own site), art:0569.

## CTA
demo: /demo; talk to us via /contact "even if the answer is WordPress". «برای قیمت تماس بگیرید».

## SEO
- Title (50 chars): وردپرس یا کاربافت برای سایت شرکتی؟ مقایسهٔ منصفانه
- Meta description (142 chars): وردپرس یا کاربافت؟ مقایسه‌ای روشن برای سایت شرکتی کسب‌وکار کوچک: چه کسی سایت را نگه می‌دارد، چه چیزهایی آماده است، و هر کدام کجا محدودیت دارد.
- Slug: karbaft-wordpress-company-website-neutral-comparison

## FAQ candidates
- سایت وردپرسی‌ام را می‌توانم به کاربافت ببرم؟
- کاربافت افزونه دارد؟
- دامنهٔ خودم را می‌توانم وصل کنم؟ (not yet)

## Do not say
- No disparagement; no claims about WordPress beyond the sourced rows.
- No Karbaft prices (FD-47); no "page builder"; no online checkout; no visitor assistant.
- No "neutral".
