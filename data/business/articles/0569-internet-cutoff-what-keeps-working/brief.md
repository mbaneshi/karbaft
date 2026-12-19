# Brief: art:0569 — when international internet is cut, what keeps working

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/04-features.csv)

| Field | Value |
|---|---|
| id | art:0569 |
| category / cluster | features / on-prem-resilience |
| title_fa | وقتی اینترنت بین‌الملل قطع است: چه چیزی کار می‌کند |
| title_en | When international internet is cut: what keeps working |
| slug | internet-cutoff-what-keeps-working |
| atlas_refs | geo:ir |
| persona / market / languages | business owner / geo:ir / fa;en;ar |
| stage / intent | problem / commercial |
| keyword_fa | قطعی اینترنت کسب و کار |
| solution / tiers | sol:business-os / T1;T2;T3;T4 |
| claim_status | available |
| capabilities | (empty) |
| cta / priority | consult / P0 |
| notes | be precise about what works locally and on the national network; no overclaiming |

## Reader and problem
An owner hit by the last cutoff: "During the last cutoff our booking system and our site went dark."

## Outline (H2)
1. دو نوع قطعی، دو وضعیت متفاوت (international vs total or local)
2. وابستگی‌های پنهان: کجا را بگردیم (hosting and DNS; what visitors load; background services; daily work)
3. یک برنامهٔ ساده برای روز قطعی
4. کاربافت در قطعی بین‌الملل (only Karbaft section, with two honest caveats)
5. قدم بعدی

## Key points
- No site works for a visitor who has no internet at all.
- The realistic goal: a hidden foreign dependency must not take you down in an international cutoff.
- Audit fonts, scripts, captchas, CDN, DNS, SMS, alerts, backups, AI.
- A five-step plan for the day of a cutoff.

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| Sites hosted on servers in Iran; one database per business | feat:deploy.cloud; FD-38 (arvan-box); .claude/CLAUDE.md hard constraints |
| Font served from the site | feat:text.rtl-font |
| Analytics on the site, no cookies, no foreign service | feat:analytics.counting |
| Form anti-spam in the site, no foreign captcha | feat:forms.anti-spam ("no CAPTCHA") |
| SMS through domestic providers (Kavenegar, phone gateway) with failover | feat:provider.kavenegar; feat:provider.smsgate; feat:provider.sms-failover |
| New-request alerts in Bale | feat:alerts.bale |
| Daily backup; encrypted nightly off-site copy | feat:ops.backup; feat:ops.offsite-backup |
| Same software can run on a small computer in the business | feat:deploy.onprem (limit: no recorded install on a real mini PC; worded as "talk to us first") |

Stated honestly in the draft:
- Behaviour in a real cutoff is **not measured or recorded**; these are design properties.
- The dashboard assistant depends on an AI provider and may be unavailable; local model is `coming` (feat:provider.local-model, "cannot be claimed until a local server is tested").

**Dropped claims:**
- "Booking keeps working on-prem during a cutoff" (feat:deploy.onprem-cutoff-booking is `vision`, "do not claim"). The row's problem mentions booking; the draft does not promise it.
- On-prem/cloud sync (feat:deploy.sync `vision`).
- Any statement that AvalAI works during international cutoffs.

## Facts to re-check at writing time
- That karbaft.ir's own server (FD-38: "Karbaft's dedicated server") is in Iran, as the dental page says «میزبانی در ایران است».
- Whether customer sites' DNS is on an Iranian provider (ArvanCloud DNS is "later" per FD-48).
- Whether Bale stays reachable in international cutoffs (domestic messenger; confirm wording).
- Whether past cutoffs kept domestically hosted services reachable: keep it as "معمولاً" without dates or numbers unless sourced.

## Internal links
- karbaft.ir: /contact.
- Articles: art:0630 (cutoff continuity plan), art:0568 (site on a mini PC in your shop), art:0966 (mini PC hardware and upkeep), art:0525 (cookieless analytics), art:0514.

## CTA
consult: review your site's dependencies with us via /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (55 chars): قطعی اینترنت بین‌الملل: چه چیزی در سایت شما کار می‌کند؟
- Meta description (148 chars): در قطعی اینترنت بین‌الملل، کدام بخش‌های کار آنلاین کسب‌وکار می‌خوابد و کدام می‌ماند؟ فهرستی برای پیدا کردن وابستگی‌های خارجی سایت، پیش از قطعی بعدی.
- Slug: internet-cutoff-what-keeps-working

## FAQ candidates
- اگر اینترنت همراه کامل قطع شود، سایت من باز می‌شود؟ (no, not for visitors without internet)
- دستیار هوشمند در قطعی کار می‌کند؟ (maybe not)
- نصب در محل، نوبت‌دهی را در قطعی زنده نگه می‌دارد؟ (not claimed)

## Do not say
- No "works in every cutoff", no uptime figures, no claims about past events without sources.
- No on-prem booking during cutoffs; no local AI; no sync.
- No hardware brands or prices.
