# Brief: art:0053 — a surveying office website, from sample projects to quote requests

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0053 |
| category / cluster | industries / engineering-construction |
| title_fa | سایت دفتر نقشه‌برداری: از نمونه پروژه تا درخواست قیمت |
| title_en | A surveying office website: from sample projects to quote requests |
| slug | surveying-office-website-from-sample-projects-quote-requests |
| atlas_refs | fam:engineering;pack:engineering;ind:isic-7110;arch:A1;geo:ir |
| persona / market / languages | surveying office owner / geo:ir / fa;en;ar |
| stage / intent | solution / commercial |
| keyword_fa | دفتر نقشه برداری |
| solution / tiers | sol:engineering-office / T1;T2;T3 |
| claim_status | available |
| capabilities | cap:site_seo;cap:forms_leads |
| cta / priority | demo / P0 |
| notes | the surveying office is the first live proof site (roadmap wave 0) |

## Reader and problem
Owner of a surveying office that lives on referrals: "Clients only know us through one old contractor."

## Outline (H2)
1. کارفرمای شما دنبال چه می‌گردد؟
2. خدمات را با زبان کارفرما بنویسید (UTM map for title deed, topography, setting out, subdivision, as-built, monitoring)
3. نمونه پروژه: مهم‌ترین بخش سایت (with client privacy)
4. اعتماد: مجوز، تجهیزات و تیم
5. درخواست قیمت را ساده کنید (what to write in the message)
6. پیدا شدن در جست‌وجو و نقشه (short; art:0054 goes deeper)
7. چک‌لیست
8. کاربافت برای دفتر نقشه‌برداری (only Karbaft section)
9. قدم بعدی

## Key points
- Start from the client's problem ("I need a map for the deed"), not the technical term.
- Sample projects are the advertisement; publish no owner names, plot numbers or exact coordinates.
- Quote requests: list the five facts you need; promise and keep a reply time.

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| Engineering starter pack: home, services, projects, about, contact, FAQ, form | feat:fleet.packs; packs/engineering/pack.json (projects page is text + cards; gallery block added by hand) |
| Gallery and image-text sections can be added | feat:site.blocks |
| Images resized, location metadata stripped | feat:media.image-variants |
| Form has fixed fields name, mobile, message | feat:forms.lead-form (limit stated in the draft) |
| Consent tick on the compact form variant | feat:forms.consent |
| Requests listed with status and source page | feat:leads.inbox |
| Alert in Bale or SMS on each new request | feat:leads.owner-alert |
| No file upload in forms (stated as a limit) | feat:forms.file-upload is `coming`: stated only as "not possible yet" |

Not used: feat:cad.editor (off in production builds); Neshan profile (feat:provider.neshan is `vision`: the draft says register in domestic maps yourself).

## Facts to re-check at writing time
- Which licence the office holds and what may be published (سازمان نظام مهندسی ساختمان, سازمان نقشه‌برداری کشور rating). Founder to confirm with the surveying office.
- Service names and the offices that request UTM maps (ثبت اسناد) — confirm wording with a licensed surveyor.
- Row note: "first live proof site". Is the surveying office's site live on Karbaft? The draft makes no such claim; founder to decide whether to mention it.

## Internal links
- karbaft.ir: /contact. /demo has no engineering demo listed today; do not link to one.
- Articles: art:0054 (how clients find a surveying office in search and maps), art:0532 (no inquiry lost), art:0361 (Bale or SMS alert on a new lead), art:0359 (consent).

## CTA
demo: ask for a sample of your office's site through /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (49 chars): سایت دفتر نقشه‌برداری: نمونه پروژه و درخواست قیمت
- Meta description (131 chars): دفتر نقشه‌برداری برای اینکه کارفرمای تازه پیدا کند، در سایتش چه بگذارد: خدمات، نمونه پروژه، مجوزها و یک راه روشن برای درخواست قیمت.
- Slug: surveying-office-website-from-sample-projects-quote-requests

## FAQ candidates
- قیمت نقشه‌برداری را در سایت بنویسیم؟
- چند نمونه پروژه کافی است؟
- کارفرما می‌تواند سند را از راه سایت بفرستد؟ (not yet)

## Do not say
- No ranking promises; no claim that Karbaft manages the Neshan or other map profile.
- No CAD or survey computation features.
- No real client names or plot data.
