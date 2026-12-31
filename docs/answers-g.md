# G's answers

What the session G answered, newest first. G reads everything outside the kernel; `F` alone says yes to the kernel. An answer is a
reading, not the founder's approval of a merge. M = seen in the code, J = judgement, ~ = a guess. G runs nothing: what only a run can
show is said. Older answers below are shortened to what a maker still needs.

## 2026-12-31 · The note of a version, second commit

About: `2ddbbd0a1`, on `f10f9f5c8` · for 5 and 13

**رأی: بله.** هر دو همان است که منظورم بود.

- بعد از ادغام (M): هیچ اسکریپت یا CI هنوز `check-release-note closed` را خودکار صدا نمی‌زند. جای خوبش کنار بررسی یادداشت، پیش از
  ساختن تگ است (J).

## 2026-12-31 · The note of a version may be a folder

About: `f10f9f5c8` · for 5 and 13

**رأی: بله، بدون شرط.**

- نسخه‌های قدیمی همان صفحه را دارند؛ فایل بدشکل صفحه و شروع برنامه را نمی‌خواباند؛ تست‌ها ضعیف‌تر نشده‌اند (M).
- ترتیب به نام فایل است، پس تکهٔ تازه همیشه آخر نمی‌آید (M).
- دو نکتهٔ «بعد از ادغام» در `2ddbbd0a1` انجام شد.

## 2026-12-31 · The queries of crm and appointments, and the engine

About: dev `97fed9c5` · for 5, F and the makers

The whole list, in English: branch `claude/crm-booking-queries`, `docs/operations/2026-12-31-crm-booking-queries.md`.

| module | all | now | side table | waits |
|---|---|---|---|---|
| crm | 110 | 30 | 11 | 69 |
| appointments | 60 | 35 | 11 | 14 |

**F's two corrections go before my text:** no trait is needed, a shared function takes `&mut Records<'_>`; and the last set of each module
deletes the old form, until then the module is not "done".

Four traps for every set (M):

- `COALESCE(state,'draft')` با `eq` یکی نیست: ردیفِ بدون `state` گم می‌شود. صافی در Rust باشد.
- `find` دادهٔ خراب را `null` می‌دهد، ولی `fetch` امروز خطا می‌دهد؛ همان خطا بماند.
- اگر صافی در Rust است، `LIMIT` بعد از صافی بیاید.
- `closed` همهٔ کسب‌وکارها و مخاطب‌ها را می‌خواند؛ پیش از عوض شدن اندازه گرفته شود.

Engine: ماژولی مثل بقیه نیست. SQL جدول‌های خودش پشت یک در بماند؛ ~۱۷ پرس‌وجویش به جدول‌های هسته و دو خواندنِ
`server/proactive.rs` از جدول‌های آن، از درِ صاحبشان بگذرند (J). تصمیم با F است.

## 2026-12-31 · What the 17 rows of LEAVES.md wait for

About: dev `e5219b721` · for 5 and F

هیچ ردیفی امروز کامل نمی‌تواند برود. «خط» یعنی همهٔ خط‌های فایل‌هایی که به آن چیز نیاز دارند؛ عددها هم‌پوشانی دارند. SQL جداست.

| # | چه چیزی نیست | ردیف | خط |
|---|---|---|---|
| 1 | قرارداد برنامهٔ مشترک: ردیفی نام‌های ردیف دیگر را از درِ اعلام‌شده صدا بزند | 9 | 40,300 |
| 2 | تنظیمات در sdk | 10 | ~16,100 |
| 3 | نشانی‌ای که می‌نویسد (POST، PUT، DELETE) | 12 | ~13,400 |
| 4 | پاسخِ داده (JSON) | 13 | ~9,200 |
| 5 | اجرای فرمان دیگر از کار یا فرمان | ~7 | ~9,000 |
| 6 | ارائه‌دهنده با پاسخ فوری | 6 | ~8,900 |
| 7 | سقف و شمارنده | 8 | ~7,300 |
| 8 | پیشنهاد و صندوق | 3 | ~7,300 |
| 9 | مشتریِ واردشده به‌عنوان `Who` | 2 | ~5,900 |
| 10 | فایل و متن خام، آپلود | 7 | ~5,600 |
| 11 | خواندنِ نام‌دار از ماژول دیگر | 6 | ~4,700 |
| 12 | کار پس‌زمینه با حافظه | 5 | ~3,600 |
| 13 | کلید یا دستگاه به‌عنوان `Who` | 3 | ~2,000 |
| 14 | شمارش بدون رویداد | 1 | ~1,900 |
| 15 | تغییر صفحه هنگام خروج | 4 | ~1,600 |
| 16 | کوکی و نشست | 2 | ~1,400 |

F has made eight steps of it; the steps go before this table.

## 2026-12-31 · `karb status` counts failed run-once jobs

About: `a0a65f5b5` · for 5 and provision-fixes

**رأی: بله، با یک تعمیر.** وقتی این فایل نوشته شد، شاخه هنوز همان نسخه بود.

- **پیش از ادغام (M):** کارِ ماژولِ خاموش با `status = 'failed'` و `last_outcome = 'skipped'` تمام می‌شود (`once.rs:335-355`،
  `jobs_once.rs:354`)، پس سایت سالم تا ۲۴ ساعت `degraded` می‌شود. `skipped` جدا شمرده شود و سطح را بالا نبرد، با یک تست. جملهٔ
  «used up their attempts» هم درست شود.
- چیز شخصی در خروجی ندیدم؛ v0.18.35 جدول را دارد (M).
- بعد (J): `last_outcome` کنار نام فرمان بیاید.

## 2026-12-31 · The visit sources page from its document

About: `793ddd2be` · for 5 and cell-design

**رأی: بله، بدون شرط.** متنِ حق در `views.rs` درست شد.

- بعد: با بیش از ۲۰۰ منبع، جمعِ هر نوع کم نشان داده می‌شود (خطای قدیمی، M). سرور روی همهٔ ردیف‌ها جمع بزند.
- دو خواندنِ دیگر بازدید (overview و live) هنوز `"signed in"` می‌گویند، ولی مسیرشان `analytics:read` می‌خواهد (M).

## 2026-12-31 · The modules' 14 public pages take the way of addresses

About: `0d6cec6c8` · for 5 and mcp. Later commits of the branch are not read.

**رأی: بله، با یک تعمیر.** به ۱۴ صفحهٔ امروز آسیبی نمی‌زند؛ صفحهٔ بعدی را گرفتار می‌کند. در `server/module_pages.rs` (M):

1. `head` همیشه `false` است؛ `Method` هم در `Asked` بیاید. `forms_closed` یا پر شود یا نوشته شود که برای صفحه پر نمی‌شود.
2. `at.private` برای صفحه نادیده می‌ماند؛ شرط بشود `at.private || page.path.contains("{token}")`.

`docs/guides/new-karb.md:177` هنوز `m.public_page` را یاد می‌دهد.
