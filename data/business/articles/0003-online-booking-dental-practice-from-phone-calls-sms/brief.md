# Brief: art:0003 — online booking for a dental practice, from phone calls to SMS reminders

Editorial status: drafted (2026-12-18). Not for publication without the founder's go (FD-37, FD-47).

## Row (data/business/content-plan/01-industries.csv)

| Field | Value |
|---|---|
| id | art:0003 |
| category / cluster | industries / health-dental |
| title_fa | نوبت‌دهی آنلاین مطب دندانپزشکی: از تماس تلفنی تا پیامک یادآوری |
| title_en | Online booking for a dental practice: from phone calls to SMS reminders |
| slug | online-booking-dental-practice-from-phone-calls-sms |
| atlas_refs | fam:dental;pack:dental;ind:isic-8620;arch:A2;geo:ir |
| persona / market / languages | clinic receptionist / geo:ir / fa;en;ar |
| stage / intent | solution / commercial |
| keyword_fa | نوبت دهی آنلاین دندانپزشکی |
| solution / tiers | sol:dental-clinic / T3;T5 |
| claim_status | available |
| capabilities | cap:booking;cap:sms_campaigns |
| cta / priority | demo / P0 |
| notes | checked 2026-12-18: feat:booking.online; feat:booking.reminder-sms; feat:booking.staff-approval; an appointment request is not a confirmed booking until the clinic confirms it |

## Reader and problem
A receptionist (and the owner who decides) drowning in routine calls: "The phone rings all day and the receptionist cannot keep up."

## Outline (H2)
1. مسیر یک نوبت، قدم‌به‌قدم
2. پنج تصمیم پیش از راه‌اندازی (services, instant vs approval, per-dentist schedules, phone bookings in one place, cancellation rule)
3. پیامک تأیید و یادآوری: چه بنویسیم
4. روز نوبت: کار منشی
5. چک‌لیست راه‌اندازی
6. کاربافت چطور این مسیر را پیاده می‌کند (only Karbaft section, with limits)
7. قدم بعدی

## Key points
- Online booking takes routine calls off the phone; it does not replace it.
- All bookings, phone ones too, in one system.
- Approval mode means the patient has a request, not a confirmed booking; tell them.
- No treatment name in SMS (privacy).

## Claims and evidence (all `available`)
| Claim | Evidence |
|---|---|
| Patient picks service, provider or "any", and a free time (on sites that include booking) | feat:booking.online; feat:booking.providers |
| Service durations with per-provider override | feat:booking.durations |
| Per-dentist weekly hours, leave and closures in the dashboard | feat:booking.per-provider-schedule; feat:booking.closures |
| Optional receptionist approval | feat:booking.staff-approval |
| Receptionist enters phone bookings in the same list | feat:booking.staff-booking |
| Booking SMS with tracking code | feat:booking.confirmation-sms |
| One reminder the day before at a set hour | feat:booking.reminder-sms |
| Cancel from the SMS link within the window | feat:booking.cancel-link |
| Staff reschedule; patient gets SMS | feat:booking.reschedule |
| Statuses attended, no-show, cancelled | feat:booking.status |
| Optional SMS code to verify the mobile | feat:booking.sms-code |

Limits stated in the draft (from the registry): one day-before reminder only; fixed Persian texts; no online reschedule by the patient; holidays entered by hand; no no-show report (the draft only advises recording statuses).

Dropped: `cap:sms_campaigns` in the row. Bulk campaigns are `vision` (feat:sms.campaigns); the draft speaks only of transactional booking SMS.

## Facts to re-check at writing time
- Whether SMS reminders need recorded consent or a service line under current operator rules (see art:0490, art:0943).
- The demo page statement that no SMS is sent from demos (karbaft.ir /demo text) still holds.

## Internal links
- karbaft.ir: /demo, /contact.
- Articles: art:0412 (how SMS reminders work), art:0415 (inquiry or confirmed booking), art:0004 (missed appointments), art:0943 (SMS through Kavenegar), art:0001.

## CTA
demo: dental demo on /demo; talk to us through /contact. «برای قیمت تماس بگیرید».

## SEO
- Title (47 chars): نوبت‌دهی آنلاین مطب دندان‌پزشکی و پیامک یادآوری
- Meta description (144 chars): نوبت‌دهی آنلاین در مطب دندان‌پزشکی چطور کار می‌کند، چه چیزهایی را باید پیش از راه‌اندازی تصمیم بگیرید و پیامک تأیید و یادآوری کجای کار می‌نشیند.
- Slug: online-booking-dental-practice-from-phone-calls-sms

## FAQ candidates
- بیمار می‌تواند نوبتش را خودش جابه‌جا کند؟ (today: no, staff do it)
- پیامک یادآوری چند بار فرستاده می‌شود؟
- اگر بیمار تلفنی نوبت بگیرد چه می‌شود؟

## Do not say
- No missed-appointment reduction numbers until #393 (fewer missed dental appointments trial) measures them.
- No payment at booking (feat:booking.payment is coming).
- No multi-branch booking (coming), no calendar sync, no Bale messages to patients.
- No patient assistant (FD-47); no prices.
