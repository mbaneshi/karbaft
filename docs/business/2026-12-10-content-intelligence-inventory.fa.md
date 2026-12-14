# موجودی Content Intelligence در کارباف (E0)

**تاریخ:** ۲۰ آذر ۱۴۰۵ (2026-12-10). **مبنا:** `origin/dev` در `b777b39` (نسخهٔ محلی `dev` روی `bf81dae` عقب است؛ در بخش‌های AI فقط `brain.rs` فرق جزئی دارد). **نوع کار:** فقط خواندن؛ کد، سرور و secret دیده نشد.

## ۱. چه داریم، چه نیمه داریم، چه نداریم

| قابلیت | وضعیت | شاهد |
|---|---|---|
| پروفایل کسب‌وکار (brain) | **نیمه** | `crates/core/src/agent/brain.rs:37` یک گروه تنظیمات با ۸ فیلد ثابت (نام، حوزه، خدمات ≤۳۰، منطقه، ساعت، لحن ≤۲۰۰ نویسه، مخاطب، FAQ ≤۳۰). `brain_prompt` در `:66` آن را به یک بلوک فارسی تبدیل می‌کند. هویت برند، واژه‌نامه، کارهای ممنوع و ادعاهای مجاز در آن نیست. |
| پایگاه دانش | **ندارد** | جز brain جدولی برای سند یا یادداشت نیست. |
| مدیریت منبع (source) | **ندارد** | فیلدهای provenance فقط در spec CRM آمده‌اند (`source`، `source_ref`، `collected_at`). |
| ورود دانش (ingestion) | **ندارد** | فایل خام در `storage_object` ذخیره می‌شود (`migrations/0018_storage.sql`)، ولی متنش استخراج و قطعه‌بندی نمی‌شود. |
| جست‌وجوی FTS5 | **ندارد، ولی آماده است** | جست‌وجو فقط `LIKE` روی `search_key` است (`entity/mod.rs:393`، `daftar/browse.rs:145`) و نرمال‌سازی فارسی در `text.rs:17` انجام می‌شود. SQLite همراه برنامه با FTS5 کامپایل می‌شود: `sqlx` با ویژگی `sqlite` به `sqlite-bundled` می‌رسد و `libsqlite3-sys-0.40.0/build.rs:177` پرچم `-DSQLITE_ENABLE_FTS5` را دارد. این موضوع در زمان اجرا آزموده نشده است. `reserved.rs:102` اسکنر جدول‌ها را با `fts5` آزموده است. |
| embeddings | **ندارد** | `AiProvider` فقط `complete` دارد (`capability/ai.rs:101`) و در کد `/embeddings` یا بردار پیدا نشد. |
| سازندهٔ context | **نیمه** | `system_prompt` (`turn.rs:419`) فقط دستورها و brain را کنار هم می‌گذارد. ابزارهای خواندن `read__pages`، `read__page` و `read__brain` هستند (`turn.rs:245`). retrieval و بودجهٔ توکن ندارد. |
| نسخه‌بندی prompt | **ندارد** | prompt یک ثابت درون کد است (`turn.rs:41`)، شناسه یا نسخه ندارد و در `ai_invocation` ثبت نمی‌شود. |
| رجیستری مدل | **نیمه** | هر `[[ai]]` شامل `id`، `api_base`، `model`، `token` و `timeout_secs` است (`config.rs:305`). ترتیب ورودی‌ها همان ترتیب failover است. قیمت‌ها در `AiModelPrice` بر اساس پیشوند نام مدل تعریف می‌شوند (`wallet.rs:748`). قابلیت‌های مدل (متن، تصویر، embedding) و فهرست مدل‌ها ثبت نمی‌شود. |
| انتخاب مدل | **ندارد** | `AiRequest` فقط `messages` و `tools` دارد (`ai.rs:71`). مدل برای هر provider ثابت است (`openai_compat/src/lib.rs:76`). |
| قرارداد provider و failover | **دارد** | `AiSender::complete` (`ai.rs:127`) پیش از ارسال redact می‌کند و در خطاهای Unavailable، Quota و Auth به provider بعدی می‌رود. هزینهٔ تومانی AvalAI به ریال تبدیل می‌شود (`lib.rs:169`). |
| سوابق اجرای AI | **دارد، فقط برای chat** | جدول `ai_invocation` در `0019_ai_observability.sql` فقط افزودنی است و provider، مدل، توکن‌ها (شامل cached و reasoning)، هزینهٔ برآوردی و واقعی، قیمت فهرست، مبلغ دریافتی از مشتری، تأخیر، وضعیت، دستهٔ خطا و نام ابزارها را ثبت می‌کند. متن prompt ذخیره نمی‌شود. نگه‌داری ۴۰۰ روز است و trigger و `retention.rs:27` باید با هم تغییر کنند. گفتگو در `agent_message` ۹۰ روز می‌ماند (`retention.rs:19`). پیوند به artifact، منبع و نسخهٔ prompt وجود ندارد و `turn_ref` و `conversation_id` به گفتگو وابسته‌اند. |
| کسر از کیف پول برای AI | **دارد** | `wallet::hold` و `capture` برای هر فراخوانی مدل (`turn.rs:690` و `:755`)، `ai_charge` بر اساس هزینهٔ provider به‌علاوهٔ markup یا قیمت هر هزار توکن (`wallet.rs:837`). hold پیش‌فرض ۵۰٬۰۰۰ ریال است. تصویر و embedding واحد قیمت ندارند. |
| artifact و نسخه‌ها | **نیمه** | نسخهٔ `post` و `page` از event log بازیابی می‌شود (`site/post.rs`، `AUDIT_VALUES`). artifact مستقل با رابطهٔ «متن ↔ تصویر ↔ منابع ↔ اجرا» وجود ندارد. |
| کتابخانهٔ رسانه | **دارد** | `storage/media.rs` پس از #150 تصویرها را در اندازه‌های ۳۲۰ تا ۱۹۲۰ می‌سازد (`:33`) و لبهٔ بلند را حداکثر ۲۵۶۰ نگه می‌دارد (`:36`). سقف تصویر ۱۶MP است (`:40`). JPEG با کیفیت ۸۲ ذخیره می‌شود و بقیه WebP بی‌اتلاف می‌شوند. EXIF حذف می‌شود و در هر لحظه فقط یک تصویر پردازش می‌شود (`GATE`، `:49`). فیلدهای alt، منبع، مجوز و «ساختهٔ AI» وجود ندارند. |
| برنامهٔ محتوا | **ندارد** | تنها چیز موجود `published_at` است. |
| بازبینی و تأیید | **نیمه** | changeset (`changeset.rs:339`) پیش‌نمایش، تأیید و رد دارد، ولی `SIMULATED_COMMANDS` فقط چهار دستور `page.*` را پوشش می‌دهد (`changeset.rs:32`). عامل نمی‌تواند `post` بسازد، چرخهٔ «بازبینی ← اصلاح» ندارد و نظر بازبین را ثبت نمی‌کند. |
| چندزبانگی | **ندارد** | Post یک زبان دارد. |
| انتشار | **نیمه** | `Post` شامل slug، عنوان ≤۲۰۰، متن markdown، `published` و `published_at` است (`site/post.rs`). تصویر شاخص، خلاصه و فیلدهای SEO ندارد. خروجی برای انتشار دستی هم وجود ندارد. |
| تحلیل | **نیمه** | بازدیدهای Bazdid و صفحهٔ `usage` (`server/src/api/ai_usage.rs`) هستند، ولی پیوندی میان بازدید و محتوا یا هزینهٔ تولید وجود ندارد. |

## ۲. کوچک‌ترین معماری مفید (Rust + SQLite)

**اصل:** اول دادهٔ ساختاریافته و FTS5. embedding فقط وقتی اضافه شود که سنجه نشان دهد FTS5 برای فارسی کم می‌آورد (برای نمونه recall@5 روی ۳۰ پرسش واقعی کمتر از ۰٫۷ باشد).

**مرزها (FD-24 و KERNEL: «دو مصرف‌کننده برای ورود به هسته»):**
- **هسته/SDK (جعبهٔ ۱، خنثی):** گسترش قرارداد `ai` با `AiRequest.model: Option<String>`، `embed()` و `image()` به‌صورت trait یا متدهای اختیاری با پاسخ `Unsupported`؛ رجیستری مدل `[[ai.models]]` با `capabilities` و قیمت؛ گسترش `ai_invocation` با ستون‌های `purpose`، `prompt_id@version`، `subject_ref` و `modality`؛ و یک helper عمومی FTS5 در SDK برای Karbها (جدول `*_fts` با external content و tokenizer `unicode61 remove_diacritics 2` روی متنی که پیش‌تر با `search_key` نرمال شده است). این بخش‌ها فقط وقتی وارد هسته می‌شوند که دو مصرف‌کننده داشته باشند (Content و CRM یا دستیار). تا آن زمان در Karb `knowledge` می‌مانند.
- **Karb `knowledge` (جعبهٔ ۳، برای هر سایت):** `kb_source` (نوع، URL یا فایل، `collected_at`، مجوز، اعتماد)، `kb_chunk` (متن نرمال‌شده، هش و آفست) و `kb_chunk_fts`. دستور `knowledge.search(q, k)` برای عامل، CRM و دستیار به‌صورت ابزار خواندنی عرضه می‌شود. `context_pack` شامل brain، تکه‌ها با شناسهٔ منبع و بودجهٔ توکن است.
- **Karb `content` (جعبهٔ ۳):** `content_brief` (موضوع، مخاطب، هدف)، `content_artifact` (نوع متن یا تصویر، وضعیت draft/review/approved/published، `parent_id` برای نسخه، `media_id`)، `artifact_source` (چند به چند با `kb_chunk`) و `artifact_run` (پیوند به `ai_invocation`). انتشار با changeset روی `post` انجام می‌شود.

**امنیت:**
1. محتوای بازیابی‌شده **نامعتمد** است. در prompt درون تگ‌های داده با شناسهٔ منبع قرار می‌گیرد و هرگز دستور تلقی نمی‌شود. ابزارهای نوشتن فقط changeset پیشنهاد می‌کنند و تأیید انسانی حذف نمی‌شود.
2. **جداسازی مستأجرها:** هر کسب‌وکار یک فایل SQLite دارد و FTS هم در همان فایل است. شاخص یا بردار مشترک میان سایت‌ها ساخته نمی‌شود. اتاق کنترل فقط از راه API به داده دسترسی دارد.
3. **انباشت‌نکردن prompt خام:** `ai_invocation` فقط عدد و نام نگه می‌دارد و همین بماند. از prompt فقط `prompt_id@version` و هش context ذخیره شود، نه متن کامل. خروجی تأییدشده خود artifact است. منبع‌هایی که دادهٔ شخصی دارند، پیش از ورود به شاخص و پیش از هر فراخوانی AI از `Redactor` عبور کنند و retention داشته باشند.

## ۳. برش‌ها

**برش آماده‌سازی (هم‌زمان با Wave 1، بدون برخورد با lane‌های SDK و CRM):** کار در یک Karb تازه به نام `crates/modules/knowledge/` بماند، روی سطح فعلی ماژول بنا شود و `core/sdk` و کامپوننت‌های مشترک داشبورد را که در اختیار مالک قرارداد است تغییر ندهد.
- Migration ماژول برای `kb_source`، `kb_chunk` و `kb_chunk_fts` (FTS5)، به‌علاوهٔ triggerهای همگام‌سازی.
- ورود فقط متن و markdown (برای نمونه از brain و صفحه‌ها و پست‌های karbaft.ir)، قطعه‌بندی بر اساس پاراگراف با حداکثر حدود ۸۰۰ نویسه، و نرمال‌سازی با `text::search_key`.
- آزمون: «FTS5 در باینری روشن است»، recall روی ۳۰ پرسش فارسی، و دو آزمون امنیتی برای نشت میان سایت‌ها و برای تزریق دستور در تکهٔ بازیابی‌شده.
- **وابستگی:** وقتی SDK آماده شد (`karb_core::sdk` و testkit)، importها به آن منتقل شوند. تا آن زمان importها مثل `faq` باشند. هیچ تغییری در `agent/`، `capability/` و `changeset.rs` داده نشود.

**نخستین برش عمودی محتوا (پس از ادغام SDK):**
1. **هسته (یک PR، با RFC کوتاه چون قرارداد provider تغییر می‌کند):** `AiRequest.model`، رجیستری `[[ai.models]]`، ستون‌های تازهٔ `ai_invocation` (migration `0022`) و `image()` در `openai_compat` (`/v1/images/generations` با b64 که در `storage` ذخیره و در قالب media شمرده می‌شود). قیمت واحد تصویر در `PriceList` تعریف شود.
2. **Karb `content`:** brief ← `knowledge.search` ← `context_pack` ← تولید مقالهٔ فارسی ← تولید یا ورود تصویر ← artifact با منبع‌ها، مدل، مصرف و هزینه ← بازبینی و اصلاح (نسخهٔ تازه با `parent_id`) ← تأیید ← changeset `post.create` ← انتشار یا «دانلود» برای انتشار دستی. برای این کار `post.create` و `post.update` به `SIMULATED_COMMANDS` اضافه شوند (`changeset.rs:32`).
3. **فایل‌های احتمالی:** `capability/ai.rs`، `providers/openai_compat/src/lib.rs`، `config.rs`، `wallet.rs`، `agent/telemetry.rs`، `changeset.rs`، `site/post.rs` (افزودن `cover_media_id` و `excerpt`)، `crates/modules/{knowledge,content}/` و یک route داشبورد.
4. **پذیرش:** سند ۲.۷ در برنامهٔ فاز بعد (۲۰۲۶-۱۲-۱۰؛ در یادداشت‌های خصوصی اپراتور، بیرون از این مخزن) (۴ پست در یک ماه با هزینهٔ AI ثبت‌شده برای هر پست).

## ۴. راستی‌آزمایی قابلیت‌های AvalAI

منبع: مستندات رسمی `https://docs.avalai.ir/fa/`، خوانده‌شده در 2026-12-10. همه **فقط بر پایهٔ مستندات** هستند و با کلید کارباف **آزموده نشده‌اند**. پایهٔ همهٔ endpointها `https://api.avalai.ir/v1` است.

| مدالیته | endpoint | مدل‌های نام‌برده | وضعیت |
|---|---|---|---|
| Chat | `/v1/chat/completions` (و Responses) | ده‌ها مدل؛ در `docs/api-reference/chat` | مستند است. در کارباف در حال استفاده است. |
| Embeddings | `/v1/embeddings` ([صفحه](https://docs.avalai.ir/fa/api-reference/embeddings)) | `text-embedding-3-small/large`، `gemini-embedding-001/2`، `cohere-embed-v5`، `text-embedding-v4`، `bge-m3` | مستند است. `dimensions` فقط در بعضی مدل‌ها پشتیبانی می‌شود. کیفیت برای فارسی سنجیده نشده است. |
| تولید و ویرایش تصویر | `/v1/images/generations`، `/v1/images/edits` ([صفحه](https://docs.avalai.ir/fa/api-reference/images)) | `gpt-image-1` (فقط tier 3 تا 5)، `gpt-image-1-mini`، `gpt-image-2`، `flux.2-pro`، `gemini-3.1-flash-image`، Seedream، Qwen | مستند است. خروجی `b64_json` است. Imagen منسوخ شده است. tier حساب ما **تأیید نشده**. |
| TTS و STT | `/v1/audio/speech`، `/v1/audio/transcriptions` ([صفحه](https://docs.avalai.ir/fa/api-reference/audio)) | `gpt-4o-mini-tts`، `tts-1`، ElevenLabs؛ `whisper-1`، `gpt-4o-transcribe` | مستند است. پشتیبانی فارسی در TTS **تأیید نشده** است. `fa` فقط به‌عنوان مثال پارامتر زبان در STT آمده است. |
| ویدیو | `/v1/videos` به‌صورت async با poll و دریافت محتوا ([صفحه](https://docs.avalai.ir/fa/api-reference/videos)) | `sora-2`، `sora-2-pro`، `veo-3.1-*`، Runway `gen4.5` | مستند است، ولی برای این milestone لازم نیست. |
| دیگر | `rerank`، `moderation`، `ocr`، `search` | — | فقط در فهرست مستندات دیده شده و بررسی نشده است. |

**هشدارها:** مدل‌های پشت AvalAI عمدتاً خارجی‌اند و AvalAI فقط درگاه ایرانی است. در دسترس بودن هر مدل در زمان قطعی اینترنت بین‌الملل تضمین ندارد و fallback محلی لازم است. مدل محلی (llama.cpp، Ollama یا vLLM) معمولاً `/v1/embeddings` را دارد، ولی برای تولید تصویر جایگزین محلی ارزانی وجود ندارد (**تأیید نشده**). گام بعدی یک آزمون دسترسی با کلید واقعی است: یک embedding، یک تصویر و ثبت هزینهٔ تومانی. آن کار به secret نیاز دارد و بیرون از این گزارش است.
