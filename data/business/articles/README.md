# Articles: first ten P0 briefs and Persian drafts

Part of #520 (opportunity program tracking), workstream W5, and FD-54 (content program). Rows come from `../content-plan/` (all `priority` P0, `claim_status` available, market `geo:ir`, Persian first). Written 2026-12-18.

**Editorial status: `drafted`.** Nothing here is published. Publication needs the founder's go (FD-37: final prices, legal texts and commitments stay with the founder; FD-47: plans stay drafts, no prices, the visitor and patient assistant is "later"; FD-54: nothing is published without the founder's approval).

**How they will be published.** Persian posts go on karbaft.ir as blog posts, through its pack (`sites/karbaft.ir/pack.json`, seeded unpublished) or the dashboard. English and Arabic versions wait for #484 (blog posts in a second language; feat:lang.posts is `coming`).

Each folder holds `brief.md` (row fields, reader, outline, claims with `feat:` evidence, re-checks, links, CTA, SEO, FAQ, what not to say) and `draft.fa.md` (front matter with `claim_check`, then the article). Word counts are whitespace tokens of the body, markdown marks removed.

| id | Title | Solution | Claims used (`feat:`, all `available` in `../features.csv`) | Words | Open checks | Status |
|---|---|---|---|---:|---|---|
| [art:0001](0001-patients-visit-dental-website-but-never-book/) | چرا بیماران سایت مطب دندان‌پزشکی را می‌بینند ولی نوبت نمی‌گیرند؟ | sol:dental-clinic | feat:booking.online, feat:booking.staff-approval, feat:booking.owner-alert, feat:analytics.reports, feat:leads.inbox, feat:leads.owner-alert, feat:text.rtl-font, feat:site.blocks | 1089 | Medical Council advertising rules; seven-questions post must be live before linking | drafted |
| [art:0003](0003-online-booking-dental-practice-from-phone-calls-sms/) | نوبت‌دهی آنلاین مطب دندان‌پزشکی: از تماس تلفنی تا پیامک یادآوری | sol:dental-clinic | feat:booking.online, feat:booking.providers, feat:booking.durations, feat:booking.per-provider-schedule, feat:booking.staff-approval, feat:booking.staff-booking, feat:booking.confirmation-sms, feat:booking.reminder-sms, feat:booking.cancel-link, feat:booking.reschedule, feat:booking.closures, feat:booking.status, feat:booking.sms-code | 1050 | SMS consent and service-line rules (art:0490, art:0943) | drafted |
| [art:0005](0005-content-checklist-dental-clinic-website/) | چک‌لیست محتوای سایت دندان‌پزشکی: خدمات، پزشکان، ساعت کاری و پرسش‌های پرتکرار | sol:dental-clinic | feat:site.blocks, feat:site.pages, feat:site.composer, feat:onboarding.sample-content, feat:fleet.packs, feat:faq.block, feat:media.image-variants, feat:text.jalali-dates | 1059 | Medical Council advertising rules (titles, before-after photos) | drafted |
| [art:0028](0028-salon-portfolio-gallery-that-brings-clients/) | گالری نمونه‌کار آرایشگاه در سایت: عکس‌هایی که مشتری می‌آورد | sol:beauty-salon | feat:site.blocks, feat:site.composer, feat:media.uploads, feat:media.image-variants, feat:fleet.packs, feat:booking.online, feat:booking.provider-label | 970 | any rule on publishing salon client photos | drafted |
| [art:0039](0039-legal-consultation-request-form-ask-not/) | فرم درخواست مشاورهٔ حقوقی: چه بپرسیم و چه نپرسیم | sol:law-office | feat:forms.lead-form, feat:forms.consent, feat:forms.anti-spam, feat:leads.inbox, feat:leads.owner-alert, feat:leads.retention, feat:privacy.retention, feat:deploy.cloud, feat:booking.questions | 981 | Bar Association and lawyers-centre advertising rules | drafted |
| [art:0053](0053-surveying-office-website-from-sample-projects-quote-requests/) | سایت دفتر نقشه‌برداری: از نمونه پروژه تا درخواست قیمت | sol:engineering-office | feat:site.pages, feat:site.blocks, feat:fleet.packs, feat:forms.lead-form, feat:forms.consent, feat:leads.inbox, feat:leads.owner-alert, feat:media.image-variants | 900 | licence wording for surveying offices; service names with a licensed surveyor | drafted |
| [art:0087](0087-mobile-shops-showing-stock-todays-phone-prices-site/) | موبایل‌فروشی: نمایش موجودی و قیمت روز گوشی‌ها در سایت | sol:mobile-shop | feat:shop.catalogue, feat:shop.public-pages, feat:shop.request-form, feat:shop.products-block, feat:dashboard.mobile, feat:seo.jsonld-product, feat:leads.owner-alert, feat:fleet.packs | 919 | phone registry (همتا) and warranty disclosure rules | drafted |
| [art:0514](0514-persian-seo-small-business/) | سئوی فارسی برای کسب‌وکار کوچک: آنچه واقعاً مهم است | sol:professional-site | feat:seo.sitemap, feat:seo.robots, feat:seo.page-title, feat:seo.meta-description, feat:text.yeh-kaf, feat:text.zwnj, feat:text.search-key, feat:text.rtl-font, feat:media.image-variants, feat:blog.posts, feat:analytics.reports | 1003 | yeh/kaf search behaviour; domestic map listing steps | drafted |
| [art:0569](0569-internet-cutoff-what-keeps-working/) | وقتی اینترنت بین‌الملل قطع است: چه چیزی کار می‌کند | sol:business-os | feat:deploy.cloud, feat:text.rtl-font, feat:analytics.counting, feat:forms.anti-spam, feat:provider.smsgate, feat:provider.kavenegar, feat:provider.sms-failover, feat:alerts.bale, feat:ops.backup, feat:ops.offsite-backup, feat:deploy.onprem | 908 | karbaft.ir server location; customer DNS provider; Bale in cutoffs | drafted |
| [art:0901](0901-karbaft-wordpress-company-website-neutral-comparison/) | کاربافت یا وردپرس برای سایت شرکتی: یک مقایسهٔ منصفانه | sol:professional-site | feat:site.pages, feat:site.blocks, feat:site.composer, feat:site.revisions, feat:forms.lead-form, feat:leads.inbox, feat:leads.owner-alert, feat:analytics.counting, feat:text.rtl-font, feat:text.jalali-dates, feat:ops.backup, feat:ops.deploy, feat:assistant.changesets, feat:wallet.ai-metering, feat:platform.modules, feat:ops.table-export, feat:deploy.cloud | 930 | every WordPress fact against wordpress.org; custom-domain status; open-source claim | drafted |

## Rules applied to every draft

- Only features with `claim_status` = available. Booking and the catalogue are not in the production `leads` build, so drafts say "on Karbaft sites that include booking / the catalogue".
- No prices: «برای قیمت تماس بگیرید». No visitor or patient assistant. No invented statistics, customers or testimonials.
- Health, legal and finance stay administrative. Karbaft appears in one section plus the CTA (the comparison art:0901 excepted, by nature).
- Limits are stated next to the features (one reminder, fixed form fields, no bulk price edit, no custom domain yet, and so on).
- Terms follow karbaft.ir: «دندان‌پزشکی», «کاربافت», «نمونه‌ها» (/demo), «صفحهٔ تماس» (/contact).

## Open checks across the batch

1. **Custom domain.** feat:deploy.custom-domain is `coming` (sites run as `<name>.karbaft.ir`), but the unpublished `/dandanpezeshki` page in `sites/karbaft.ir/pack.json` promises «دامنهٔ اختصاصی» and «فعال‌سازی با دامنهٔ خودتان». art:0901 says plainly that it is not ready.
2. **Internal links to unpublished pages.** `/blog/seven-patient-questions` and `/blog/clinic-website-cost-1405` are seeded unpublished; `/dandanpezeshki` stays unpublished (FD-47). Links to them must wait.
3. **Demos.** /demo lists dental, salon, mobile shop and handicrafts. There is no public engineering or law-office demo, so art:0053 and art:0039 point to /contact.
4. **art:0901 title.** The draft uses «مقایسهٔ منصفانه» instead of the row's «بی‌طرفانه»; the CSV title is unchanged.
5. **art:0569.** Cutoff behaviour is a design property, not measured. On-prem booking during cutoffs (feat:deploy.onprem-cutoff-booking, `vision`) and a local model (feat:provider.local-model, `coming`) are not claimed.
