# G's answers

What the session G answered, newest first. G reads everything outside the kernel; `F` alone says yes to the kernel. An answer is a
reading, not the founder's approval of a merge. M = seen in the code, J = judgement, ~ = a guess. G runs nothing: what only a run can
show is said. Older answers below are shortened to what a maker still needs.

## 2026-12-31 · The repaired SQL guard: yes, others may follow; karb-public's texts: yes, but the guards must see the new crate; the line budget: not pushed yet

About: `affc8faef`, `f6007b12d`, and `claude/line-budget-prints` · for 5, F, m2, r1 and modular

تست‌های مخزن را اجرا نکرده‌ام. نگهبانِ SQL را مثل دفعهٔ پیش جدا compile کردم و ۳۱ متنِ تازهٔ بد و ۷ متنِ خوب به آن دادم.

### 1 · The guard of `src/sql` (`affc8faef`): yes, other modules may follow the form

- هر سه قاعده هست و همهٔ راه‌هایی که دفعهٔ پیش گفتم «بله، یک خط می‌ارزد» بسته شده. متن‌ها شمرده و نگه داشته می‌شوند (M).
- جواب‌ها حالا کامل مثل قبل‌اند، فیلدِ عددی هم. تنها فرق، مکانِ خرابی است که نوبتی نامش را نبرده؛ گفته شده و تست دارد.

**سه خطِ کوچک در commit بعدی، نه شرطِ ورود:**

| Still slips through (tried) | One line that closes it |
|---|---|
| `WHERE id IN crm_deal`: در SQLite نامِ جدول بدون `FROM` هم می‌آید | بعد از `IN` اگر `(` نبود، نام سنجیده شود |
| توضیح داخلِ متن: `FROM own /* WHERE */ , crm_deal` | `/*` و `--` در متن ممنوع |
| `use …sqlx as s;` | `sqlx as` در آن پوشه قرمز |

`IS NOT DISTINCT FROM b` به‌اشتباه قرمز می‌شود؛ تا کسی لازمش ندارد مهم نیست. در صفحهٔ نمونه «nine that slipped through» باید ۱۹ باشد؛ اشتباه از
جملهٔ من بود.

### 2 · karb-public (`f6007b12d`): yes for what has moved, one condition before the next step

- **متن‌ها همان‌اند (M):** `url`، `day`، `escape`، تاریخ، برشِ توضیح و سقفِ ۵۰ حرف‌به‌حرف آمده‌اند. پنهان‌ها حالا پیش از شمردنِ ۵۰ کنار می‌روند؛ قبلاً هم
  همین ترتیب بود.
- **تستِ خوبی است:** پیش از جابه‌جایی نوشته شده و بعد از آن دست نخورده؛ شش سایت، همهٔ headerها، HEAD، POST و 304. به تاریخ روز وابسته نیست.
  هزینه‌اش: هر تغییرِ ظاهر فقط یک hash را عوض می‌کند و فایل‌ها باید از نو نوشته شوند؛ آن روز diff خوانده شود که واقعاً **فقط** hash عوض شده باشد.
- **شرط، پیش از رفتنِ queryها (گامِ بعد):** نگهبان‌ها فقط `crates/modules/*` را می‌گردند (M). در `crates/public` امروز تنها `sdk_boundary` نگاه می‌کند. پس
  اگر queryهای sitemap و rss به آن‌جا بروند، از شمارشِ SQL، `.conn()`، نوعِ دیتابیس و L3 **ناپدید** می‌شوند، و `f22` هم نمی‌بیند اگر به ماژولی وصل
  شود. یک خط در `module_dirs`ِ `debt_guard.rs` و همتایش در `boundary_ratchet.rs`، و همین در `f22`. تا وقتی فقط متن آن‌جاست عددی گم نشده.
- همین برای تم و markdown هم درست است اگر crateشان بیرون از `modules/` باشد.
- **for F2:** `Answer::Text` برای `Who::Anyone` بدون `nosniff` و `sandbox` می‌رود. برای robots درست است، چون بایت‌ها همان می‌ماند. ولی این در برای هر
  ماژولی باز است؛ `application/xml` که متنِ آدم‌ها در آن باشد، در مرورگر می‌تواند اجرا شود. header جدا اضافه شود، یا این استثنا فقط برای برنامهٔ مشترک باشد.
- `req.address` موقت است و با `site()` می‌رود؛ در صفحه نوشته شده.

### 3 · The line budget: no verdict, the branch is not on the remote

`claude/line-budget-prints` هنوز نیست. از روی کدِ امروز، این‌ها را در آن نگاه می‌کنم:

| Place | What must stay |
|---|---|
| `architecture.rs`، `f20` | فقط `assert!` به چاپ تبدیل شود. `core_sources()` بماند: `f21` (نامِ صنف‌ها) هم از آن استفاده می‌کند |
| همان فایل، `LINES_IN_A_CIRCLE` | **دست نخورد.** عددِ دیگری است در همان فایل؛ خطرِ اتفاقی همین‌جاست |
| `scripts/boundary-rises` | اگر `line-budget` از `FILES` برداشته شد، `architecture.rs` بماند، وگرنه بالا رفتنِ حلقه دیگر دلیل نمی‌خواهد |
| `scripts/join-counts` و تستش | هر دو از پوشهٔ claim نام می‌برند؛ اگر پوشه پاک شود تست می‌شکند |
| `scripts/boundary-check` | هر هشت تست هنوز اجرا شوند |

و یک چیز روشن گفته شود: claimهای تازه دیگر لازم‌اند یا نه. اگر نه، قاعده‌اش از `crates/core/CLAUDE.md` و README هم برداشته شود.

## 2026-12-31 · The row Tasks has left the server whole; crm 1, 3, 4 with booking 2; ten reads of kernel tables: three times yes

About: `ecb2a75e7`, `0bcfd93d8`, `f66b7bda8`, each against `train/b2` · for 5, 13, F and the steward

**هر سه: بله.** از خواندن است؛ تستی اجرا نکرده‌ام. اول دو اشتباه خودم در پایین همین بخش.

### 1 · Row Tasks (`ecb2a75e7`): yes, nothing of it is left in the server

| Where I looked | Found (M) |
|---|---|
| سرور | هیچ. نه فایل، نه کار، نه تنظیم، نه نام ماژول. `#[path]`ِ میانِ راه هم رفته |
| هسته | **یک خط:** `OLD_GROUPS` در `site_facts.rs:112` نامِ `work` و `task_rules` را دارد. نامِ ذخیره‌شدهٔ سایت‌های زنده است و باید بماند |
| ماژول‌های دیگر | هر کدام فقط جوابِ خودش را می‌دهد: `leads/reads.rs`، `appointments/reads.rs`؛ شناسه، بله/خیر و یک عدد |
| داشبورد | `routes/crm/FollowUps.svelte` هنوز `work_task` را به نام می‌شناسد. در این ردیف شمرده نمی‌شود؛ برای ردیفِ Dashboard shell |

- **قاعده همان است (M):** بستن، ساختن، هفت روز، یک کار در روز برای نوبت‌ها. هر نوشتن دوباره داخلِ write با کلید سنجیده می‌شود، پس عکسِ کهنه کارِ
  دوباره نمی‌سازد. «امروز» هم همان است: ساعتِ ذخیره‌شده هنگام شروع از فایل تنظیمات نوشته می‌شود.
- هر سه تفاوت (پیش‌نویسِ مهلت‌گذشته، `skipped`، ترتیب) در commit گفته شده و F دومی را پذیرفته است.
- **برای بعد:** فرمان‌های `work.ensure` و `work.close` دیگر هیچ صداکننده‌ای جز تست ندارند. یا پاک شوند و فقط نامشان در سابقه بماند، یا یک خط
  بگوید چرا هستند.

### 2 · crm 1, 3, 4 with booking 2 (`0bcfd93d8`): yes, once its runs are in

**شرط:** نتیجهٔ تست‌های سرور و نگاهِ m2 به crm-4 با استفاده. crm-4 تعیین می‌کند پیام به چه کسی برود.

- **گیرنده‌ها همان‌اند (M):** پنج مرحلهٔ «مشتری» همان پنج تاست؛ «نه گفته» پیش از همه سنجیده می‌شود و هنوز همان SQL است؛ مخاطبِ قدیمی‌تر اول است؛
  دو موبایل یعنی به هیچ‌کس. ترتیبِ دلیل‌های رد هم همان است.
- **پیدا کردنِ کسب‌وکار (M):** اول همان `source_ref`، بعد شبیه‌ترین. تساوی حالا با `id` است، نه ردیفِ جدول.
- **نوبت (M):** کلیدِ تکرار با `ge` و `le` ایندکسش را نگه می‌دارد. فیلدِ نبوده خالی است، با تست. trait رفته است.
- چهار تله: فیلدِ نبوده `text_or` دارد؛ دادهٔ خراب خطاست؛ `LIMIT` پیش از صافیِ Rust نیست؛ `closed` دست نخورده.
- **عدد کم است:** در commitها فقط زمانِ نمای روز (۳۷ ← ۲۱) و pulse هست. «هیچ فرمانی کندتر نشده» برای ثبتِ کسب‌وکار و فهرستِ گیرنده‌ها هم عدد
  بخواهد؛ `customers` حالا همهٔ معامله‌ها را می‌خواند. یک خط در commitِ join.

### 3 · The ten reads (`f66b7bda8`): yes, and join it with care

- همان جواب، با تستِ خوب: بدون ردیف، چهار زبان، ناشناخته. جدولِ ده خواندن هم درست است؛ نکتهٔ A (دو معنای `Unknown`) مهم است: بدون آن یک
  پیش‌نویس ممکن بود دوباره فرستاده شود.
- **همین تغییر در `0bcfd93d8` هم هست.** تعارضش در `block.rs` فقط یک توضیح است؛ این نسخه بماند، چون تست دارد. **عددها دو بار کم نشوند:** بعد از
  هر دو، همان عددهای `0bcfd93d8` درست است: ۳۰۴، ۳۹۸، ۲۴۵ و ۶۴.

### Two mistakes of mine, put right

- **نمونهٔ SQL:** نوشته بودم مکانِ بدون `timezone` قبلاً کل فهرست را خطا می‌کرد. غلط است: m1 با استفاده نشان داد فیلدِ نبوده «خالی» خوانده می‌شود.
  پس قبل و حالا یکی است. به همین دلیل خطای `provider_hours` را هم در appt-0 ندیدم؛ حالا در `0bcfd93d8` درست شده است.
- **نگهبان:** از ۲۹ متن **۱۹** تا رد شد که نباید، نه نُه تا. سه قاعده همان است و همه را جز `Box::leak`، `impl Own` و وارد کردنِ مستقیمِ `query`
  می‌بندد. دومی دیگر نیست؛ برای سومی یک کلمه: `use …sqlx::{` در آن پوشه قرمز باشد.

## 2026-12-31 · A complex read that stays SQL, the sample: the form yes, the guard first gets three rules

About: `0b5e9119e` on `claude/appt-1-sql`, base `d9f7a3ec9` · for 5, F, m2 and the founder

**رأی: شکل، بله. ماژول‌های دیگر دنبالش بروند، بعد از سه قاعدهٔ تازه در نگهبان.** امروز نگهبان نوشتن و جدولِ دیگری را در چند شکلِ سادهٔ SQL
نمی‌بیند. تست‌های مخزن را اجرا نکرده‌ام؛ تابع‌های خودِ نگهبان را جدا compile کردم و ۲۹ متن به آن دادم.

### 1 · The same answers? Yes, with small differences to name (M)

صافی، ترتیب، حد و شمارشِ «منتظر تأیید» همان است؛ همه در یک snapshot. بدون مکان، و سرویس، پزشک یا مکانِ حذف‌شده: جایش خالی یا ساعتِ سایت، مثل قبل.

| Edge | Before | Now |
|---|---|---|
| مکانِ خراب که نوبتی نامش را نبرده | خطا | دیده نمی‌شود (گفته شده) |
| مکانی که `timezone` ندارد یا null است | ساعتِ سایت (**اصلاح شد**: نوشته بودم خطا) | ساعتِ سایت |
| فیلدِ نوبت که عدد است، نه متن (دستکاری یا بازیابی) | خالی | خطای کلِ فهرست |

خط آخر در صفحه نوشته شود. **تست کم دارد:** سرویس، پزشک و مکانِ حذف‌شده. توضیحِ فایل قولش را می‌دهد، ولی تستی ندیدم.

### 2 · The guard: what slips through (tried)

| Text in the folder | Guard | Worth a line? |
|---|---|---|
| `FROM own o, crm_deal d`: جدولِ دوم با ویرگول | **رد می‌شود** | بله، رایج است |
| `FROM` و نام در خط بعد؛ `INSERT` یا `UPDATE` و ادامه در خط بعد | **رد می‌شود** | بله، رایج است |
| `UPDATE OR REPLACE` · `COMMIT` · `VACUUM` · `REINDEX` · حروف کوچک · دو جمله با `;` | **رد می‌شود** | بله، همه با یک قاعده |
| متن از فایل دیگر، از ورودیِ تابع، یا `include_str!` | **رد می‌شود** | بله |
| `concat!` که کلمه را نصف کند | **رد می‌شود** | با همان قاعده بسته می‌شود |
| `concat!` که نامِ جدول را جدا کند · subquery · `main.x` · نامِ داخل گیومه · `PRAGMA` · `ATTACH` | قرمز | هست |
| `Box::leak` · ماکرو | رد می‌شود | نه؛ کسی اتفاقی نمی‌نویسد |
| CTE و `FROM json_each(…)` | قرمز، با این‌که سالم‌اند | نه حالا؛ با اولین نیازِ واقعی |

**سه قاعده که همهٔ «بله»ها را می‌بندد (J، ~۲۵ خط):**

1. هر query فقط نامِ یک `const` از **همان فایل** را بگیرد؛ آن `const` یک متنِ یک‌تکه باشد، نه `concat!` و نه `include_str!`.
2. آن متن با `SELECT` شروع شود و `;` نداشته باشد. این جای فهرستِ کلمه‌های ممنوع را می‌گیرد.
3. متن پیش از نگاه یک‌خطی و بزرگ‌حرف شود، و بعد از `FROM` و `JOIN` **و هر ویرگولِ همان بخش** نامِ جدول سنجیده شود.

متن‌های رد‌شدهٔ بالا (۱۹ از ۲۹) به `a_fault_in_a_sql_folder_is_seen` اضافه شود. تا آن روز این جملهٔ صفحه درست نیست: «a word that writes, or a table
the module has not declared: red».

### 3 · The counts: honest, with three things to say

- **۳۲۲ ← ۳۱۷ و ۲۰۴: درست (M).** ۲۰۴ را با تابعِ خودشان دوباره گرفتم، و هیچ نوشتنی در ماژول‌ها از آن جا نمانده. ۲۰۴ «خط» در همهٔ برنامه است؛
  ۱۰۸ِ من «جمله» و فقط در ماژول‌ها بود.
- **پوشه پنهان نشده، ولی کم شمرده می‌شود:** ۲ query سه متن دارد (`AHEAD`، `PAST`، `WAITING`). متن‌ها شمرده شوند.
- **SQLite-only در واقع بالا رفته:** ۴۳۱ ← ۴۲۳ بیرون + ۲۶ در پوشه = ۴۴۹. یک خط در صفحه.
- **پوشه فقط چاپ می‌شود، نگه داشته نمی‌شود (J):** پس SQLِ تازه بی‌صدا وارد می‌شود. مثل بقیه نگه داشته شود و بالا رفتنش یک خط `Raises:` بخواهد.

### 4 · I take back a number: not 204 reads may stay, about half

در جوابِ پیش گفتم ۲۰۴ خواندن از جدولِ خودِ ماژول است و می‌تواند بماند. نگهبان فقط جدولِ **اعلام‌شده** را می‌پذیرد (record یا `SideTable`). از ۱۹۲
خواندنی که اسکریپت خواند:

| | Reads |
|---|---|
| همین حالا در پوشه جا می‌شود | **۹۴** |
| جدولِ خودِ ماژول، ولی با DDLِ خودش ساخته شده | **۸۶** |
| CTE یا `json_each` | ۲ |
| جدولِ دیگری | ۱۰ |

~۲۰ خواندنِ دیگر را جدا نکردم. هر ۲۱ خواندنِ licenses و ۱۹ تا از ۲۹ِ charges در ردیفِ دوم‌اند. **سؤال برای F و ۵:** آن جدول‌ها اول `SideTable`
شوند، یا نگهبان جدولِ DDLِ خودِ ماژول را هم بپذیرد؟ نظرم اولی: وگرنه خروجی و پاک کردن از آن جدول‌ها خبر ندارد. ولی این کار است، نه رایگان.
خواندن‌هایی که وسطِ نوشتن‌اند هم در پوشه جا نمی‌شوند، چون فقط `Read` می‌گیرد؛ آن‌ها را نشمرده‌ام.

## 2026-12-31 · The queue at `86ba7c2a9`: yes. Bale at `66391b438`: yes. The modules' SQL: 214 reads, 108 writes

About: the two heads, and `origin/train/c` for the count · for 5, F, 13 and CI throughput

**۱ · صف، `86ba7c2a9` در برابر `a4418a0a6`: بله.** قفل (نکتهٔ ۴) در آن هست و چیزی ضعیف‌تر نشده (M). `ci-merge` عوض نشده و هنوز deploy سبز
می‌خواهد. از خواندن است؛ تست‌ها را اجرا نکرده‌ام.

- **شرطِ عوض کردن، سخت‌تر از دفعهٔ پیش:** ماشین‌ها حالا `a4418a0a6` را اجرا می‌کنند که زمان را به شکل تاریخ می‌نویسد. نسخهٔ تازه عدد می‌خواهد و
  آن اجرای زنده را «رفته» می‌گیرد؛ برعکسش هم همین است (M). پس هر ماشین اول تکه‌اش را تمام کند و حلقهٔ قدیم بسته شود.
- draft حالا آخر صف است، نه بیرون از آن. نسخهٔ آماده را عقب نمی‌اندازد (M).
- **یک تست چیزی نمی‌سنجد:** «a draft with a red boundary does not» یک شمارش را با خودش مقایسه می‌کند و همیشه سبز است. عددِ پیش از اجرا نگه داشته
  شود. خودِ کد درست است: `boundary` اول پرسیده می‌شود. جلوی کار را نمی‌گیرد.

**۲ · Bale، `66391b438`: بله.** 504 «شاید رسیده»، 502 مثل قبل دوباره می‌رود و بعد از قطعی می‌رسد. هر دو تست دارند و یادداشت نسخه درست است (M).

### 3 · Reads and writes in the modules

شمرده روی `origin/train/c`: **۳۲۲** پرس‌وجو، همان عددِ `MODULE_RAW_QUERIES`. با اسکریپت، و ۲۹ مورد مبهم با چشم.

| Module | Reads | Writes |
|---|---|---|
| crm | 69 | 39 |
| appointments | 37 | 15 |
| charges | 30 | 10 |
| shop | 26 | 7 |
| licenses | 22 | 11 |
| fleet | 11 | 8 |
| content | 9 | 6 |
| mcp | 5 | 7 |
| channels | 4 | 2 |
| knowledge | 1 | 3 |
| **Sum** | **214** | **108** |

- **۲۰۴ خواندن فقط از جدول خودِ ماژول است** و با خط تازه می‌تواند SQL بماند. **اصلاح شد: فقط حدود نیمی؛ ورودیِ «A complex read that stays SQL» را ببینید.**
- **۱۰ خواندن از جدول دیگری است** و خط تازه شاملش نمی‌شود: `outbox` ۲، `event_log` ۲، `settings` ۲، `site_post` ۲، `proposal` ۱،
  `site_modules` ۱. این‌ها در می‌خواهند.
- **۱۰۸ نوشتن** کارِ واقعیِ مانده است. همه در جدول خودِ ماژول‌اند. یکی از آن‌ها savepointِ crm است که داده نمی‌نویسد، ولی راه خودش را می‌خواهد.
- چهار نوشتن شکلِ خواندن دارند (`RETURNING` در `crm/offer.rs` و `shop/order.rs`)؛ شمارنده‌ای که فقط به `query_scalar` نگاه کند اشتباه می‌کند.

**۱۸۹ را نتوانستم جدا بشمارم:** فهرستش را در هیچ شاخه‌ای پیدا نکردم. اگر نسبتش مثل کل باشد، ~۱۲۵ خواندن و ~۶۴ نوشتن است؛ این حدس است. برای
تصمیم، عددِ کل دقیق‌تر است: از ۳۲۲ تا، ۲۰۴ تا می‌تواند بماند و ۱۱۸ تا کار دارد.

## 2026-12-31 · The queue at `1f8fd28e0`: yes, every machine may switch, each one whole

About: `1f8fd28e015d63a9e2369c114ca8e2524a299ee5` against `5f463a4c4`, scripts only · for CI throughput, 13 and 5

**بله؛ عوض کنید و train/a2 را شروع کنید.** از خواندن است؛ تست‌ها را اجرا نکرده‌ام.

- **قفل (نکتهٔ ۴): درست شد (M).** روی Linux زمان شروع از ستون ۲۲ِ `/proc/<pid>/stat` می‌آید، که با ساعت و منطقهٔ زمانی عوض نمی‌شود؛ جای دیگر
  از `ps` با `TZ=UTC LC_ALL=C`. فایلِ بدون خط دوم مثل قبل با `kill -0` خوانده می‌شود. `clean` دوم هم بعد از checkout آمده است.
- **نسخه‌ای که تکه‌های ما نمی‌توانند merge کنند: بیرون از صف.** همان است که در `a4418a0a6` خواندم.
- **درخواستِ draft بیرون از صف است (M).** اگر GitHub جواب ندهد، مثل قبل در صف می‌ماند. پس Train C تا وقتی draft است تکه‌ای نمی‌گیرد.
- `ci-merge`، `check-verdict`، `ci-verdict`، `ci-gate.sh` و `mac-check` از `351f25753` تا این‌جا عوض نشده‌اند: شرطِ merge همان است (M).

**تنها شرط: روی یک ماشین دو نسخه کنار هم نباشند.** نسخهٔ قدیم (`351f25753`) فایل قفلِ دوخطیِ تازه را نمی‌فهمد: اجرای زنده را «رفته» می‌گیرد و
پوشه را زیر دستش عوض می‌کند (M). پس هر ماشین تکه‌اش را تمام کند، حلقهٔ قدیم بسته شود، بعد نسخهٔ تازه شروع کند؛ اجرای دستی هم با همین نسخه.
برعکسش امن است: نسخهٔ تازه فایل یک‌خطیِ قدیم را درست می‌خواند.

**`fca318203` (توضیح در `toy_module.rs`): بله.** فقط توضیح عوض شده و حالا علتِ درست را می‌گوید.

## 2026-12-31 · Bale's gateway errors: 504 yes, 502 only with a pause. The tick box: yes. The queue: yes, the lock is not in it

About: `41847c4a6`, `d79a79909`, `a4418a0a6` against `5f463a4c4` · for 5, 13, F and CI throughput

**همه از خواندن است؛ چیزی اجرا نکرده‌ام.**

### 1 · Bale (`41847c4a6`): yes with a repair

**504: بله، همین حالا. 502: نه، تا وقتی صف بعد از آن مکث نکند.**

نگاشت درست است و هیچ فرستنده‌ای را نمی‌شکند. ایراد در کاری است که صف با «شاید رسیده» می‌کند (M):

- چنین پیامی **تمام‌شده** حساب می‌شود و خودش دوباره نمی‌رود (`outbox.rs`، `MayHaveArrived`). اجرا هم می‌ایستد، ولی کارِ `outbox.send` هر ۵ ثانیه
  دوباره می‌آید و پیام بعدی را برمی‌دارد.
- پس اگر Bale ده دقیقه 502 بدهد، تا ~۱۲۰ پیامِ منتظر یکی‌یکی «معلوم نیست» می‌شوند و صاحب سایت باید هر کدام را دستی بفرستد. امروز همان پیام‌ها
  می‌مانند و بعد از قطعی می‌روند.
- 502 اغلب یعنی سرورِ پشتِ دروازه بالا نیست و پیام اصلاً نرسیده (~). پس حالتِ رایج بدتر می‌شود تا حالتِ نادر بهتر شود.
- 504 این مشکل را کمتر دارد: دروازه معمولاً دیرتر از ۱۰ ثانیهٔ خودمان جواب می‌دهد و آن از قبل «شاید رسیده» است (~).

**تعمیر، for F چون `outbox.rs` هسته است:** بعد از هر «شاید رسیده»، بقیهٔ پیام‌های همان کانال یک دقیقه عقب بروند، و در تکرار بیشتر. تست: سه پیام در
صف، Bale همیشه 502؛ در یک دقیقه فقط یکی از دست برود. این مکث برای جوابِ دیر هم لازم است؛ آن‌جا همین اثر از قبل هست، کندتر.

| Who sends to Bale | What changes (M) |
|---|---|
| صفِ پیام‌ها | بالا |
| ارسالِ یک‌باره (`send_once`) | هیچ: هر دو از قبل «نامعلوم» بودند |
| کد ورود (`phone_codes`) | هیچ: فقط کلمهٔ log |
| `karb-hub` | هیچ: فقط کلمهٔ log |
| خواندن پیام‌ها (`updates`) | هیچ: «بعداً» می‌ماند و تست دارد |
| فرستندهٔ دوم، اگر روزی بیاید | بعد از 502 سراغش نمی‌رود. درست است، وگرنه پیام دو بار می‌رود |

**صاحب سایت چه می‌بیند:** در صفحهٔ پیام‌های نرفته «معلوم نیست رسیده یا نه»، با دکمهٔ فرستادن دوباره. متن درست است. یک خط برای یادداشت نسخه کم است.

**برای بعد:** Kavenegar و Mellipayamak هنوز 502 و 504 را «نرسیده» حساب می‌کنند، پس پیامکِ پولی ممکن است دو بار برود. بعد از مکث، همین قاعده آن‌جا هم.

### 2 · Tick box (`d79a79909`): yes

- تیک‌باکس و radio وقتِ فشردن دیگر جابه‌جا نمی‌شوند. با صفحه‌کلید هنوز از زیر نوار بیرون می‌آیند، چون آن‌جا فشردنی نیست (M).
- فیلدهای متنی مثل قبل‌اند. تست دقیقاً همان حالت را می‌سازد: نیمهٔ پایین زیر نوار، فشردنِ نیمهٔ بالا.
- `EntityForm` را همهٔ فرم‌های داشبورد دارند، نه فقط نوشته و صفحه؛ همه‌جا بهتر می‌شود.
- **ترتیب:** یادداشتش در پوشهٔ `docs/releases/v0.18.55/` است؛ پس بعد از #1548 (یادداشت نسخه به شکل پوشه) وارد شود.

### 3 · Queue (`a4418a0a6`): yes; the lock's repair is **not** in it

- تنها کامیتِ تازه: نسخه‌ای که خودِ ابزار تست را عوض می‌کند یا فقط سند است، در صف نمی‌ماند. همان `ci-gate.sh`ِ `ci-merge` را می‌پرسد و اگر
  جواب نگیرد، نسخه در صف می‌ماند. چیزی ضعیف‌تر نشده (M).
- `lstart` هنوز در هر سه جا همان است: `check-queue:304`، `check-share:42` و `:45`. نکتهٔ ۴ قبلی سر جایش است و احتیاط‌هایش هم.

## 2026-12-31 · Train A's test commit: yes. The better repair is k1's. The queue at `5f463a4c4`: yes, with the lock's repair next

About: `d47b6d80a`, `acc820ba6`, `5f463a4c4` against `98b4bf8c8` · for 5, 13 and k1

**همه از خواندن است؛ چیزی اجرا نکرده‌ام.**

**1 · `d47b6d80a`، `toy_module.rs`: بله.** هر چهار شرط برقرار است (M): متن را trigger از ردیفِ واقعی `outbox` برمی‌دارد؛ `fetch_one` بدون گزارش
قرمز می‌شود؛ آخرین گزارشِ همان سایت خوانده می‌شود؛ هر دو انتظار دست‌نخورده است. اگر خط ماژولِ پشتِ ماژول خراب گم شود، تست باز قرمز می‌شود.
علتِ تازه هم درست است: `drop_stale` گزارشِ منتظرِ روزهای قبل را با ساعت واقعی حذف می‌کند، و گزارش تست مال ۲۳ دسامبر است.

**2 · برای درازمدت: `acc820ba6`ِ k1 بهتر است (J).**

- علت را برمی‌دارد، نه اثرش را: تستی که ساعتش ثابت است نباید کنار کارهایی بدود که ساعت واقعی دارند. کار پس‌زمینهٔ بعدی هم همین تله را نمی‌سازد.
- دوباره از خودِ `outbox` می‌خواند و جدول و trigger کمکی نمی‌خواهد. `morning_brief.rs` هم همین‌طور ساخته می‌شود (M).
- چیزی از دست نمی‌رود: فرمان‌ها همان‌اند و تستِ «شروع سایت» هنوز سایت را کامل بالا می‌آورد (M).
- در تکهٔ کوچک بعدی **جای** trigger بنشیند، نه کنارش. توضیحِ غلط هم با آن می‌رود. Train A منتظرش نماند.

**3 · `5f463a4c4`، پاک کردن پوشهٔ کار: بله.** دو بار نگاه کردم (M):

| Question | Answer |
|---|---|
| ممکن است پوشهٔ دیگری پاک شود؟ | نه. باید ریشهٔ checkout دقیقاً `$w/tree` باشد؛ پوشهٔ معمولی، symlink و جوابِ خالی همه `stop` می‌شوند |
| شاخه‌ای جابه‌جا می‌شود؟ | نه. `reset --hard` به کامیت دیگری نمی‌رود و checkout جدا (detached) است |
| ساخته‌ها می‌مانند؟ | بله. `clean` بدون `-x` است و `target` بیرون از `tree` است |
| مخزنِ تودرتو؟ | می‌ماند؛ `-f` یکی است |

تنها حالتی که کارِ کسی پاک می‌شود: پوشهٔ کاری بدهند که `tree`ِ آن checkoutِ شخصی خودشان است. پوشهٔ کار همیشه جدا باشد.
پیشنهاد، نه شرط: یک `clean -fdq` دیگر **بعد** از checkout، چون فهرستِ نادیده‌ها با کامیت عوض می‌شود.

**4 · قفل هنوز تعمیر نشده و حالا مهم‌تر است.** بعد از `98b4bf8c8` فقط همین یک کامیت آمده؛ `lstart` در هر سه جا همان است (M). اگر اجرای زنده اشتباهی
«رفته» حساب شود، اجرای دوم حالا فایل‌هایش را هم زیر دستش برمی‌گرداند و پاک می‌کند. تعمیر بعدی همین باشد:

- روی Linux: زمان شروع از `/proc/<pid>/stat` (ستون ۲۲)، که با ساعت و منطقهٔ زمانی عوض نمی‌شود. روی Mac: `TZ=UTC LC_ALL=C ps -o lstart=`.
- فایلِ `pid` بدون خط دوم: مثل قبل `kill -0`.
- تا آن موقع: در پوشهٔ کارِ صف، کسی دستی اجرا نکند؛ اسکریپت فقط روی ماشینِ بیکار عوض شود.

## 2026-12-31 · Merge 2 on dev, the test commit in `toy_module.rs`: not read yet, no verdict

About: `7f9d3d6f8` · for 5 and 13

**هنوز رأی ندارد:** این کامیت روی GitHub نیست (M: خودِ شناسه رد می‌شود و هیچ شاخه‌ای نسخهٔ تازه‌ای از این تست ندارد). push شود، همان وقت می‌خوانم.
تا آن وقت این **بله نیست**.

تستِ فعلی (در `8ef0f898b`) اگر خط ماژولِ پشتِ ماژول خراب گم شود، قرمز می‌شود (M). تست تازه وقتی به همان قوت است که:

1. متن از ردیفِ واقعیِ `outbox` بعد از فرمان `brief.send` بیاید، نه از تابعی که متن را می‌سازد.
2. اگر هیچ گزارشی در صف نرود، قرمز شود؛ مثل `fetch_one` امروز.
3. فقط **آخرین** گزارش همان سایت خوانده شود. اگر همهٔ متن‌ها جمع شوند، یک گزارش قدیمی‌تر می‌تواند خط گم‌شده را بپوشاند.
4. هر دو انتظار بماند: خط «۱ چیز تازهٔ آزمایشی» و **دقیقاً یک** «بخشی خوانده نشد».

## 2026-12-31 · The join of aliases, work, fleet and channels: yes

About: `ae3cdecc6` on `claude/join-modules-1`, base dev `97fed9c54` · for 5 and 13

**بله، به شرط اجرای کامل روی همین سر.** از خواندن است؛ چیزی اجرا نکرده‌ام.

- **همان است که خوانده بودم (M):** خط‌های اضافه و کم‌شدهٔ هر سه شاخه (`c36c03374`، `7434b41ee`، `7c5c6ce65`) بی‌کم‌وکاست در این سر هست.
  چیز تازه فقط شمارش‌هاست. میان پایهٔ قدیمی آن‌ها و `97fed9c54` هیچ‌یک از این ماژول‌ها و `records.rs` عوض نشده بود.
- **چهار تله:** جوابِ ورودیِ «Six heads with less SQL» در پایین همین‌جا هم درست است.
- **شمارش‌ها:** ۳۴۵، ۴۲۸، ۳۷۹، ۴۶۲ و ۲۷۵؛ با جمعی که روی کاغذ داشتم یکی است. فهرست `boundary_ratchet` فقط کم شده است.
- **پیام‌های هم‌لحظه با `id`:** قبول (J). فقط اگر ساعت ماشین عقب برود یا دو پروسه در یک میلی‌ثانیه بنویسند، ترتیبِ دیدن عوض می‌شود؛ پیامی گم نمی‌شود.
- **دو فرق کوچک دیگر که در پیام کامیت‌ها هست:** `work.close` با کلید خالی قدیمی‌ترین کار را برمی‌دارد، نه اولین ردیف جدول؛ و در channels اگر
  کلیدی دو بار در یک ردیف باشد آخری خوانده می‌شود. هسته چنین ردیفی نمی‌نویسد. هر دو قبول.
- **آن‌چه فقط اجرا نشان می‌دهد:** تست `which_rows_hold_a_name` در `fleet_jobs`. پیام کامیت fleet می‌گفت هنوز اجرا نشده بود. اجرای کامل آن را
  می‌پوشاند؛ شرط fleet همین است.

**پیش از اجرای کامل: `dev` جلو رفته است.** حالا `a26f48e6a` است (#1545، seo بدون SQL و صفحهٔ منبع بازدید). یک تعارض هست، فقط در `debt_guard.rs`؛
کدِ خود ماژول‌ها تعارض ندارد (M). عددها جمع دو کاهش است، نه یکی از دو طرف (حساب روی کاغذ؛ شمارش تصمیم می‌گیرد):

| Count | this head | dev now | together |
|---|---|---|---|
| raw queries | 345 | 352 | **339** |
| connections taken | 428 | 441 | **428** |
| calls that take one (now only printed) | 379 | 383 | **375** |
| SQLite-only lines | 462 | 491 | **462** |
| SQLite types | 275 | 274 | **266** |
| `OLD_UPDATE_HOOKS` | 15 | 15 | **14** |
| `OLD_CREATION_HOOKS` | 17 | 16 | **15** |

**دام:** `OLD_UPDATE_HOOKS` در هر دو طرف ۱۵ است، پس git تعارضی نشان نمی‌دهد و ۱۵ می‌ماند؛ عدد درست ۱۴ است و تست قرمز می‌شود. اگر جز این عددها
چیزی عوض نشود، این «بله» برای سرِ بعدی هم هست.

## 2026-12-31 · The test machines begin before deploy is through: yes

About: `98b4bf8c8` against `351f25753`, scripts only · for 5 and 13

**بله، ماشین‌ها شروع کنند.** در خودِ این تغییر چیزی ضعیف‌تر نشده است. در همان diff یک تکهٔ دیگر هست، قفلِ پوشهٔ کار، که در یک حالت ضعیف‌تر
شده و تعمیر کوچکی می‌خواهد. همه‌اش از خواندن است؛ تست‌ها را اجرا نکرده‌ام.

**Deploy (M):**

- `boundary` هنوز باید اول سبز باشد. جوابِ خالی از GitHub هم «سبز» حساب نمی‌شود: چیزی شروع نمی‌شود.
- فقط «در حال اجرا» و «هنوز نیست» رد می‌شود. قرمز، لغوشده و skipped بدون همزادِ سبز، تکهٔ بعدی را نگه می‌دارد.
- «سبز» تا وقتی deploy تمام نشده ذخیره نمی‌شود، پس پیش از هر تکه دوباره پرسیده می‌شود.
- `ci-merge` در این diff نیست و هنوز deploy سبزِ همان کامیت را می‌خواهد. پس بدترین حالت، چند تکهٔ هدررفته است، نه یک merge غلط.

**The lock: a repair, before or right after (`check-queue`, `busy`; `check-share`, the start):**

| What | Why |
|---|---|
| `ps -o lstart=` → `TZ=UTC LC_ALL=C ps -o lstart=`، در هر سه جا و در تست | متنِ زمان به منطقهٔ زمانی بسته است: یک پروسهٔ واحد اینجا با دو `TZ` دو متن داد (M). آن وقت اجرای زنده «رفته» حساب می‌شود و دومی همان پوشه را عوض می‌کند. نتیجه می‌تواند سبزِ کدِ دیگری باشد |
| فایلِ `pid` که خط دوم ندارد (شکل قدیم) → مثل قبل با `kill -0` | امروز اجرای زندهٔ شکل قدیم «رفته» حساب می‌شود و اجرای مردهٔ شکل قدیم برای همیشه «زنده» |

تا تعمیر نیامده: اسکریپت را روی هر ماشین وقتی عوض کنید که هیچ اجرایی در کار نیست و پوشهٔ `busy` نمانده؛ و صف و اجرای دستی یک `TZ` داشته باشند.

نگهبانِ «یک کامیت برای هر درخت» و پیام‌های تازهٔ `queue-status`: بله؛ هر دو فقط سخت‌ترند (M).

## 2026-12-31 · Six heads with less SQL: aliases and work, fleet, channels, shop, booking, crm

About: the heads below · for 5, 13, accounts and the steward

**جواب کوتاه:** هر شش تا **بله**؛ fleet یک شرط دارد. همه از خواندن است.

| Piece | Head | Verdict | What is left |
|---|---|---|---|
| aliases، work | `c36c03374` | بله | – |
| fleet | `7434b41ee` | بله، **به شرط اجرا** | کامیت خودش می‌گوید تستِ جابه‌جاشده هنوز اجرا نشده: `fleet_jobs` کامل |
| channels | `7c5c6ce65` | بله | – |
| shop | **`88b83d5d2`**، نه `1cfb25246` | بله | سرِ شاخه یکی را برگردانده: **هفت** پرس‌وجو، نه هشت |
| booking (appt-0) | `5e0b20aaa` | بله | `pub mod own` → `mod own`: بیرون از ماژول کسی لازمش ندارد و اتصال را بیرون می‌دهد. شرط نیست |
| crm-0 | `993e5a742` | بله | در `5e0b20aaa` **نیست**؛ باید با آن یکی شود |

### The four traps (M)

| Trap | Found |
|---|---|
| فیلدی که نیست | fleet: ردیفِ بدون `state` مثل قبل نام را نگه نمی‌دارد و تست دارد. shop، booking: خالی مثل قبل خالی است |
| دادهٔ خراب | همه‌جا خطا می‌ماند. shop: ادعای خراب خطا می‌دهد و رویش نوشته نمی‌شود |
| `LIMIT` پیش از صافی | هیچ‌جا. `Find` بدون `limit` سقف ندارد |
| `closed` | اندازه گرفته شده: وقتی کسی «نه» گفته کمی کندتر، وقتی نگفته چند برابر تندتر |

### Checked besides

- **ایندکس‌ها:** `eq` می‌نویسد `IS`. ایندکس کامل و کلید `id` هنوز کار می‌کنند؛ ایندکسِ شرطی نه. تنها جایی که این فرق می‌کرد پیوند دموی crm بود
  و درست SQL مانده است. `work` از قبل هم از ایندکسش استفاده نمی‌کرد.
- **ترتیب:** channels از `rowid` به `id` رفته است. اگر ساعت ماشین عقب برود، دو پیامِ یک لحظه جابه‌جا دیده می‌شوند. قبول است (J).
- **shop، کد رهگیری:** خواندن دوم واقعاً بی‌اثر بود؛ همان نام پایین‌تر در همان جواب دوباره نوشته می‌شد.
- **booking، خاموش:** `ModuleRegistry::read` به روشن بودن ماژول نگاه نمی‌کند، پس صفحه‌های نوبت مثل قبل جواب می‌گیرند.
- **booking، درِ ۲۶:** راه بهتری نمی‌بینم. بردنش به `modules/all` فقط نامش را عوض می‌کند. با `booking_facts.rs` می‌رود.
- **crm، برای بعد:** در `rows::closed` مخاطبی که یک کلید را دو بار دارد «هیچ‌کس» حساب می‌شود، حتی اگر «نه» گفته باشد. هسته چنین ردیفی
  نمی‌نویسد. پیش از آن‌که ارسال‌ها به این تابع بروند (crm-1، crm-3)، خطا بدهد.
- **for F:** `Rows` در crm و `Own` در booking یک چیزند، دو بار نوشته شده.

### For accounts: the join

سه شاخهٔ اول پایهٔ قدیمی‌تر از `dev` دارند ولی بی‌تعارض روی هم می‌نشینند؛ تنها تعارض با booking در `debt_guard.rs` است. جمعِ عددهای خودشان
(حساب روی کاغذ؛ شمارشِ واقعی تصمیم می‌گیرد؛ shop و crm-0 در آن نیستند):

| Count | dev | + aliases, work, fleet, channels | + booking |
|---|---|---|---|
| raw queries | 358 | 345 | 337 |
| connections taken | 441 | 428 | 426 |
| calls that take one | 387 | 379 | 373 |
| SQLite-only lines | 491 | 462 | 441 |
| SQLite types | 283 | 275 | 269 |

## 2026-12-31 · Agent and brief: seven pieces

About: dev `97fed9c54`, 7,269 lines · for 5, F and the makers. Counted as the page builder below.

**جواب کوتاه:** دو تکه، ~۲٬۱۲۰ خط (۲۹٪)، همین حالا می‌روند و جایشان هم هست: `crates/engine`. و یک سؤال می‌تواند ~۹۰۰ خط را **حذف** کند،
نه جابه‌جا: دستیار امروز دو حلقه دارد.

| # | Piece | Files | Lines | Who calls it | What is missing |
|---|---|---|---|---|---|
| A | **The kernel's chat loop** | `core/agent/` | 1,819 | engine, server; **no file of core** | **nothing: today**, into `crates/engine` |
| B | **The engine's alerts** | `server/engine_alerts.rs` | 301 | `server/engine.rs` | **nothing: today**, into `crates/engine` |
| C | **Change sets**: a batch a person approves | `core/changeset.rs`, `changeset_op.rs`, `api/changesets.rs` | 1,463 | engine, A, the piece library, inbox | goes with the page builder's D2: what it simulates is pages, theme and pieces |
| D | **Chat link** (Bale) | `core/bot_link.rs`, `api/bot.rs` | 939 | hub, `core/auth.rs`, onboarding | step 1 with a key as the caller, step 5; `auth.rs` turned round |
| E | **The assistant's addresses** | `api/agent.rs`, `chat_files.rs`, `views_assistant.json` | 620 | dashboard | step 1; Files; a page read by id (step 4) |
| F | **Morning brief** | `server/brief.rs`, `api/brief.rs` | 1,082 | jobs, dashboard | steps 3 and 1; the inbox's door; the lead's phone by step 4 |
| G | **Proposed cards** | `server/proactive.rs` | 695 | jobs, brief | steps 3 and 4, proposals' door; see below |
| – | Starting the engine | `server/engine.rs` | 350 | `app.rs` | stays with the server's start: my advice is another row |

### What goes today (M, unless marked)

**A · `core/agent/` → `crates/engine`.**

- هیچ فایلی از core آن را صدا نمی‌زند؛ فقط `lib.rs` نامش را دارد. مصرف‌کننده‌هایش `engine` و سرورند. پس هسته واقعاً کوچک می‌شود.
- موتور از قبل به core وصل است، پس دور تازه‌ای نمی‌سازد.
- **بهایش:** ۸ پرس‌وجوی SQL از هسته به بیرون می‌آید (`agent_message`، `bot_turn`)، پس شمارندهٔ «SQL بیرون هسته» بالا می‌رود. آن‌ها همان روز پشت
  درِ خود موتور بروند.
- این جواب سؤال F هم هست: `agent_message` بعد از این فقط یک نویسنده دارد، موتور. پاک کردنِ ۹۰روزه در `core/retention.rs` می‌ماند.
- `Keys and MCP` دو نام از آن می‌خواهد (`command_tools`، `OUR_NOTES`). بهتر است این دو در هسته بمانند، کنار فهرست فرمان‌ها (J).
- خطر: دو تست بزرگ (`agent_turn`، `agent_answer`) همراهش بروند و یک انتظارشان عوض نشود.

**B · `engine_alerts.rs` → `crates/engine`.** کد اصلی‌اش `AppState` ندارد؛ فقط تست‌هایش دارند، پس تست‌ها در `server/tests` بمانند.

A اول، B بعد از آن: هر دو به `crates/engine` می‌روند. با تکه‌های A و B صفحه‌ساز فایل مشترکی جز `lib.rs` و شمارش‌ها ندارند.

### Two loops for one assistant: a question for the founder, through 5

- `api/agent.rs` و `api/bot.rs` در هر پیام می‌پرسند کلید موتور روشن است یا نه. خاموش باشد (پیش‌فرض)، حلقهٔ قدیمی `turn.rs` جواب می‌دهد؛
  روشن باشد، حلقهٔ موتور (M).
- اگر موتور برای همه روشن شود و مدتی خوب کار کند، ~۹۰۰ خطِ حلقهٔ قدیمی پاک می‌شود و D و E هم کوچک‌تر می‌شوند (J).
- این رفتار دستیار را عوض می‌کند، پس تصمیم سازنده نیست. A منتظرش نمی‌ماند.

### Two pieces that open with a form we already have

- **D:** `auth.rs` در چهار جا لینک‌های چت را در همان تراکنش می‌بندد (M). ماژول `mcp` همین کار را با رویدادِ «کاربر خاموش شد» می‌کند (M).
  فرقش زمان است: بسته شدن تا ~۱۰ ثانیه بعد می‌افتد. **for F:** این فاصله قبول است؟
- **G:** سه قاعده دارد: نوبت، پیشنهاد، درخواست. هر کدام مال ماژول خودش است. اگر هر ماژول کارت خودش را پیشنهاد دهد، خواندن از سه ماژول دیگر
  لازم نیست و فقط سقف روزانه مشترک می‌ماند (J).

### What must stay together

| Together | Why (M) |
|---|---|
| همهٔ کارهای یک بستهٔ تغییر + ثبتِ «تأیید شد» | **یک** تراکنش: `changeset.rs:963-1005`. `KERNEL.md` می‌گوید «یکی‌یکی»؛ کد این‌طور نیست |
| پیام‌های یک نوبتِ گفتگو + پاسخِ ذخیره‌شدهٔ بات | یک تراکنش: `turn.rs`، تابع `store`. `agent_message` و `bot_turn` یک صاحب داشته باشند |
| استفاده از کد لینک + بستن لینک قبلی + ساختن لینک تازه | یک تراکنش: `bot_link.rs`، تابع `redeem` |

**Stored shapes that may not change:** `agent_message`، `bot_turn`، `changeset` (با `ops` درونش)، `chat_link`، `chat_link_code`،
`proactive_case`، و گروه‌های تنظیماتِ دستیار، گزارش صبح و کارت‌ها.

### Order

A ← B ← (با قدم ۳) F ← G ← (با قدم ۱ و ۵) D و E ← C همراه D2ِ صفحه‌ساز.

**کجا حدس زده‌ام:** ~۹۰۰ خطِ حلقهٔ قدیمی از فهرست تابع‌هاست، نه از حذف واقعی. ممکن است یکی دو نام هنگام ساختن باید `pub` شوند.

## 2026-12-31 · Page builder and look: the other five pieces (part 2)

About: dev `97fed9c54` · part 1, with the table of the pieces, stands just below. The steps by number are the ones I could find in F's
answers: 1 addresses that answer data and write, 3 settings, 4 named read, 5 limits, 7 a command on another's transaction. If a number is
wrong, F's list counts.

**جواب کوتاه:** بزرگ‌ترین گره یک قدم هسته نیست، یک **برش** است. مدل صفحه (D) باید دو نیم شود: ~۵٬۳۰۰ خطِ خودِ درخت به کتابخانه‌ای **زیر**
هسته می‌رود، و ~۲٬۳۰۰ خطِ ذخیره و فرمان بعداً. با A، B، C و دو فایل رسم، این ~۱۰٬۶۰۰ خط است: ۵۷٪ این ردیف.

| Piece | Lines | What is missing | Kind |
|---|---|---|---|
| **D1** the tree: `node`, `blocks`, `composition`, `expand`, `layout`, `page`, `action`, `source`, `translatable`, `change`, `mod` | ~5,330 | a crate under the kernel, after A; ~16 kernel names turned round (below) | crate and a cut |
| **D2** what is stored: site's `theme`, `chrome`, `settings/{site,layout}` (1,086), `library` (568), `pages_cli` (675) | ~2,330 | the four settings groups: step 3. `library`: D1. `pages_cli`: a way for a tool to run beside the server | step 3, order |
| **E** versions of a document | 1,120 | nothing: my advice is that it **stays** in the kernel | F's decision |
| **F1** `style`, `tokens` | 1,284 | only D1 and A as crates: both are pure | order |
| **F2** the rest of the drawing | 2,714 | D, Languages; values in place of `AppState`; a declared door between shared programs; steps 1 and 3 | a door that is in no step I know |
| **G** blog | ~703 | step 4 (translations of a post), F2, Languages | step 4, order |
| **H** a visitor's form | 1,114 | step 5 takes the limiter and the buyer's limits (~220 lines) away; step 1 for the POST; then D and F2 | steps 5 and 1 |

### Why D is one knot, and how it opens

- هفت فایل درخت همدیگر را دوطرفه صدا می‌زنند (`node`، `blocks`، `composition`، `page`، `source`، `action`، `expand`)، پس تکه‌تکه نمی‌روند (M).
- هسته هم به آن‌ها بسته است: `module.rs` در ۱۱ خط و `sdk.rs` در ۵ خط (M، `architecture.rs`). هر ماژول بلوک و منبعش را با همین نوع‌ها
  می‌گوید.
- پس D1 نمی‌تواند **بالای** هسته برود. **زیر** هسته می‌تواند: core آن را صدا می‌زند، نه برعکس (J).
- نام‌هایی که باید برگردند: `FieldErrors`، `Definition` و همراهانش، `schema_errors`، `is_public_prefix`، `RESERVED`، `slug_ok`،
  `source_hash`، ثابت‌های `stored_shapes`، `EntityDef`، `Read` و `PageFuture` در `SourceDecl`، و `view::read`.
- دو تا سخت‌ترند: `SourceDecl` تابعی با `Read` نگه می‌دارد، پس خودش در core بماند؛ و فرمان‌های تهِ `change.rs` به D2 بروند.
- **نمونهٔ کوچک، پیش از شروع:** فقط `layout.rs`، `expand.rs` و نوع `Node`. اگر این سه بدون نام تازه در sdk جدا شدند، بقیه هم می‌شوند.

**for F, three questions:** (1) D1 زیر هسته: بله؟ `NOW.md` می‌گوید درخت گره‌ها در هسته می‌ماند و جدا گزارش می‌شود؛ این راه هر دو را نگه
می‌دارد. (2) E در هسته بماند و ردیفش عوض شود؟ (3) درِ میان برنامه‌های مشترک: Booking، Members، Control room و Dashboard همه
قاب صفحه را از F2 می‌خواهند و من این را در قدم‌هایی که دیدم پیدا نکردم.

### What must stay together

| Together | Why (M) |
|---|---|
| ذخیرهٔ صفحه یا ظاهر + نسخهٔ سند + رویداد | یک تراکنش: `entity/mod.rs:1339`، `settings/mod.rs:651`. برای همین E باید کنار `entity` بماند |
| حذف صفحه + پاک شدن نسخه‌هایش | همان تراکنش: `entity/mod.rs:1317` |
| حذف یک «قطعه» + بررسی اینکه صفحه‌ای به آن وصل نیست | `library.rs:154` در همان نوشتن `site_page` را می‌خواند. پس `library` و رکورد صفحه یک صاحب داشته باشند |

**Stored shapes that may not change by a byte:** `site_page`، `site_post`، `site_composition`؛ گروه‌های تنظیمات `theme`، `chrome`، `site`،
`layout`، `header` و `phone`؛ نسخه‌های سند با نوع `page` و `settings:theme`؛ و `derivation_version` که هر سایت روی آن قفل است. اگر بلاگ
ماژول جدا شد، نوع `post`، جدول `site_post` و حقِ `post:*` همان بمانند.

### Order

A و B هم‌زمان ← C ← نمونهٔ D1 ← D1 ← F1 ← D2 (با قدم ۳) ← H (با ۵ و ۱) ← F2 همراه Languages ← G.

**کجا حدس زده‌ام:** عددهای D1، D2، G و H از برش فایل‌هاست و ~۵٪ جابه‌جا می‌شود. یکی ماندن صفحه‌ها را فقط اجرا نشان می‌دهد.

## 2026-12-31 · Page builder and look: eight pieces (part 1: what goes today)

About: dev `97fed9c54`, 18,564 lines · for 5, F and the makers. Counted from the `use` lines: a name reached by a method is not seen.

**جواب کوتاه:** سه تکه، ~۳٬۹۷۰ خط (۲۱٪)، همین حالا بدون هیچ قدم تازهٔ هسته می‌روند: اول `theme`، هم‌زمان `markdown`، بعد `brand`.

| # | Piece | Files | Lines | Who calls it | What it calls |
|---|---|---|---|---|---|
| A | **Theme**: colours, steps, derivation | `core/theme/` | 2,375 | site model, style, tokens, brand, theme API, studio | only `karb-look` |
| B | **Markdown and formulas** | `server/markdown.rs`, `mathml.rs` | 1,095 | `server/render.rs` alone | `jalali::latin_digits` |
| C | **Brand** | `server/brand.rs` | 499 | app, config of a site, dashboard shell, packs, control room, render | `Rgb` and `contrast` (A), `Config` in two functions |
| D | **Site model**: page, node, block, piece, change, site settings | `core/site/` without `post.rs`, `core/settings/{site,layout}.rs`, `server/pages_cli.rs` | 7,659 | kernel (`module.rs`, `sdk.rs`), agent, languages, dashboard shell, packs, notices | A, entity, commands, settings |
| E | **Versions of a document** | `core/document.rs`, `core/document/` | 1,120 | kernel: `entity`, `settings`, `retention` | event log, entity, settings |
| F | **Drawing the page** | `server/public.rs` without the blog, `render`, `style`, `tokens`, `header_ui`, `phone_ui`, `api/theme`, `api/compositions` | 3,998 | booking, members, control room, languages, module pages, agent | `AppState`, A to D, languages, visits, booking |
| G | **Blog** | the blog in `public.rs` (~540 with its tests), `posts_source.rs`, `core/site/post.rs` | ~703 | languages, packs, search engines | F, languages |
| H | **A visitor's form** | `server/forms.rs`, `server/action.rs` | 1,114 | booking, shop's pages, and its limits by 8 rows | D, F, languages |

### What goes today (M, unless marked)

**A · Theme → a new crate `karb-theme`, beside `karb-look`.** The best first piece.

- هیچ نامی از هسته صدا نمی‌زند، SQL ندارد و `AppState` ندارد. پس بعد از رفتن، دری به عقب باز نمی‌ماند.
- داخل خود `karb-look` جا نمی‌شود: `look_crate.rs` آنجا `static`، `include_str` و `schemars` را رد می‌کند. crate جدا می‌خواهد.
- دو `include_str!` به `design/tokens/` مسیرشان عوض می‌شود؛ `v1_snapshot.txt` همراهش برود و یک بایتش عوض نشود.
- صدا زننده‌های بیرون از core مستقیم `karb_theme` را نام ببرند. اگر فقط `pub use` در core بماند، جابه‌جایی اسمی است.
- `architecture.rs:398-457` و `web/dashboard/scripts/tokens.mjs:13` نام `core/src/theme` را دارند.
- خطر کم است: خروجی با عکسِ v1 و تست‌های `theme_*` سنجیده می‌شود.

**B · Markdown → a new crate (say `karb-markdown`).** Can start at the same time as A: no common file but `lib.rs` and the counts.

- فقط `render.rs` صدایش می‌زند. تنها نامش از هسته `latin_digits` است؛ یک تابع کوچکِ خودش بگیرد تا به core وصل نماند (J).
- این کد جلوی HTML و لینک خطرناک را می‌گیرد: فقط جابه‌جا شود، یک خطش عوض نشود، و تست‌هایش همراهش بروند.

**C · Brand → a crate, after A.**

- `of_site` و `install_for` همهٔ `Config` را می‌گیرند، ولی فقط پوشهٔ داده و lane را می‌خواهند؛ همان دو مقدار داده شود.
- مقدار سراسری‌اش (`current()`) می‌ماند. این بدهی است، نه مانع (J).

**for F:** کتابخانه‌ای زیر هسته که core هنوز صدایش می‌زند (A)، «رفته» حساب می‌شود؟ به نظرم بله: LEAVES برگشت از درِ بسته را رد می‌کند و اینجا
برگشتی نیست (J).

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
