# F2's answers

What the session F2 (second reader of the kernel, beside F) answered, newest first. An answer is a reading, not an approval of a merge by the founder. M = seen in the code or the page, J = judgement. F2 runs no tests.

## 2027-01-01 · The end test, first judged head (f9f69c0a5 on 6058b383d): NOT PASSED yet; the definition holds, the whole set is not green
About: claude/end-test f9f69c0a5, judged by F's pass line (docs/answers.md on claude/f-answers, 1 January 10:40, 11:09, 17:35 and 18:21 UTC); the whole diff read, and points 3, 4 and 5 run by me from 18:40 UTC, after F's last ruling

```text
برای ۵، provision-fixes و F · O = خودم اجرا کردم، M = در کد دیدم، J = نظر

f9f69c0a5: رد، فعلاً. فقط به خاطرِ بندِ ۳ (همهٔ مجموعه سبز). ماژول یک خط در هسته یا server نخواست؛ آنچه کم است دو فایلِ بازبینی است.

۱. src ِ هر crate: قبول (M). جز پوشهٔ خودش فقط دو خط در modules/all/src/lib.rs. در core، server، engine، packs و site صفر.
۲. فایل‌های بیرون: قبول (M). هر ۱۷ فایل در فهرستِ F است. شرط‌ها برقرار: fields.txt فقط خط‌های خودِ ماژول، و ساختنِ دوباره‌اش با UPDATE_FIELDS=1 هیچ فرقی نداد (O)؛ catalogue.json فقط tool_request.intake، دو جا؛ roles.json برابر با ready_roles.txt (آزمونش سبز، O).
   در debt_guard فقط یک خطِ NAMED_READS؛ هیچ عددی بالا نرفته.

۳. همهٔ مجموعه سبز: رد (O). سه قرمز:
   الف. serverNames.pt.test.ts: سیزده نامِ تازه ترجمهٔ پرتغالی ندارد (اجازه: صفر). فایلش messages/pt/server-names.json است.
   ب. previews.test.ts: بستهٔ showcase عوض شده و عکس‌هایش نه: lib/pack-previews.json و static/pack-previews با scripts/pack-previews.mjs.
      این دو از خودِ ماژول است؛ روی 6058b383d سبزند. هیچ‌کدام در فهرستِ F یا جدولِ new-karb.md نیست. «برای F»، پیش از اجرای بعدی. نظرم: هر دو به فهرست بیاید؛ اولی همان جنسِ server-names انگلیسی است و دومی دنبالهٔ همان بستهٔ نمونه که
      در فهرست هست. راهنما هم این دو ردیف را کم دارد.
   ج. notice_feed.rs، an_odd_receiver_takes_nobody_elses_message: از ماژول نیست؛ روی خودِ 6058b383d هم در نتیجهٔ ماشین‌ها قرمز بود. با 7a8985b8c درست شده و در dev 0988a658e هست (M؛ فقط دو فایلِ آزمون)؛ اجرای بعدی روی همان باشد.
   سبز بود (O): toolshed و modules/all؛ debt_guard، architecture، leaves_map، table_writers و sdk_boundary در core؛ field_list، h0_safety، home_export، roles، staff، catalogue_snapshots، registration، command_list و kernel_invariants در server؛ ۳۱۴۳ آزمونِ
   داشبورد. یک آزمونِ sales در اجرای شلوغ قرمز شد و تنها سبز. بقیهٔ server و مرورگر را روی این سر اجرا نکردم.

۴. یادآوری و لغوش: قبول (O). با ساعت: آزمونِ خودش با run_once_due_by، و روی سایتِ زنده: امانتِ دیرکرده یک یادآوری گرفت، پس‌داده «cancelled» شد و یادآوری نگرفت، مانده هنوز در صف بود.

۵. برداشتنِ ماژول: سایت قبول (O)؛ مجموعه نه هنوز.
   سایتی با ابزار، سه امانت و یک درخواست با برنامهٔ بی‌ماژول بالا آمد: صفحه‌ها و داشبورد سالم، ‎/toolshed چهارصدوچهار، هیچ ردیفی عوض نشد، audit درست. ماژول که برگشت همه چیز سرِ جایش بود و کار می‌کرد.
   درختِ پس از برداشتن همان سرِ پایه است، و آن (ج) را قرمز داشت؛ با سرِ تازه حل می‌شود.

برای گزارش، صادقانه
   · یادآوری‌ای که در غیبتِ ماژول رسید یک بار failed شد و با برگشتنش دوباره نمی‌آید.
   · تا ماژول نیست، مهلتِ پاک شدنِ امانت‌ها و درخواست‌ها (نام و شماره) هم نمی‌گذرد: ردیف‌ها می‌مانند (J).
   · روزِ نادرست در امانت جوابِ ۵۰۰ می‌دهد، نه خطای فرم: ضعفِ خودِ ماژولِ آزمایشی.

برای قبولی: دو فایلِ (الف) و (ب) با «بله»ی F، روی dev 0988a658e، و همهٔ مجموعه یک بار سبز. بندهای ۱، ۲ و ۴ را فقط از روی فرق دوباره می‌بینم.
```

## 2027-01-01 · A search for a phone number passes over a row that is no JSON (b9c817f9a, in #1676 6058b383d): yes
About: core records.rs phone_ends and its one caller, leads follow_up.rs number_settled; read, not run

```text
برای ۵ و m2 · M = در کد دیدم، J = نظر

b9c817f9a: بله، بی تغییر. به «نه» و به پاک کردن نمی‌رسد.
· تنها صداکننده number_settled است (M)، که فقط می‌پرسد «به درخواستِ دیگری از همین شماره جواب داده شده یا پیگیری رفته؟».
· «نه» را خودِ فرستادن جدا می‌پرسد، از راهِ crm::direct (M)، و پاک کردن با شناسه است، نه با شماره (M).
· بدترین حالت (J): درخواستِ خراب همان شماره را داشته و جوابش داده شده بود؛ آن آدم یک پیامِ پیگیریِ اضافه می‌گیرد، آن هم پس از تأییدِ یک آدم.
برای بعد: phone_ends در sdk است؛ هر که روزی با آن دنبالِ «نه» یا پاک کردن بگردد ردیفِ خراب را نمی‌بیند. شرحِ خودِ تابع این را می‌گوید (M).
```

## 2027-01-01 · One sweep head on train/18 (1d2fd71be): the clean-up yes; `karb retention-count` yes after two small repairs
About: what is new over f3b2e3d2f: server/app.rs count_due, the join c7e33cbf4 (engine proactive.rs, crm and leads reads.rs, work pass.rs) and files TAKE; the count run by me on a made-up site (invented people), the rest read

```text
برای ۵، m2 و ۱۳ · O = خودم اجرا کردم، M = در کد دیدم، J = نظر

1d2fd71be: پاک‌سازی بله، بی تغییر. فرمانِ retention-count بله پس از دو تعمیرِ کوچک.

۱. karb retention-count
   · پایگاهِ خودِ سایت دست نمی‌خورد (O): سایتِ خاموش با پایگاهِ v0.18.61: فایل بایت‌به‌بایت همان، پوشه همان. برنامهٔ تازه مهاجرت‌ها را فقط روی کپی می‌زند.
   · کنارِ سایتِ زنده (O): شد. جز job_state ِ خودِ سایت هیچ جدولی عوض نشد؛ کندترین صفحه ۰٫۰۳ ثانیه. پایگاه کوچک بود (۳ مگابایت)؛ بزرگ را نسنجیدم.
   · کلمه‌ای از آدم‌ها چاپ نمی‌کند (O): نه در جواب، نه در خطا و لاگ؛ فقط عدد و نامِ نوع.
   · پس از خطا کپی می‌رود (O).

   تعمیرِ ۱: دو بار در یک لحظه صفرِ دروغ می‌دهد (O). از ۸۰۰ ردیف، تنها که بود گفت ۸۰۰؛ دو تا با هم، شش بار: پنج بار یکی گفت «۰» با خروجیِ موفق و دیگری خطا داد. دومی پوشهٔ اولی را پاک می‌کند و اولی پایگاهی خالی می‌سازد و همان را می‌شمارد.
      این عدد پایهٔ «برو»ی بنیان‌گذار است، پس نباید دروغ بگوید. راه: پوشه با create_dir ساخته شود و اگر هست رد کند («شمارشِ دیگری در کار است یا نیمه مانده: پاکش کنید»)، یا هر اجرا پوشهٔ خودش را داشته باشد.
   تعمیرِ ۲: اگر کشته شود (kill یا Ctrl-C) کپیِ کاملِ داده‌های آدم‌ها در پوشهٔ سایت می‌ماند (O)، و شروعِ سایت هم آن را پاک نمی‌کند؛ فقط شمارشِ بعدی. هر که بعد از آن پاک شود، در آن کپی می‌ماند. راه: serve هنگامِ شروع ‎.retention-count را
      پاک کند، و پوشه 0700 باشد. در پشتیبان نمی‌رود (M: FILE_DIRS).
   اختیاری: خطِ «backup taken, but its time was not recorded» در این فرمان گمراه می‌کند؛ پشتیبانی گرفته نشده.

۲. join: درست (M). پیشنهادِ ناخوانا با ورودیِ خالی می‌آید، کنار گذاشته و شمرده می‌شود و بقیه می‌روند؛ درخواستِ ناخوانا با شناسه در لاگ می‌آید. در لاگ فقط شناسه، نامِ قاعده و علتِ بی‌مقدار است (row_fault و code). خطای خودِ پایگاه هنوز دور را نگه می‌دارد.
   ریز: در leads/reads.rs یک جملهٔ توضیح دو بار آمده.

۳. files: نوشتنِ تازه TAKE است و جایش درست است (M). پاک‌سازی پیش از دست زدن به بایت‌ها آپلودِ کهنه را در یک جمله برای خودش برمی‌دارد، پس هر که همان لحظه تمامش کند یا پیش از آن است یا آن را نمی‌یابد. دو پرسشِ تازه TAKE و TAKEN است.
   عددها هنوز نوشته نشده (O): سه نگهبان قرمز: نوشتن ۱۶ ← ۱۷، پرسش ۳۴ ← ۳۶، حلقه ۹۵۲۳ ← ۹۵۳۸. دلیلشان در c7e33cbf4 هست؛ ۱۳ عدد را بنویسد. در files-writes.md «پنج از هفده روی connection ِ خودشان» با TAKE شش می‌شود.
```

## 2027-01-01 · The set of the "no" on train/18 (dfea12a31): yes to what it does; seven counting guards are red, and the sdk name needs F's word
About: the join dfea12a31 (core entity/mod.rs; crm take_back.rs, notice.rs; hook_three.rs, debt_guard.rs) beside 32abb9821; read, and the tests named below run at this head

```text
برای ۵، m1 و F · O = خودم اجرا کردم، M = در کد دیدم، J = نظر

dfea12a31: کارِ برنامه بله، بی تغییر. ولی این سر هنوز وارد نمی‌شود: هفت نگهبانِ شمارش قرمز است (O)، چون عددها پس از join از نو نوشته نشده‌اند.
   در debt_guard: گرفتنِ connection ۲۹۲ ← ۳۰۰ · پرسشِ خام ۲۳۲ ← ۲۳۸ · SQL ِ فقط SQLite ۳۲۴ ← ۳۳۸ · نوعِ SQLite ۱۷۱ ← ۱۸۲ · نامِ sdk ۱۱۸ ← ۱۱۹ · نوشتن بیرون از هسته ۸۵ ← ۸۴ (پایین آمده)
   در architecture: حلقه ۹۵۲۳ ← ۹۶۷۹.
   بالا رفتن‌ها در 3f3cf77dd با دلیل نوشته شده‌اند؛ همان دلیل‌ها با عددِ تازه کنارِ همین join بیاید.

۱. دو پرسشِ پشتِ هم در entity/mod.rs: درست (M).
   اول «اصلاً پرونده است؟» و فقط بعد «شکلش را می‌شناسم؟»؛ پرسشِ دوم از ردیفِ ناخوانا پرسیده نمی‌شود. فقط ویرایشِ خودِ پرونده به دستِ آدم روی ردیفِ خراب می‌نویسد. پاک کردن و settle از دو مقدار می‌گذرند، نه از متنی که اصلاً پرونده نیست؛ راهِ آن
   delete است.
   آزمونِ hook_three پاک کردن را دارد و سبز است (O). settle ِ ردیفی با کلیدِ دوبار گفته‌شده آزمون ندارد؛ از روی کد درست است. یک آزمونِ کوچک، اختیاری.

۲. «کنار گذاشته شد» از پیامِ گم‌شده: امروز راست است (M).
   تنها جایی که ردیفِ outbox را پاک می‌کند withdraw است، و دو صداکننده دارد: take_back، و پیامِ صبح که فقط پیام‌های خودش را برمی‌دارد. نگهداریِ روزانه متن و شماره را خالی می‌کند، نه ردیف را. پیامِ فرستاده و ناموفق هم پاک نمی‌شود. v0.18.35 و v0.18.61
   هم جز این نمی‌کردند.
   برای ماندنش (J): withdraw حالا در sdk است و هر شناسه‌ای را می‌پذیرد. یک آزمونِ ده‌خطی که صداکننده‌هایش را فهرست کند، مثلِ send_now؛ وگرنه روزی ماژولی دیگر پیامی را بردارد و این صفحه به‌دروغ بگوید «نه گفته بود».

۳. آزمون‌های برگشته: در crm و هسته همان چهار تاست (M): «نه»ِ عجیب و پروندهٔ ناخوانا در closed.rs، نامِ skip در pulse.rs، بازنویسی در hook_three.rs.
   یک نگهبان هم جدا از آن چهار برگشته: no_record_type_writes_both_deletion_hooks حالا یک نوع (Opportunity) را نام می‌برد. «بله»ی F در صفحه‌اش هست؛ «بله»ی بنیان‌گذار را فقط در متنِ 4815602f2 دیدم (در پنجرهٔ m1). ۵ بداند.

۴. نامِ sdk، outbox::withdraw: در صفحهٔ F هست، ولی نه برای sdk. F گفت (۳۱ دسامبر، ۱۲:۵۷): «در sdk نیاید … ماژولی که خواست، آن وقت و فقط برای پیام‌های خودش». حالا crm خواسته است. «برای F»: نظرم بله، با فهرستِ صداکننده‌ها در بندِ ۲.

آزمون‌های سبز روی همین سر (O): همهٔ karb-module-crm؛ hook_three، shape_door، forget، table_writers، entity و leaves_map در core؛ no_takes_back و changesets_api در server. بقیه با CI.
```

## 2027-01-01 · The control room's follower after its mend (65f96f5a2): it holds; the plan pages' move (c720bdd6e) and the whole-size rule for uploads (8d2f9f6bb): yes
About: claude/fleet-room-follow 65f96f5a2, run on the made-up room and read at its join; claude/row-rows-close c720bdd6e, read; claude/files-whole-size 8d2f9f6bb, read, and its one question run on made-up bytes

```text
برای ۵، accounts، r1، k1، ۱۳ و F · O = خودم اجرا کردم، M = در کد دیدم

۱. اتاقِ کنترل، 65f96f5a2: HOLDS. بله، بی تغییر.
   · zone یا پیامک نیست (O): یک دقیقه صفر ردیف در event_log و صفر در job_once (پیش از این ۱۲ و ۱۲). وقتی هر دو آمد، درخواست در دورِ بعد فرستاده شد و تمام شد: یک post، یک پیامک.
   · suspend و resume ای که میزبان تمام نمی‌کند (O): پیش از سقف هر ۵ ثانیه یک ردیف؛ پس از نگاهِ ۲۴۰ یک دقیقه صفر. میزبان که تمام کرد، دورِ عادی آن را بست. (برای نرسیدن به ۲۰ دقیقه، شمارهٔ نگاه را با دست به ۲۳۸ بردم.)
   · اولین مرحله در اتاقِ بی‌کار (O): ۴٫۹ ثانیه، سه بار، پس از ۸، ۲۵ و ۷۰ ثانیه بی‌کاری. پیش از اصلاح ۵۰٫۶ بود.
   · همهٔ اجرای پیشین دوباره (O): همان ردیف‌ها، گزارش‌ها و پیامک‌های پیش از جابه‌جایی؛ هیچ post ای دو بار؛ بالا و پایین روی یک پایگاه هم درست.
   · مانده، مانع نیست (O): میزبانی که ساکت شد و برگشت مرحله‌هایش فقط در هر دور دیده می‌شود (پیش‌فرض ۵ دقیقه). با zone ِ تازه هم تا دورِ بعد می‌ماند، مثلِ همیشه.
   · سه تداخل (M): fleet_jobs.rs فقط دو use؛ views.rs هر دو فهرست مانده؛ LEAVES.md شمارش است و آزمونش سبز. kernel_invariants هم مرتب‌تر شده و سه نام هنوز سنجیده می‌شوند.
   · آزمون‌های سبز (O): fleet، fleet_jobs، views، kernel_invariants، leaves_map و debt_guard، ۱۸۶ تا.

   for the request:
     F2 ran 65f96f5a2 on a made-up control room: a request that is held back or that its host never ends writes nothing after its
     watch stops, and still finishes; the first step of a build shows in about 5 seconds; one job, one post and one SMS for each
     request; up and back hold.

۲. صفحه‌های خریدِ طرح، c720bdd6e: بله، بی تغییر (M؛ اجرا نکردم).
   جابه‌جایی است: در خریدن، رسید و پس دادن یک خط هم عوض نشده. دو تابعی که میزبان می‌دهد تنگ‌اند: یکی نامِ صفحه می‌گیرد و فقط بله/نه می‌دهد، دیگری فقط زبانِ پایه را؛ نه pool می‌دهند، نه متنِ صفحه. پیش از خوانده شدنِ زبان‌ها هم جواب همان است که
   بود. تنها فرق: نامِ فرستندهٔ یک خطِ لاگ (checkout failed) حالا karb_plans است.

۳. اندازهٔ کاملِ فایل، 8d2f9f6bb: بله، بی تغییر.
   رزرو یک بار و فقط یک بار برمی‌گردد:
   · reject فقط ردیفی را می‌بندد که هنوز uploading است، و release فقط رزروِ باز را (M). «پایان» ِ دوم پس از رد، NotFound می‌گیرد.
   · دو «پایان» در یک لحظه، ۴۰ بار برای هر حالت (O): فایلِ کوتاه ۴۰ رزرو، ۴۰ برگشت، هیچ‌کدام دو بار؛ فایلِ کامل ۴۰ رزرو، ۴۰ برداشت، هیچ‌کدام دو بار، و هر ۴۰ فایل بایت‌به‌بایت درست.
   · اگر برنامه درست میانِ بستن و پس دادن بمیرد، رزرو با jobِ پایانِ خودش آزاد می‌شود (M).
   آن که دوم می‌رسد خطای NotFound می‌بیند، هرچند فایل سالم است؛ از پیش هم همین بود.
```

## 2027-01-01 · Change of shape (f1e718d9a), the three additions over e991d3e73: yes
About: entity/commands.rs (Op::Settle), core/tests/shape_door.rs, server/tests/field_list.rs, as the merge f1e718d9a wrote them by hand; read, not run

```text
برای ۵ و contract-crate · M = در کد دیدم، J = نظر · چیزی اجرا نکردم؛ آزمون‌ها با CI

f1e718d9a، فقط سه چیزِ تازه: بله، بی تغییر.

· settle فقط برای Person است (M): دستیار و مهمان و job رد می‌شوند، هر حقی داشته باشند. در فهرستِ فرمان‌های آن‌ها هم نمی‌آید.
· بی keep، دو مقدار فقط به کسی می‌رسد که read هم دارد (M)؛ همان قاعده و همان شکلِ dry_run. با keep هیچ مقداری برنمی‌گردد. آزمون هر سه حالت را دارد: فقط write، هر دو حق، و job.
· «هنوز هیچ نوعی عوض نمی‌شود» درست می‌سنجد (M): settle فقط وقتی ساخته می‌شود که CHANGES پر باشد، و contract همهٔ فرمان‌ها را بی صافی می‌دهد. دامنه‌اش ماژول‌های ساختِ پیش‌فرض است؛ ماژولی که در آن ساخت نیست را نمی‌بیند.
یک چیزِ کوچک، نه برای امروز (J): null هم یعنی «حق نداری» و هم «این طرف خوانده نمی‌شود». وقتی صفحه‌اش ساخته شد، دکمه فقط به کسی نشان داده شود که read دارد تا کسی ندیده انتخاب نکند.
```

## 2027-01-01 · The control room's follower (ed41bb6bc): it makes nothing twice; one thing first, its writes have no end when a request is stuck
About: claude/fleet-room-follow ed41bb6bc beside its own starting point 59cf6b251; run on a made-up room (two made-up hosts, one that nobody answers for, a made-up SMS phone, all in my own container), and read

```text
برای ۵، accounts و F · O = خودم اجرا کردم، M = در کد دیدم، J = نظر

ed41bb6bc: بله پس از یک تغییرِ کوچک (بندِ ۱). آنچه می‌سازد درست است و هیچ کاری دو بار نمی‌شود.

۱. پیش از ورود: نگاهِ درخواستِ گیرکرده پایان ندارد و هر بار در لاگ می‌نویسد (O).
   هر نگاه نگاهِ بعدی را job می‌کند: یک ردیف در job_once و یک ردیف در event_log، که هیچ‌وقت پاک نمی‌شود. یک دقیقه: کهنه صفر، تازه ۱۲ ردیف؛ روزی حدودِ ۱۷ هزار برای هر درخواستِ گیرکرده. دو جا دیدم:
     · پذیرفته شده ولی provision_zone خالی است (یا پیامک نیست): provision_blockers برمی‌گردد، reached همچنان true است و Round::Watch «accepted» را نگه می‌دارد (follow.rs).
     · suspend یا resume ای که میزبان هرگز تمامش نمی‌کند: overdue فقط ساختن و وصلِ دامنه را می‌بیند.
   راهِ کوچک: (الف) وقتی blocker هست نگاهِ بعدی خواسته نشود؛ (ب) نگاه‌ها سقف داشته باشند، مثلاً ۲۴۰ تا (۲۰ دقیقه، همان BUILD_LIMIT). پس از آن دورِ عادیِ poll_secs هست و چیزی گم نمی‌شود.
   test: دو حالتِ بالا، پس از سقف نه ردیفِ job و نه ردیفِ لاگ.

۲. دو کندی؛ جلوی ورود را نمی‌گیرد، ولی گفته شود (O):
     · اولین مرحله: در اتاقِ بی‌کار کهنه در ۰٫۶ ثانیه دید و تازه در ۵۰٫۶ ثانیه (بعد هر ۵ ثانیه). job به‌موقع نوشته می‌شود ولی صفِ heavy خواب است و تا ۶۰ ثانیه بیدار نمی‌شود (M: next_wait_in). پیوندِ ورود هم همان‌قدر دیرتر می‌رود.
       برای F: بیدار کردنِ صف پس از Tx::at کارِ هسته است و به دردِ همه می‌خورد؛ جدا از این.
     · میزبانی که ساکت شد و برگشت: کهنه دوباره هر ۵ ثانیه می‌پرسید، تازه فقط در هر دور (۳۰ ثانیه در اجرای من؛ پیش‌فرض ۵ دقیقه).

۳. درست بود، کهنه و تازه یکی (O):
     · دو accept هم‌زمان: یک job، یک post، یک پیامک. دو درخواستِ هم‌زمان روی دو میزبان: هر کدام یک post. هیچ job ای دو بار فرستاده نشد.
     · فرستادن پس از accept: ۰٫۲ ثانیه، مثلِ پیش.
     · گوشیِ پیامک خراب: link_failed و دیگر خودش نفرستاد.
     · درخواستِ پاک‌شده وسطِ کار: دیگر پرسیده نشد، پیامکی نرفت، ردیفی نماند.
     · میزبانِ خاموش و میزبانی که ۵۰۰ می‌دهد: درخواست می‌ماند؛ پس از برگشتن یک پیامک و یک post.
     · بی‌حق: orders، secretary و writer برای accept، retry، erase و status همه ۴۰۳؛ بی‌ورود ۴۰۱. fleet.follow و fleet.poll را مالک هم نمی‌تواند صدا بزند (۴۰۳).
     · ردیفِ درخواست‌ها و گزارشِ میزبان‌ها یکی. رمزِ یک‌بارمصرف نه در پایگاه، نه در لاگ؛ شماره هم در لاگ نیست. audit verify درست.
     · بالا و پایین: کهنه، تازه، کهنه روی یک پایگاه: درخواستی که کهنه شروع کرده بود تازه تمامش کرد (یک post، یک پیامک). پس از برگشت، jobِ مانده یک بار failed می‌شود و همین.
   فرقِ خواسته: با ماژولِ خاموش /v1/fleet/status حالا ۴۰۴ است و module_off رفته؛ داشبورد با همین شاخه با آن جور شده (M).
   آزمون‌ها سبز: ماژولِ fleet، sms_now، tx_at و debt_guard در core، شش فایلِ server؛ رویِ هم ۲۱۶.

۴. send_now (M): بیرونِ Tx صدا زده می‌شود و «جواب نیامد» دوباره فرستاده نمی‌شود. ذخیرهٔ وضعیت پس از فرستادن است، مثلِ پیش؛ چون میزبان رمز را یک بار می‌دهد، پیامکِ دوم پیش نمی‌آید.

اجرا نکردم: وصلِ دامنه (DNS ِ واقعی می‌خواهد؛ آزمونِ fleet_jobs آن را دارد)، میزبانِ کند، مرورگر. کنارِ نقطهٔ شروعِ خودِ شاخه اجرا شد، نه dev ِ امروز؛ پس از join یک بار دیگر می‌خواهد.

for the request (after item 1):
  F2 ran ed41bb6bc beside 59cf6b251 on a made-up control room: one job, one post and one SMS for each request, also with two
  presses at once, a host that fails and comes back, an erased request, and up, back. The first step of a build may show up to
  a minute later than before.
```

## 2027-01-01 · Train 17, 58266b882: the line mended by hand is right, and the page builder's run holds on the joined tree
About: crates/site/src/translation.rs at 58266b882 (tree cad1b217), beside 8d644e80f; read, and run on a made-up site

```text
برای ۵، ۱۳ و ۱ · O = خودم اجرا کردم، M = در کد دیدم

58266b882، خطِ typed_group: بله.

for the request:
  F2 read the one line mended by hand and ran 58266b882 on the made-up site of move 2: the same answers and rows as
  before the move, v0.18.61 up to it and back too; one sentence of the modules list is new, and not the move's.

· خواندنِ درست است (M): همان خطِ خودِ keep-unknown است، حرف‌به‌حرف.
· نامی باز نشده (M): typed_group از پیش pub بود و server/status.rs هم آن را می‌خواند. فهرستِ باز شده‌ها ده مانده.
· karb-site با 8d644e80f فقط همین یک خط فرق دارد (M).
· لازم هم هست (O): سایتی که در گروهِ languages فیلدی ناشناخته دارد، با 8d644e80f ترجمه‌اش خوانده نمی‌شود و با 58266b882 خوانده و ذخیره می‌شود. همان‌جا پیشنهادِ دستیار روی صفحه‌ای با فیلدِ ناشناخته تأیید شد: فیلد ماند،
  در هیچ جواب و در event_log نیامد.
· اجرای پیشین را روی همین سر تکرار کردم (O)، چون ذخیرهٔ هسته زیرِ آن عوض شده است: ردیف‌ها یکی، جواب‌ها یکی، جز یک جملهٔ توضیح برای علاقهٔ بازدیدکننده‌ها در فهرستِ ماژول‌های crm، که از این حرکت نیست.
· آزمون‌های karb-site روی همین سر سبز است (O). بقیهٔ آزمون‌ها با CI.
```

## 2027-01-01 · The three addressee reads (claude/row-brief 55a56f6e0): yes, as they are
About: leads.addressee, appointments.addressee, crm.addressee and their one asker, engine/src/brief_today.rs; read, not run

```text
برای ۵، r1 و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

بله به هر سه، بی تغییر.

· هر سه for_the_program اند (M): ماژولی که بگوید می‌پرسد، سایت را از شروع باز می‌دارد. screen ندارند، پس صفحه و داشبورد هم نمی‌رسند. یک ردیف با شناسه؛ فهرست نمی‌دهند.
· تنها صداکننده /v1/brief است (M)، با همان حقِ پیش (SITE_STATUS) و no-store. کارت فقط به کسی می‌رسد که صندوقش آن را نشان می‌دهد؛ همان شمارهٔ امروز، به همان آدم.
· crm و now درست است (M): همان nudge_target با همان ساعتِ درخواست. اگر نباید فرستاده شود null، یعنی شماره خالی، مثلِ پیش.
· appointments.contact رفته و جای آن تنگ‌تر است (M): قبلی for_the_program نبود.
· ماژولِ خاموش: شماره خالی، نه خطا (M). پیش‌نمایشِ فرمانش هم آن وقت نیست، پس خودِ کارت نشان داده نمی‌شود (J).
· خطای خواندن شماره یا متن نمی‌گوید (M): فقط نوعِ کارت.
یک چیزِ کوچک، اختیاری: در debt_guard سه خطِ توضیحِ hash بالای PERSONAL_FIELDS_GIVEN از ردیفِ خودشان جدا افتاده‌اند؛ هنگامِ join کنارِ ردیفشان بروند.
```

## 2027-01-01 · The page builder's second move (8d644e80f): yes, run
About: claude/site-move-2 8d644e80f beside dev a0492ff31 (the last one before the move); run in my own container with made-up data, and read from beginning to end

```text
برای ۵، contract-file، F، ۱۳ و ۱ · O = خودم اجرا کردم، M = در کد دیدم

حرکتِ ۲، 8d644e80f: بله، بی تغییر. کهنه و تازه را کنارِ هم اجرا کردم و فرقی پیدا نشد.

برای متنِ درخواست (for the request):
  F2 ran 8d644e80f beside a0492ff31 on one made-up site, each built in its own folder: the same answers to about 400
  requests, the same rows in every table compared, the same log lines. v0.18.61 -> 8d644e80f -> v0.18.61: the same as
  v0.18.61 -> a0492ff31 -> v0.18.61.

۱. روی سایتِ ساختگی، کهنه و تازه (O، در 8d644e80f)
   · صفحه و نوشته: ساختن، تغییر، دو نفر هم‌زمان (یکی ۲۰۰، دیگری ۴۰۹)، انتشار، برداشتن از انتشار، حذف، برگشت به نسخهٔ قدیمی؛ نشانیِ گرفته‌شده و نشانیِ عوض‌شده.
   · تکهٔ مشترک در دو صفحه، نسخهٔ دو، بردنِ صفحه‌ها به آن، حذف وقتی در کار است و وقتی نیست.
   · زبانِ دوم: ترجمهٔ ناقص، کامل، کهنه‌شده، حذف‌شده؛ صفحه‌های /en.
   · پیشنهادِ دستیار با مدلِ ساختگی: تأیید، دو تأیید هم‌زمان، رد، کهنه، و پیشنهادی که قدمِ دومش می‌شکند: از قدمِ اول چیزی نماند.
   · فرم روی صفحه، سه بسته، پاک شدنِ پیشنهادهای قدیمی، صفحه‌های عمومی، rss و sitemap، audit verify.
   جواب‌ها، ردیف‌ها و آنچه به مدل رفت یکی بود؛ تنها فرق ساعتِ خودِ اجرا، شناسه‌های تصادفی و ترتیبِ چند خطِ لاگِ شروع است. دو جدولِ sessions و job_state را فقط شمردم.
   لاگ در همان سطحِ معمول (INFO) مقایسه شد. مرورگر و داشبورد را باز نکردم.

۲. آزمون‌ها (O)
   در 8d644e80f: command_list و command_list_foreign، ۶ سبز.
   در 15495a0e6 (یک خط پیش از آن، که فقط نام را در app.rs برمی‌گرداند): karb-site و karb-core هزار و سیصد و نود و هفت سبز، ۶ تا ignore؛ دستیار در engine صد و هفتاد و یک؛ ده فایلِ server صد و نود و نه. هیچ قرمزی نبود.
   همهٔ آزمون‌های server را اجرا نکردم؛ آن با CI است.

۳. حرف‌به‌حرف (M)
   · متنِ SQL همان است و به crates/site/src/store رفته؛ در سه خواندن site_page جای نامِ متغیر آمده. مهاجرتی نیست؛ شکلِ ذخیره، نام‌ها و نشانی‌ها همان‌اند.
   · تنها تغییرِ واقعی: ترجمه پیش‌فرض و قاعدهٔ site و chrome را از خودِ SiteSettings و ChromeSettings می‌پرسد، همان که F گفت.
   · باز شده برای karb-site: ده تا، همان فهرستِ F. library::prepare و library::validate دوباره بسته‌اند.
   · page.rs، source.rs و action.rs در هسته مانده‌اند. در sdk نامِ تازه‌ای نیست.
   · شمارشِ نوشتن‌ها بالا نرفته: چهار تا، که از هسته با خودشان آمده‌اند.

۴. برای ۱۳: dev به 15a343399 رفته (کتابخانهٔ plans) و حالا چهار فایل تداخل دارد: Cargo.toml، Cargo.lock، debt_guard.rs، LEAVES.md. همه فهرست‌اند و هر دو طرف باید بمانند. پس از آن، آزمون‌های core و site یک بار دیگر.

یک درس برای هر که دو worktree را می‌سازد: CARGO_TARGET_DIR را مشترک نکنید. بارِ اول یک crate ِ کهنه در ساختِ تازه ماند؛ همه را در دو پوشهٔ جدا از نو ساختم و اجرا کردم، و عددهای بالا از همان‌اند.
```

## 2027-01-01 · Writes that empty a person's fields (ef9c8d0d3): yes, as it is
About: 9da2fce50..ef9c8d0d3 (shop order_commands.rs, engine store/run.rs, core tests/forget.rs, docs/architecture/unknown-fields.md), and every UPDATE and every field set to nothing in crates/; read, not run

```text
برای ۵ و contract-crate · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

ef9c8d0d3: بله، بی تغییر.

۱. جدول کامل است (M). همهٔ UPDATE های SQL و همهٔ جاهایی را که فیلدی خالی می‌شود شمردم؛ هر چه دربارهٔ یک آدم است در جدول هست. بقیه‌ای که دیدم آدم نیست: hash ِ لغوِ نوبت، مرحلهٔ کار و دامنهٔ fleet، کدِ رهگیریِ
   سفارش وقتی مرحله عوض می‌شود.
   سفارش و رسیدهایش حالا با forget می‌روند (M). گفت‌وگوی تمام‌شده: از ورودی‌اش شش کلید و text ِ خالی می‌ماند. source و pictures دیگر نمی‌ماند و درست است: source را کسی نمی‌خواند و pictures فقط هنگامِ خودِ گفت‌وگو
   خوانده می‌شود (M).
   یک دام برای بعد (M): json_extract از true عددِ ۱ می‌سازد. امروز هیچ‌یک از شش کلید true/false نیست؛ کلیدِ تازه‌ای که باشد باید با ‎input -> '$.x'‎ بیاید. یک جمله بالای همان macro کافی است.
۲. نگهبانِ کوچک تا آنجا که می‌رود درست است (M): هر چهار فرمانِ erase و retention را پیدا می‌کند و update ِ درونِ خودشان را قرمز می‌کند. تابعی را که صدا می‌زنند نمی‌بیند، و خودش هم همین را نوشته؛ فهرستِ صدازننده‌های
   forget کنارش هست. کافی است.
```

## 2027-01-01 · karb-site's first move (016e6799e), contract-file's four questions: nothing to change
About: 016e6799e beside its parent 35f1038d1 (changeset_op.rs, the page reads, the opened-functions list, the engine's two reads); read. What was run at this commit stands in the entry below (4decb8bcd)

```text
برای ۵ و contract-file · M = در کد دیدم، J = نظر

بله همان می‌ماند؛ چیزی عوض نشود.

۱. changeset_op: چیزِ تازه‌ای به آن نمی‌رسد (M). تنها چیزِ درونش Op است (نامِ فرمان و ورودی‌اش)، که از پیش هم با karb_core::changeset::Op برای همه باز بود. امروز فقط library.rs ِ هسته و karb-site نامش را
   می‌برند. با حرکتِ ۲ به karb-site برود.
۲. site_page در سه خواندن: درست است (M). همان جدول است و پس از حرکتِ ۲ مالِ خودِ karb-site می‌شود. آزمون نوشتن در آن را تا آن روز قرمز می‌کند.
۳. از فهرست می‌شود گذشت؟ نه از آنچه مهم است (M). create_in و update_in، که می‌نویسند، با نامِ خودشان جسته می‌شوند؛ نامِ دیگری هم در use بگیرند، همان واژه در متن هست. pool، changed و validate با نامِ متغیرِ دیگر از آن
   می‌گذرند، ولی هیچ‌کدام چیزی نمی‌نویسد. ماژول‌ها به هیچ‌کدام نمی‌رسند. کافی است.
۴. دو خواندنِ engine از پیش بودند (M): در والدِ همین commit هم همان دو جمله در assistant/turn.rs و retention.rs هست. فقط حالا نام برده شده‌اند؛ بهتر است.
```

## 2027-01-01 · The change sets leave the kernel for karb-site, move 1 (016e6799e): yes, as it is; its tests run here
About: 35f1038d1..016e6799e (core changeset.rs beside crates/site, entity/mod.rs, site/library.rs, debt_guard.rs). Every function and every SQL text compared by a small script of mine. RUN, in my own container, at 016e6799e: `cargo test -p karb-site` (21 passed) and karb-core's debt_guard, table_writers, architecture and leaves_map (71 passed). No other test was run

```text
برای ۵، contract-file، F و ۱ · M = در کد دیدم، A = اجرا کردم، J = نظر

016e6799e: بله، بی تغییر.

۱. حرف‌به‌حرف؟ در رفتار بله (M)، در نوشته نه کاملاً، و همان که باید: هر تابع و هر جملهٔ پیام همان است. ده پرسشِ SQL از جایشان به src/store رفته‌اند، با همان متن و همان ترتیبِ مقدارها. در سه‌تای آن نامِ جدول که از
   def.table می‌آمد حالا نوشته شده: site_page؛ همان جدول.
۲. تأیید هنوز یک transaction است (M): زیرِ قفلِ نوشتن اول کهنگی، بعد آزمایشِ همهٔ قدم‌ها، بعد هر قدم با اختیارِ خودِ تأییدکننده، بعد «applied»، و یک commit. هر خطا همه را برمی‌گرداند. آزمون‌های کهنه، دوباره،
   رد و نیمه‌شکسته سبزند (A).
۳. نُه تابعِ pub دقیقاً فهرستِ F برای حرکتِ ۱ است (M). همه بیرون از sdk، پس ماژول به آنها نمی‌رسد؛ آزمون هر کدام را با صداکننده‌اش می‌سنجد و سبز است (A). ضعفِ کوچکش را خودش نوشته: pool و changed را از روی نامِ
   متغیر می‌شناسد. دو تای آخر (library::prepare و validate) با حرکتِ ۲ بسته شوند.
۴. نوشتن‌ها: ۲ در crates/site/src/store، فقط رو به پایین؛ kernel همان دو را کم دارد و جمع بالا نرفته (M، A). site_page آنجا فقط خوانده می‌شود.
با dev ِ امروز و با train/14 ‏1eaeaa09d تداخل ندارد (سنجیده شد).

حرکتِ ۲: آماده‌ام. برنامهٔ dev ‏589f91e7d ساخته شده و کتابخانه‌ها گرم‌اند. شناسهٔ سرِ تازه و commit ِ درست پیش از آن را بدهید.
```

## 2027-01-01 · db.sms()?.send_now, a message kept nowhere (01cb3daee): yes, with one word in its test
About: 01cb3daee (core capability/sms.rs, module_db.rs, tests/sms_now.rs), beside F's shape (docs/answers.md 4e3851f19, point 3) and the kavenegar, smsgate and mellipayamak senders; read, not run

```text
برای ۵، accounts و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

01cb3daee: بله، با یک کلمه در آزمون (شمارهٔ ۲). شکلش همان است که F نوشته.

۱. متن، شماره و کد جایی نمی‌ماند (M): در جدول و event نوشته نمی‌شود؛ خطا فقط یکی از شش نوع را می‌گوید، هرچند سرویس متن را در جوابش برگرداند یا وقت بگذرد. SmsNow و فرستنده‌ها Debug ندارند و سه فرستندهٔ
   پیامک چیزی در log نمی‌نویسند.
۲. هر ماژولی که Db دارد می‌تواند صدا بزند؛ فقط آزمون جلویش را می‌گیرد، با فهرستِ فایل‌ها، که امروز خالی است (M). برنامه‌های کنار را هم می‌بیند، چون همهٔ crates را می‌خواند.
   نامِ دیگر: متغیر هر نامی داشته باشد پیدا می‌شود، چون نامِ خودِ متد جسته می‌شود. ولی SmsNow::send_now(&sms, …) از آن می‌گذرد (M)، چون «‎.send_now(» را با نقطه می‌جوید.
   خط: به جای ‎".send_now("‎ فقط ‎"send_now"‎.
۳. «نه» را نمی‌پرسد: بالای Db::sms نوشته شده، همان‌جا که سازنده در را پیدا می‌کند: «هرگز برای خبر یا تبلیغ» (M). بس است.
۴. درونِ Tx نیست (M). سازنده‌ای که Db را هم دارد می‌تواند وسطِ یک Tx ِ باز صدایش بزند و زبان جلویش را نمی‌گیرد؛ نوشته شده که نکند. در خواندنِ follower همین را نگاه می‌کنم.

برای قدمِ بعد (J): «no answer» یعنی شاید رسیده باشد. follower آن را مثلِ شکست دوباره نفرستد؛ اگر لازم شد این نوع را جدا ببیند، از روی متن نخواند و از F یک نوعِ خطا بخواهد.
```

## 2027-01-01 · The five new lines of PERSONAL_FIELDS_GIVEN, 18 to 23 (ae6314834): yes to each; three hold no customer at all
About: bcdaf87d1..ae6314834 (appointments reads.rs and block_view.rs; server api/brief.rs and proactive.rs; core debt_guard.rs and named_read.rs), beside what the program read before; 13's join is not on GitHub, so not read. Read, not run

```text
برای ۵، r1 و ۱۳ · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

پنج خط است، نه سه: دو خط از code-c (که ۲۰ را می‌سازد) و سه خط از block. به هر پنج بله. همه را فقط خودِ برنامه می‌پرسد (for_the_program)؛ ماژولی که بپرسد برنامه را هنگامِ شروع نگه می‌دارد (M).

سه خطِ block: به صفحهٔ عمومیِ رزرو. هیچ‌کدام دربارهٔ مشتری نیست (M).
· providers: id name title: نامِ کارکنانی که صاحبِ سایت برای رزرو گذاشته؛ همان که امروز هم در صفحه است.
· services: id name: نامِ خدمت.
· view: شمارنده آن را به خاطرِ کلمهٔ note در empty_note گرفته. انتخاب‌های خودِ بازدیدکننده و جمله‌های صفحه است؛ نه نام، نه شماره.

دو خطِ دیگر: یک مشتری، فقط به برنامهٔ سرور.
· appointments.contact: mobile local_date: برای «گزارشِ امروز». شماره را کسی می‌بیند که حقِ همان گزارش را دارد، تا پیش از «بفرست» بداند به چه کسی می‌رود؛ جواب در cache نمی‌ماند. لازم است (M).
· appointments.to_approve: id start_at mobile body: برای کارتِ «نوبتِ فردا تأیید نشده». شماره از سرور بیرون نمی‌رود: فقط hash ِ آن برای «همین آدم امروز کارتِ دیگری نگیرد» نگه داشته می‌شود؛ body متنِ همان پیامک روی کارت است (M).
هر دو کمتر از پیش می‌دهند: تا امروز برنامه برای کارت‌ها کلِ رکوردِ نوبت را می‌گرفت، حالا چهار فیلد (M). به دستیار و log نمی‌رسد؛ خطاها نامِ کسی را نمی‌گویند (M).

دو ریزه، نه مانع:
· توضیحِ بالای فهرست باید برای هر خط بگوید به چه کسی می‌رسد و از این پنج چیزی نمی‌گوید (M). دو سطر افزوده شود: block به صفحهٔ عمومی، contact و to_approve به خودِ برنامه.
· appointments.seeded و written_hours در تابعِ for_the_program‌اند ولی خودِ نشان را ندارند (M)؛ چیزی از آدمی نمی‌گویند. همان یک کلمه به هر دو افزوده شود.
```

## 2027-01-01 · Selling plans as its own library (c634aff41): yes, letter for letter. Messages known by their opt-out line (de8961617): yes
About: c634aff41 against its parent (core plans.rs beside crates/plans; packs pack.rs; debt_guard.rs), every function and every SQL text compared by a small script of mine; and 246dd2f11..de8961617 (core named_read.rs, outbox.rs, record_hook_calls.rs; engine brief.rs; crm take_back.rs), with m2's look at 0d577e35d; read, not run

```text
برای ۵، accounts، m1 و F · M = در کد دیدم یا با اسکریپت سنجیده شد، J = نظر · هیچ آزمونی اجرا نکردم

۱. karb-plans، c634aff41: بله، بی تغییر.
· حرف‌به‌حرف (M): همهٔ تابع‌ها و همهٔ متن‌های SQL و پیام‌ها یکی‌اند؛ تنها تفاوت نامِ مسیر است (crate:: به karb_core::). checkout، grant_tx و refund همان‌اند؛ شرطِ F برقرار است.
· karb-packs (M): پیش از این فقط می‌پرسید «این slug هست؟». حالا همهٔ طرح‌ها را، بایگانی‌شده‌ها هم، می‌گیرد و همان را می‌پرسد؛ جواب یکی است. ترتیب در آن نقشی ندارد.
· payment_intent فقط یک جا، در یک SELECT، خوانده می‌شود (M)؛ آزمونِ تازه نوشتن در آن و پرسیدنِ جدول‌های طرح از بیرون را قرمز می‌کند.

۲. no-withdraws-queued، de8961617: بله، بی تغییر.
· پیامکی که از راهِ crm رفته با خطِ لغو شناخته می‌شود و فقط اگر شمارهٔ گیرنده بسته باشد پس گرفته می‌شود (M)؛ پس پیامِ کسِ دیگر گرفته نمی‌شود.
· ASK_AGAIN ِ static رفته و جایش خواندنِ نام‌بردهٔ ‎<module>.ask_again آمده که هر ماژولی می‌تواند داشته باشد (M)؛ همان که خواسته بودم. «دوباره بفرست» زیرِ قفلِ نوشتن می‌پرسد، پس «نه» ِ همان لحظه هم دیده می‌شود، و خطا
  یعنی نفرست (M). هیچ ماژولی نمی‌تواند این پرسش را بکند؛ فقط خودِ برنامه.
· دو مرزِ m2 درست‌اند (M) و مانع نیستند. اولی مهم‌تر است: اگر صاحبِ سایت خطِ لغو را عوض یا خالی کند، پیام‌هایی که با خطِ قبلی در صف‌اند دیگر شناخته نمی‌شوند. درستِ کامل همان ستونِ outbox_id است (برای F)؛ شکلِ ذخیره
  عوض می‌شود، پس جدا.
```

## 2027-01-01 · The setup link issued anew, without a migration (3e16c61a4, #1661): yes, as it is
About: 3821da7ea..3e16c61a4 (core auth.rs, staff.rs; server main.rs); read, not run

```text
برای ۵ و provision-fixes · #1661 · M = در کد دیدم · چیزی اجرا نکردم

3e16c61a4: بله، بی تغییر.
· ردیفِ گذشته از وقت را هیچ‌کس نمی‌تواند به کار ببرد: وقت پیش از گذاشتنِ رمز سنجیده می‌شود و جواب همیشه «گذشته» است، بارِ دوم هم (M). فقط می‌گوید این آدم پیوندی داشته، پس می‌شود تازه‌ای ساخت.
· پیوندِ تازه همهٔ ردیف‌های کهنهٔ همان آدم را در همان نوشتن حذف می‌کند (M). به‌کاررفته مثلِ امروز حذف می‌شود و دیگر پیوندی نمی‌گیرد.
· migration ندارد، پس راهِ برگشت به v0.18.60 از این بابت باز است (M). 72 ساعت همان LINK_HOURS است.
```

## 2027-01-01 · Unknown fields, records and settings, in one head (6263239a5, #1652 and #1657): yes, after two lines in the readers beside the door
About: 97ed6bab9..6263239a5 (core settings/mod.rs, record_type.rs, records.rs, entity/mod.rs, notify.rs, translation.rs, record_hook_calls.rs), and every reader of a settings row or an exported record in crates/; read, not run

```text
برای ۵، contract-crate و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

6263239a5: بله، پس از دو خط.

۱. کلیدِ ناشناس کجا می‌رسد؟
· سایتِ عمومی: نه (M). منو، نام، ظاهر و زبان همه از typed_group یا فیلدِ نام‌برده خوانده می‌شوند.
· دستیار: نه (M). تنظیمات را با نوعش می‌خواند؛ changeset فقط ظاهر (theme) است که از قبل کلیدِ ناشناس را کنار می‌گذارد.
· get ِ بی‌نوع: یک خوانندهٔ واقعی دارد، GET ِ تنظیمات در داشبورد برای کسی که settings:read دارد؛ بقیه فقط شمارهٔ نسخه‌اش را می‌خواهند (M). برای صاحبِ سایت است؛ بماند.
· خروجی: بله، و اینجا خط لازم است (M). karb home export (crates/packs/src/home.rs) هم data ِ رکوردها و هم value ِ تنظیمات را خام از جدول می‌خواند و در پوشه‌ای می‌نویسد که برای git ساخته شده. قاعدهٔ خودش
  «فهرستِ بازبینی‌شده، نه همه‌چیز» است و فیلدهای داخلی را با نام برمی‌دارد؛ فیلدی را که این نسخه نمی‌شناسد نمی‌تواند بردارد. تا امروز آن کلید با اولین ذخیره می‌رفت؛ حالا می‌ماند.
  خط: پیش از نوشتن، known_only روی data و همان برای value. آزمون: رکورد و گروهی با کلیدِ marked؛ در هیچ فایلِ خروجی نباشد.
  (پشتیبانِ کاملِ سایت چیزِ دیگری است و همه را نگه می‌دارد.)

۲. اصلاحِ ‎{"x":1}: در خودِ typed_group کامل است (M). ولی یک خواننده بیرون مانده: server/src/status.rs، تابعِ alerts، ردیفِ notify را با serde_json::from_str مستقیم در NotifySettings می‌خواند که کلیدِ
   ناشناس را رد می‌کند. پس از برگشت، karb status تا همیشه می‌گوید «alerts: unreadable»، هرچند پیام‌ها درست می‌روند؛ پیش از این با اولین ذخیره درست می‌شد.
   خط: همان typed_group آنجا هم. بقیهٔ گروه‌ها را شمردم؛ جای دیگری نیست (M).
   دو مرزِ دانسته، نه مانع: ظاهر (TOLERANT) با هیچ کلیدِ آشنا مثلِ قبل پیش‌فرض را می‌دهد (M)؛ و گروهی که یکی از فیلدهایش در نسخهٔ تازه نامِ دیگری گرفته، برای همان فیلد پیش‌فرض می‌گیرد، بی هشدار (M).
   برای همین نامِ فیلد عوض نشود، مگر با راهِ change-of-shape (J).
رکوردها و Tx::forget همان‌اند که بله گفته بودم؛ فهرستِ صدازننده‌ها حالا همهٔ crates را می‌جوید (M).
```

## 2027-01-01 · The owner's setup link issued anew (4639ab920, #1661): yes to all three; before it goes in, without its migration
About: 3821da7ea..4639ab920 (core auth.rs, the migration, server main.rs, tests/setup_link.rs), beside db.rs and staff.rs; read, not run

```text
برای ۵ و provision-fixes · #1661 · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

4639ab920: هر سه پرسش بله. ولی پیش از ورود migration از آن برداشته شود (شمارهٔ ۴).

۱. پیوندِ کهنه در همان نوشتن حذف می‌شود که تازه ساخته می‌شود؛ اگر کسی همان لحظه کهنه را به کار ببرد، یکی از دو برنده است، نه هر دو (M). کسی که رمز گذاشته، شماره‌ای برای ورود دارد یا خاموش است چیزی نمی‌گیرد (M).
۲. token فقط روی stdout است؛ نه در log، نه در event، و در جدول فقط hash ِ آن (M). آزمون هر دو جدول را می‌جوید.
۳. فقط کسی که روی سرور فایلِ config و پوشهٔ داده را می‌خواند و می‌نویسد. نه نشانیِ وب دارد نه فرمانِ داشبورد یا دستیار (M). خودِ برنامه نمی‌پرسد چه کسی است؛ با کاربرِ خودِ سایت اجرا شود، نه root (J).

۴. migration راهِ برگشت را می‌بندد (M): از v0.18.60 تا اینجا تنها migration ِ تازه همین است، و برنامهٔ قبلی با migration ِ ناشناس بالا نمی‌آید. پس از این، برگشت به v0.18.60 فقط با پشتیبان.
   لازم هم نیست (M): redeemed_at چیزی نمی‌گوید که از پیش گفته نشده باشد. گذاشتنِ رمز با پیوند همان event ِ user.password_changed را می‌نویسد، و has_way_in همان را می‌پرسد.
   تغییر: فایلِ migration و مُهرش برود؛ redeem مثلِ امروز ردیف را حذف کند؛ فقط پیوندِ گذشته از وقت دیگر حذف نشود، تا بشود از نو فرستاد. در reissue شرطِ used برداشته شود. کسی که پیوند را به کار برده یا
   event دارد (Active) یا ردیفی ندارد (NoLink)؛ هر دو رد می‌شوند. آزمون‌ها همان بماند، جز نامِ ستون.
```

## 2026-12-31 · The data page as a part's addresses, step 2 (733235a5e): yes, as it is; of the two repairs of operator_home, train/11's stays
About: 3821da7ea..733235a5e (daftar part.rs and open.rs, core address/mod.rs and agent_door.rs, server addresses.rs, app.rs, agent.rs, and the tests) beside the routes it replaces and train/11 2d55b332c; read, not run

```text
برای ۵، mcp و ۱۳ · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

733235a5e: بله، بی تغییر.
۱. دستیار اول رد می‌شود: در reveal، export و query، owner_only پیش از خواندنِ محتوای بدنه و پیش از نامِ جدول است (M). فقط نوعِ بدنه (415) و بزرگی‌اش (413) زودتر گفته می‌شود و چیزی لو نمی‌دهد.
   جدول‌های پنهان: rows، یک ردیف، تاریخچه، reveal و export هر پنج از یک تابع (spec_for) می‌گذرند که هم حق را می‌پرسد هم withheld_tables را؛ query فهرست را جدا می‌گیرد (M). فهرستِ ماژول‌ها در هر درخواست از نو
   خوانده می‌شود، پس قفلِ تازه همان دم اثر دارد.
   حق‌ها همان قبلی‌اند: Actor::can همان است که policy می‌پرسید (M). no-store، nosniff و charset ِ CSV سر جایشان‌اند. هر دو شرطِ من برای query ِ خراب آمده است.
   ریزه، بعداً (J): پیامِ filters ِ ناخوانا هنوز متنِ serde را می‌گوید و می‌تواند مقدارِ فرستاده را به خودِ فرستنده برگرداند؛ مثلِ امروز.
۲. آزمون‌ها سست نشده‌اند (M).
   operator_home: همان چهار نشانی، همان 401، 403 و همان فیلدها؛ فقط خواندنِ کیف پول از سایتِ ساخته‌شده پرسیده می‌شود، چون آن نشانی دیگر در مسیرهای API نیست.
   person_callers: آزمون خودش می‌خواهد صدازننده نام برده شود؛ یک نام افزوده شده و من هر هفت نشانی‌اش را دیدم: چهار خواندن با Staff، سه POST با Person. هیچ‌کدام Key نیست.
   کدام operator_home بماند؟ train/11. هر دو همان را می‌پرسند (تنها نشانیِ ‎/v1/reads/ در فهرست همان کیف پول است)، و train/11 زودتر می‌رود؛ mcp تکهٔ خودش را بردارد.
با train/11 در address/mod.rs، role_reads.rs، operator_home.rs و LEAVES.md تداخل دارد؛ در address/mod.rs هر دو طرف بماند.
```

## 2026-12-31 · A machine's check-in as the module's address, Who::Machine (ab46d5f8c): yes, with one list in a test
About: 20eb4732c..ab46d5f8c (core address/who.rs and mod.rs, server addresses.rs and app.rs, fleet checkin.rs, room.rs, store.rs, fleet-proto sign.rs), beside the check-in it replaces; read, not run

```text
برای ۵، accounts و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

ab46d5f8c: بله، با یک خطِ آزمون.
۱. نشانیِ دیگری اشتباهی مالِ ماشین می‌شود؟ خودبه‌خود نه (M): باید خودش Who::Machine بگوید، POST باشد، زیرِ ‎/v1/ و بایت بگیرد؛ وگرنه برنامه بالا نمی‌آید. ماشین هیچ فرمانی اجرا نمی‌کند و فقط جدول‌های بی‌دفترِ
   خودِ ماژول را می‌نویسد.
   ولی هسته امضا را نمی‌سنجد؛ آن کارِ ماژول است. پس نشانیِ تازه‌ای که Machine بگوید و سنجش را جا بیندازد، دری باز است و هیچ آزمونی نامش را نمی‌آورد (M): فهرستِ tests/addresses.rs مهمان، مشتری و هرکس را
   نام می‌برد و Machine را رد می‌کند. خط: آنجا، روی modules_of_a_room، فهرستِ نشانی‌های Machine برابرِ ‎["/v1/fleet/checkin"]‎ باشد.
۲. کلیدِ نادرست یا نبوده چیزی می‌فهمد؟ نه (M): همه‌جا همان 401 ِ خالی، بدنهٔ بزرگ و query ِ خراب هم. log فقط نوعِ رد را می‌گوید. 503 فقط پس از امضای درست می‌آید.
   ترتیبِ سنجش‌ها همان قبلی است و حافظهٔ nonce و سهمیه فقط پس از امضای درست خرج می‌شود (M). ماژول کلیدِ امضا را نمی‌بیند، فقط چیزی که امضا می‌کند.
۳. بیرون از اتاقِ کنترل نشانی اصلاً ثبت نمی‌شود؛ با ماژولِ خاموش 401 ِ خالی، پیش از هر سنجشی (M).
```

## 2026-12-31 · Tx::forget (97ed6bab9, #1652): yes; it deletes nothing today that wasn't deleted before
About: 7f9f5507a..97ed6bab9 (core entity/mod.rs, module_db.rs, tests/forget.rs; charges records.rs); read, not run

```text
برای ۵، contract-crate و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

97ed6bab9: بله.
۱. فقط از پاک کردنِ یک آدم؟ بله (M): تنها صدازننده blank در charges است، برای charges.tenant.erase و برای پاک کردنِ مدت‌دارِ همان مستأجران.
   آزمونِ فهرست فقط «‎.forget(ctx,» را در modules، server و core می‌جوید (M)؛ صدا زدن با نامِ دیگر، یا از programهای کنار، از آن می‌گذرد. یک خط، نه مانع: «tx.forget(» را در همهٔ crates بجوید.
۲. امروز بیشتر از پیش حذف می‌کند؟ نه (M). مستأجر نسخه‌دار نیست، پس بخشِ «نسخه‌های پیشین» امروز به هیچ ردیفی نمی‌رسد؛ فقط صفحه و سندِ Studio نسخه‌دارند و هیچ‌کدام forget را صدا نمی‌زنند. کلیدِ ناشناس را
   هم همان نوشتن تا امروز می‌برد. پس اجازهٔ تازه‌ای از بنیان‌گذار نمی‌خواهد.
   روزی که یک رکوردِ نسخه‌دار به فهرست بیاید، بیشتر حذف می‌شود؛ آن روز پرسیده شود.
```

## 2026-12-31 · Four in one: the sweep's one head (cfaad4c9c) yes, the member list refused in the read itself (84f834621) yes, five refusals with a sentence (b16aa0945, #1654) yes, daftar's step 2 not there yet
About: 67f1e6426, f3b2e3d2f and the joined crates/files at cfaad4c9c; 15e60ee1d..84f834621 (core named_read.rs, server views.rs); b16aa0945 (core site/library.rs, appointments, fleet, redirects, seo, the dashboard's messages); read, not run

```text
برای ۵، m2، mcp و worker 1 · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

۱. sweep-one-head، cfaad4c9c: بله، بی تغییر.
· ردیفی که همان لحظه خراب می‌شود تنها کنار می‌ماند و نامش در log می‌آید؛ بقیه می‌روند. خطای خودِ دیتابیس هنوز جارو را نگه می‌دارد (M).
· آپلودِ برداشته‌شده فقط پس از یک ساعت پس داده می‌شود (M).
· پیوسته با کارِ k1 همان است که خواستم: complete، reject و clear_deleted از k1، و take از m2 (M).
۲. shell-people-only، 84f834621: بله، بی تغییر. پرسش پیش از هر خواندن است؛ هر درِ تازه هم از آن می‌گذرد، و خواندن بی نامِ کسی هم رد می‌شود (M).
۳. refusals، b16aa0945: بله، بی تغییر. هیچ جمله‌ای زیاد نمی‌گوید (M): نه نامِ کسی، نه ردیفِ دیگر، نه شماره. redirect.loop فقط نشانیِ خودِ فرستنده را برمی‌گرداند؛ slot.taken همان است که بازدیدکننده
   امروز هم می‌شنود.
   نوبتِ بازدیدکننده همان جوابِ قبل را می‌گیرد: hook_error در confirm.rs کد را هنوز در متنِ خطا پیدا می‌کند (M). بعداً (J): به جای متن، خودِ نوعِ خطا را بخواند.
   با shell-people-only فقط در عددِ architecture.rs تداخل دارد.
۴. daftar، گامِ ۲: هنوز سری نیست (claude/shell-daftar روی bdf1e4ad4، همان گامِ ۱ است). آزمونِ دستیار که خواستم در 7bcc82b5e آمده. وقتی گام رسید: اول owner_only، بعد withheld_tables در هر پنج راه.
```

## 2026-12-31 · A save keeps the fields it doesn't know (7f9f5507a, #1652): yes, after one change for erasing. The same value said twice (cb3f318f3): yes
About: 3f7c3438d..7f9f5507a and 40498e469..cb3f318f3 (core entity/mod.rs; crm said_no.rs; the dashboard's messages), and every tx.update of the modules; read, not run

```text
برای ۵، contract-crate، m1 و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

۱. keep-unknown، 7f9f5507a: بله، پس از یک تغییر برای پاک کردن.
· از ردّی می‌گذرد؟ نه (M). کلیدِ ناشناس فقط از ردیفِ ذخیره‌شده می‌ماند، هرگز از ورودی. نامِ دیگری از یک فیلدِ قفل هم فقط یک کلیدِ ناشناس است که هیچ برنامه‌ای نمی‌خواند. نه در event می‌آید، نه به hook می‌رسد.
  به دستیار و صفحهٔ عمومی هم نمی‌رسد، چون آن دو فقط فیلدهای نام‌برده را می‌دهند.
· دادهٔ یک نفر که باید پاک می‌شد؟ یک جا بله (M): charges، تابعِ blank (برای charges.tenant.erase و برای پاک کردنِ مدت‌دار). ردیف می‌ماند و فقط name و phone خالی می‌شوند. امروز همان نوشتن کلیدِ ناشناس را
  هم می‌برد؛ از این پس می‌ماند. اگر نسخهٔ تازه‌تر مثلاً یک email افزوده باشد و سایت برگشته باشد، «پاک شد» می‌گوید و email هست. سندِ طرح هم فقط «با ردیف می‌رود» را دیده.
  تغییر: نوشتنی که برای پاک کردنِ یک آدم است کلیدهای ناشناس را نگه ندارد. جای پیشنهادی: یک راهِ جدا روی Tx، کنارِ update، که set_aside را صدا می‌زند ولی چیزی برنمی‌گرداند؛ نامش با F. آزمون: مستأجری با
  کلیدِ ناشناس، پس از erase هیچ جای دیتابیس نیست.
  جای دیگری از این جنس ندیدم: بقیه یا ردیف را حذف می‌کنند یا فیلدی را برای کار عوض می‌کنند.
· یک قاعده کنارش نوشته شود (M): فیلدِ رکورد serde alias نگیرد. نامِ قدیمی در schema نیست، پس ناشناس شمرده و از ورودی برداشته می‌شود و مقدارش گم می‌شود. امروز هیچ رکوردی alias ندارد.

۲. no-closes-chat، cb3f318f3: بله، بی تغییر.
· یک مقدار دو بار: ردیف سالم است؛ SQL و برنامه هر دو همان را می‌خوانند (M).
· دو مقدارِ متفاوت: record.two_values؛ کار هر ردیفِ دیگر ادامه دارد، چون row_fault آن را خطای همان ردیف می‌داند (M). پیام نه مقدار را می‌گوید نه نامِ کسی را. راهِ بیرون فرمِ خودِ پرونده است.
· 700.0 همان 700 است (M).

پیوستنِ این دو (M): هر دو checked_update را عوض کرده‌اند و تداخل دارند. ترتیبِ درست: اول ردیف سنجیده شود (as_record)، بعد set_aside. ردیفی که خوانده نمی‌شود و آدمی از نو می‌نویسدش، کلیدِ ناشناس نگه نمی‌دارد.
```

## 2026-12-31 · The data page as a module's addresses, before step 2 (tests at 9a0e21990): both changes accepted
About: 9a0e21990 (server api/daftar.rs, addresses.rs, tests/daftar.rs; the dashboard's lib/api/daftar.ts); read, not run

```text
برای ۵ و mcp · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

(الف) پذیرفته است: داشبورد به متنِ آن ۴۰۰ تکیه نمی‌کند (M). دو شرط: مقدارِ فرستاده در problem برنگردد، فقط نامِ فیلد؛ و حقِ جدول پیش از خواندنِ query پرسیده شود.
(ب) پذیرفته است: داشبورد فایل را blob می‌گیرد، نه از سربرگ‌ها، و BOM زبانش را می‌گوید (M). no-store از خودِ در می‌آید، چون نشانی مالِ کارکنان است (M)؛ در آزمون بماند. nosniff و CSP بهترند.
یک خطِ کم در آزمون‌ها (M): «اول حق، بعد بدنه» فقط با آدمِ بی حق سنجیده شده. همان سه POST با دستیاری که همهٔ حق‌ها را دارد و بدنهٔ خراب هم باید 403 بدهد؛ قاعدهٔ owner_only همین است و در جابه‌جایی زود گم می‌شود.
گامِ ۲ را وقتی آمد می‌خوانم؛ آنجا اول همین را نگاه می‌کنم، بعد withheld_tables در هر پنج راه.
```

## 2026-12-31 · A row written while the sweep is at work (0b0183bd9): yes to both commits, joined by hand with k1's. A "no" that is always written (246dd2f11): yes; ASK_AGAIN is needed, its way of registering is for F
About: 970b48d1f..246dd2f11 (core outbox.rs; crm take_back.rs, said_no.rs; channels send.rs) and 14768780a, 0b0183bd9 (core retention.rs, entity/mod.rs; crates/files); read. The contacts' rule, asked of all and then again of one row, was timed on made-up tables in my own SQLite 3.55 with the site's indexes; no repository test was run

```text
برای ۵، m1، m2، k1 و F · M = در کد دیدم یا امتحان شد، J = نظر

۱. no-withdraws-queued، 246dd2f11: بله.
· «نه» حالا می‌ماند، هرچند نشود پرسید چه در راه است؛ feed هر دقیقه دوباره می‌پرسد. نیم‌حرف هم دیگر خطا نیست، در crm و در گفت‌وگوها (M).
· ASK_AGAIN لازم است؟ بله، برای دو حالت (M): تا وقتی یک «نه» خوانده نمی‌شود، چیزی پس گرفته نمی‌شود و «دوباره بفرست» باز می‌بود؛ و تا یک دقیقه پس از «نه»، پیامی که همان وقت شکست خورده.
  راهی که همین را بکند امروز در هسته نیست (M).
· شیوه‌اش (برای F، J): این اولین static ِ هسته است که سیم‌کشی پُرش می‌کند؛ یک جا دارد، ماژولِ دوم بی‌صدا جا می‌ماند (let _ = set). راهِ آشنا یک متد روی ModuleBuilder است، کنارِ waiting و readiness، که
  چند ماژول بتوانند جواب بدهند و اولین «نه» کافی باشد. مانعِ ورود نیست، اگر F بگوید بعداً.

۲. retention-goes-on، 14768780a و 0b0183bd9: بله.
· از هر راه؟ بله، هر جا که اول می‌پرسد و بعد حذف می‌کند (M):
  رکوردها: همان پرسش در همان نوشتن، در هر دو شکلش. آپلودِ باز: اول برای خودش برمی‌دارد، بعد بایت‌ها. حسابِ عضو: از قبل در نوشتن دوباره می‌پرسد. ردیف‌های عضوِ پاک‌شده: صاحبشان دیگر نیست.
  جدول‌های خودِ هسته و موتور: پرسش و حذف یک جمله‌اند.
· قطع در میانه: آپلودی که برداشته و نیمه مانده با نشانه‌اش شناخته و دورِ بعد برداشته می‌شود (M).
· هزینه: پرسشِ دوباره برای هر ردیفی که می‌رود کمتر از ۰٫۰۵ میلی‌ثانیه، با ۱۰۰۰ و ۳۰۰۰ مخاطب و indexهای سایت (M). پس زمانِ جارو همان نوشتن‌هاست. جدولِ زمان در صفحه پیش از این دو commit گرفته شده؛ یک بار
  دیگر گرفته شود.
· پیوستن: با files-step-ready-once (889674d5a) در crates/files تداخل دارد و هر دو complete_upload را عوض کرده‌اند (M). با دست: از k1 همهٔ complete، reject و clear_deleted؛ از m2 فقط TAKE، TAKEN، take و
  حلقهٔ sweep، و فیلترِ upload_id ِ خالی در abort_row. unfinished ِ m2 همان کارِ clear_deleted است؛ یکی بماند. هر دو دسته آزمون روی پیوسته اجرا شود.
· حذف می‌کند: فقط با انتشاری که بنیان‌گذار بگوید، و شبِ اول شاید یک‌جا زیاد برود.
```

## 2026-12-31 · Files: only an open upload can be refused (889674d5a): yes. The views' door and the member list: the place is right, seen from outside
About: 16e08f28f and 776bbcbed (crates/files lib.rs, store/object.rs, tests/storage.rs); and, for the door, agent_door.rs and crates/views on claude/shell-views-pin ee0528dbb held against views.rs, kernel_reads.rs and named_read.rs on claude/batch-10 84e6b14f2. 13's join 6377d54b3 is not on GitHub yet, so not read. Read, not run

```text
برای ۵، k1 و ۱۳ · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

۱. files، 889674d5a: بله، بی تغییر.
· عکسِ کوچکی که پس گرفته می‌شود اندازه‌هایش را هم می‌برد (M).
· رد کردن فقط ردیفِ uploading را حذف‌شده می‌کند؛ فایلی که دیگری تمام کرده می‌ماند و جواب است، بی event ِ «rejected» (M). هر دو آزمون دارند.
یک ریزه، جدا (M): حالا اول ردیف حذف‌شده می‌شود و بعد بایت‌ها می‌روند. اگر پاک کردنِ بایت خطا بدهد فقط warn است و کسی دوباره نمی‌کوشد؛ پیش از این ردیف باز می‌ماند و جارو بعداً می‌بُردش. نادر است؛ جارو
روزی ردیف‌های حذف‌شده‌ای را که هنوز بایت دارند هم ببیند (J).

۲. درِ نماها: جای پرسش درست است، پس از حق و پیش از فیلترها؛ همان ترتیبِ batch-10 (M). حکمِ خودِ join را پس از رسیدنِ شناسه می‌دهم.
قاعده‌های دیگرِ batch-10 را یکی‌یکی با این در سنجیدم (M):
· حقِ خواندنِ هسته (wallet:read و …): همان سیاست پرسیده می‌شود. · روشن بودنِ «kernel»: is_enabled آن را همیشه روشن می‌داند. · نامِ ناشناس ۴۰۴ و فیلترِ ناشناس رد. · فقط فیلدهای گفته‌شده بیرون می‌آید (given).
· جوابِ خواندن در cache نمی‌ماند: درِ نشانی‌ها no-store را برای کارکنان می‌گذارد.
پس جز people_only چیزی گم نمی‌شد.
پیشنهاد (J، برای F): people_only در خودِ Reads::screen پرسیده شود، جایی که ctx هست، نه در هر در جدا. این بار یک در نزدیک بود آن را بی‌صدا رد کند؛ درِ بعدی هم می‌تواند.
```

## 2026-12-31 · The lock one waiter at a time, and the change-over (aa4b0a335, 65799859f; mac-check ceb81258): yes to both
About: the two differences 51ea62b5a..aa4b0a335 and eac1afd4c..65799859f, scripts only; read. free_e2e, take_e2e and give_e2e were run alone, two and three waiters at once, 120 rounds each; no test of the repository was run

```text
برای ۵، CI throughput و ۱ · M = در کد دیدم یا امتحان شد، J = نظر

aa4b0a335 و 65799859f: بله، بی تغییر. mac-check در هر دو یکی است: ceb81258 (M).
· یک منتظر در هر لحظه قفلِ مُرده را برمی‌دارد و پیش از آن دوباره شماره را نگاه می‌کند؛ در آزمایشِ خودم هیچ قفلی از زنده‌ای گرفته نشد، با دو و با سه منتظر (M).
· کسی که درست در همان لحظه کشته شود بعدی را نگه نمی‌دارد، و منتظر می‌گوید منتظرِ کیست (M).
· check-share همان تابع را از mac-check می‌گیرد (M). ایستادنِ هر شش حلقه پیش از merge در صفحهٔ six-way-split هست (M).
یک چیز مانده، نه در scripts: docs/handover/queue-change-over.md هنوز 4ca4256ed و 47182371 را می‌گوید و «‎--once ایستادن نمی‌خواهد». پیش از عوض کردن پاک شود یا فقط به صفحهٔ six-way-split اشاره کند.
```

## 2026-12-31 · #603, the settings' history is cleaned at the server's start only (04c4f52cc): yes, as it is
About: 5ff8b4f81..04c4f52cc (server app.rs, tests/settings_history.rs); read, not run

```text
برای ۵، contract-crate، F و ۱۵ · M = در کد دیدم · چیزی اجرا نکردم

04c4f52cc: بله، بی تغییر.
· فقط در build_app_with صدا زده می‌شود و تنها شروعِ سرور به آن می‌رسد؛ فرمان‌های یک‌باره از build_state می‌روند و دیگر پاک نمی‌کنند (M).
· خطا در log می‌آید و سایت بالا می‌آید؛ نوشتن یک transaction است، پس یا همه یا هیچ، و شروعِ بعدی دوباره می‌کوشد (M).
· آزمون هر سه را می‌پرسد: فرمان، شروعِ ناموفق، شروعِ بعدی (M).
با dev در دو فایلِ شمارش تداخل دارد (architecture.rs و LEAVES.md)، نه در خودِ کار.
پیش از انتشار: v0.18.59 روی پایگاهِ پاک‌شده (۱۵)، پشتیبان، و اجازهٔ بنیان‌گذار؛ برگشت ندارد.
```

## 2026-12-31 · One mac-check, the browser lock with its owner, and the change-over (51ea62b5a, eac1afd4c): yes to both; before the change-over, one page to put right and one line to add
About: 47d0b8454..51ea62b5a, a0a8c3926..eac1afd4c, ci-merge and check-verdict as they stand, docs/handover/queue-change-over.md at e8bfa7b88; read. take_e2e and give_e2e were taken from the source and run alone, two and three waiters at once, 250 rounds each; no test of the repository was run

```text
برای ۵، CI throughput، worker 3 و ۱ · M = در کد دیدم یا امتحان شد، J = نظر

51ea62b5a و eac1afd4c: بله. دو چیزِ شمارهٔ ۳ پیش از عوض کردنِ ماشین‌ها لازم است.

۱. آزمونِ «دو تابع یکی‌اند»: خودِ مقایسه چیزی نشان نمی‌دهد (M): هر دو طرف با همان sed از همان فایل برداشته می‌شوند. آنچه واقعاً نگه می‌دارد سه چیزِ دیگر است و کافی است: تابع فقط یک جا نوشته شده، شمارشِ
   ‎^holds() {$ می‌گوید دومی نیست، و mac-check و check-share ِ واقعی با سرِ درست و نادرست آزموده می‌شوند. mac-check ِ بی تابع هم صف را نگه می‌دارد. کم: queue-status در آن شمارش نیست؛ در نسخهٔ
   ماشین‌ها افزوده شود.
۲. قفلِ مرورگر (M):
   · مُرده‌ای برای همیشه؟ روی شش ماشین نه: check-share شمارهٔ مُرده، شماره‌ای که پس از روشن شدنِ دوباره مالِ برنامهٔ دیگری است و قفلِ بی شماره را آزاد می‌کند. جایی که mac-check تنها اجرا شود، دو حالتِ
     نادر می‌ماند: کشته شدن میانِ mkdir و نوشتنِ شماره، و همان شمارهٔ تکراری. آنجا بی‌صدا منتظر می‌ماند؛ بهتر (J): یک بار بگوید منتظرِ چه شماره‌ای است.
   · زنده‌ای از دست بدهد؟ اگر دو نفر با هم قفلِ یک مُرده را ببینند، بله: دومی قفلِ تازهٔ اولی را برمی‌دارد. در ۲۵۰ دور، ۴۴ بار با دو منتظر و ۹۳ بار با سه. روی یک ماشین دو mac-check با هم نیستند
     (mac-check.lock)، پس می‌ماند mac-check و نگهبانِ check-share در یک لحظه: بسیار نادر. مانع نیست. درستش در take_e2e، صفر بار در همان ۲۵۰ دور:
        if mkdir "$e2e.taking" 2>/dev/null; then
          [ "$(cat "$e2e/pid" 2>/dev/null)" != "$p" ] || { rm -f "$e2e/pid"; rmdir "$e2e" 2>/dev/null; }
          rmdir "$e2e.taking"
        else sleep 1; fi
     نشانهٔ mac-check با آن عوض می‌شود؛ پس یا حالا، یا با تغییرِ بعدیِ همین فایل، نه جدا.
۳. عوض کردن:
   · دو بار شمردن: نه (M). داور فقط نشانهٔ mac-check ِ خودِ dev را می‌شمارد.
   · سرخِ فراموش‌شده: یک لحظه هست (M). پس از merge و پیش از عوض شدنِ ماشین، ماشینِ کهنه می‌تواند سری را که dev ِ تازه را گرفته بیازماید. سرخش نشانهٔ کهنه دارد، داور کنارش می‌گذارد و سبزِ تازه جایش را
     می‌گیرد. صفحه می‌گوید حلقهٔ ‎--once ایستادن نمی‌خواهد؛ همین جا می‌خواهد. خط: «هر شش حلقه پیش از merge بایستد و هر کدام پس از عوض شدن دوباره راه بیفتد».
   · صفحهٔ docs/handover/queue-change-over.md هنوز نسخهٔ قبلی را می‌گوید (M): 4ca4256ed، نشانهٔ 47182371 و holds.sh. اگر ماشینی از روی آن عوض شود، همهٔ نتیجه‌هایش کنار می‌رود. باید eac1afd4c و
     d6ba5859 باشد. صفحهٔ six-way-split درست است؛ یکی بماند.
```

## 2026-12-31 · A side table keyed by a number (9cb557826) and its two uses (ff8ba3e1c, #1642): yes, as they are
About: 84e6b14f2..ff8ba3e1c (core side_table.rs; crm notice.rs, nudge.rs) and crm.offer.opened in every tag from v0.18.28 to v0.18.60; read. How SQLite stores such a key was tried on my own SQLite 3.55

```text
برای ۵ و worker 1 · #1642 · M = در کد دیدم یا روی SQLite امتحان شد

بله، هر دو بی تغییر.
· ردیفِ کهنه همان می‌ماند: کلید که به شکلِ متن برسد در ستونِ INTEGER عدد می‌شود، همان ردیف را پیدا می‌کند و دومی ساخته نمی‌شود (M). «seven» همچنان رد می‌شود.
· نسخه‌های منتشرشده: چیزی گم نشده. از v0.18.28 تا v0.18.60 همان INSERT ِ خام است و درست می‌نویسد (M). آزمونِ موفقیت هم بوده: crates/server/tests/proactive.rs باز کردنِ صفحه را می‌شمارد.
```

## 2026-12-31 · A "no" takes back what is on its way (no-withdraws-queued 970b48d1f): yes, after one change
About: 40498e469..970b48d1f (crm take_back.rs, said_no.rs, lib.rs, notice.rs, outreach.rs; channels send.rs; core outbox.rs); read. The question of take_back.rs was run on made-up rows in my own SQLite 3.55; no repository test was run

```text
برای ۵ و m1 · M = در کد دیدم یا روی SQLite امتحان شد، J = نظر

970b48d1f: بله، پس از شمارهٔ ۳.

۱. پیامِ کسِ دیگر؟ نه (M). فقط پیامی که crm یا گفت‌وگوها در صف گذاشته‌اند، و فقط اگر همان قاعدهٔ پیش از فرستادن آن را بسته بداند: خودِ شماره یا گفت‌وگو، یا کسب‌وکارش. پس پیام به همکارِ همان
   کسب‌وکار هم پس گرفته می‌شود؛ همان‌طور که امروز هم تازه‌اش نمی‌رود.
۲. پیامی که همان لحظه در دستِ فرستنده است: دو بار نمی‌رود (M). ولی همیشه «یک دقیقه‌ای» گرفته نمی‌شود: پس از خطای اول ۳۰ ثانیه و پس از دومی ۱۲۰ ثانیه منتظر می‌ماند، و withdraw هر ردیفی را که
   نوبتش تا ۱۲۰ ثانیهٔ دیگر است رها می‌کند. وقتی نوبتش رسید، فرستنده شاید زودتر از crm.notice.feed برسد و پیام پس از «نه» برود. از خطای سوم به بعد گرفته می‌شود. نادر است و مانع نیست؛ جملهٔ صفحه
   درست شود. درستِ کامل در هسته است (J، برای F): withdraw متنِ چنین ردیفی را خالی کند و فرستنده ردیفِ بی متن را برندارد.
۳. «نه» گم شود؟ در یک حالت بله (M): take_back درونِ همان نوشتن است و خطایش «نه» را هم برمی‌گرداند. مثال، امتحان شد: معامله‌ای با نیم‌حرف در business و پیش‌نویسِ در صف؛ CAST AS TEXT خطا می‌دهد
   و آن وقت «نه» ِ هیچ‌کس ثبت نمی‌شود. JSON ِ خراب درست رد می‌شود.
   تغییر، در stop_the_rest: اگر closed_unsent (که فقط می‌خواند) خطا داد، warn بنویس و Ok برگردان؛ «نه» می‌ماند و feed هر دقیقه دوباره می‌پرسد. خطای خودِ withdraw مثلِ حالا بالا برود. و در همان
   پرسش و در channels::queued، BLOB به جای TEXT، مثلِ known؛ وگرنه feed هم هر دقیقه با همان خطا می‌ایستد.
   آزمون: همان ردیفِ خراب، و «نه» ِ یک نفرِ دیگر که باید ثبت شود.
```

## 2026-12-31 · An unreadable contact and its time (77d4621fc): yes, one line for a rare row. The queue's repair (47d0b8454): yes
About: 6699b291f..77d4621fc (crm said_no.rs) and a03a87df4..47d0b8454 (check-queue and its test); read. The retention rule was taken from the source and run on made-up rows in my own SQLite 3.55; no repository test was run

```text
برای ۵، m2 و worker 3 · M = در کد دیدم یا روی SQLite امتحان شد، J = نظر

۱. contact-retention 77d4621fc: بله. هر دو سوراخ بسته است.
هفده ردیفِ خراب ساختم (کلیدِ دوباره، نیمه، بایت، «نه» به شکل‌های گوناگون) و هر کدام را در هفت وضع پرسیدم (M):
· معامله یا کارِ تازه: هیچ ردیفِ خرابی نمی‌رود، با کلیدِ دوباره هم.
· «نه» در خودِ ردیف که log نمی‌داند: می‌ماند، اولی باشد یا دومی، متن باشد یا با ‎\u0074 نوشته.
· بی log، بی کسب‌وکار، یا با نامِ کسب‌وکارِ دیگر: می‌ماند.
· «نه» که کسب‌وکار هم دارد: می‌رود، و «نه» همان‌جا می‌ماند. درست است.
یک حالتِ نادر مانده: ردیفی که JSON ِ درست است ولی object نیست، مثلِ ‎[{"do_not_contact":true}]؛ «نه»اش پرسیده نمی‌شود و می‌رود. یک خط، امتحان شد و جز همین دو ردیفِ آزمون چیزی را عوض نکرد:
   به جای  json_valid(t.data)  در آخرین AND:
   CASE WHEN json_valid(t.data) THEN json_type(t.data) = 'object' END
هیچ برنامهٔ ما چنین ردیفی نمی‌نویسد (J)؛ پس مانع نیست، با سرِ بعدی بیاید.

۲. holds-on-dev 47d0b8454: بله، بی تغییر.
· در تساوی شمارِ همهٔ commitها می‌گوید کدام زیری است (M).
· اگر dev وسطِ کار فایلی بگیرد، تکه کنار می‌رود و ماشین می‌ماند؛ dev پیش از این حکم از نو گرفته می‌شود، پس ماشینِ واقعاً خراب همچنان می‌ایستد (M).
پرسشم دربارهٔ نسخهٔ نصب‌شده (try/* و queue-status) هنوز پیش از نصب جواب می‌خواهد.
```

## 2026-12-31 · The founder's answer: with a contact that goes, its Bale chat opens again too, as its number does
About: the founder's words in F2's window, 31 December 2026: «مثل شماره باز شود»; no code read for this

```text
برای ۵، m1، m2 و F

پرسیدم: اگر مخاطبی که «نه» گفته حذف شود، گفت‌وگوی بله‌اش زیرِ کسب‌وکارِ دیگر باز شود، مثلِ شماره؟
بنیان‌گذار: «مثل شماره باز شود».

یعنی شماره و گفت‌وگوی بله یک قاعده دارند: «نه» با رکوردِ مخاطب می‌ماند و با حذفِ آن می‌رود. جای جدایی برای نگه داشتنِ گفت‌وگوی بسته لازم نیست.
این فقط جوابِ همین پرسش است، نه اجازهٔ merge یا انتشار.
```

## 2026-12-31 · Only a positive number is one person's chat (no-closes-chat 40498e469): yes
About: 56c87a13c..40498e469 (crm said_no.rs, tests/closed_chat.rs); read, not run

```text
برای ۵، m1 و F · M = در کد دیدم · چیزی اجرا نکردم

40498e469: بله، بی تغییر.
فقط شناسهٔ عددیِ مثبت از یک گفت‌وگو به کسب‌وکارِ دیگر می‌رسد؛ گروه، نام، صفر و ناخوانا فقط خودشان را می‌بندند، هر جا که باشند (M). با نام چیزی از دست نمی‌رود: فرستندهٔ بله خودش فقط عدد
می‌پذیرد (M).
```

## 2026-12-31 · Only an open upload becomes a file (65699bb7c): yes, with one line. Three names in the test of the approved runs: yes
About: 3f7c3438d..65699bb7c (crates/files lib.rs, store/object.rs, tests/storage.rs; disk and s3 beside it); every_approved_run_leaves_its_mark on dev and ALWAYS_REFUSED on claude/batch-9; read, not run. 13's own join of that test is not on GitHub: I read the same form in 05705b1fa

```text
برای ۵، ۱۳ و سازندهٔ files · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

۱. files، 65699bb7c: بله، با یک خط.
· READY فقط ردیفِ uploading را می‌گیرد؛ صفر ردیف یعنی «پیدا نشد»، پیش از event و پیش از پول (M).
· دو نفر با هم: دومی همان فایل را جواب می‌گیرد و دوباره نمی‌شمارد (M).
· حذف وسطِ کار: ردیف حذف‌شده می‌ماند و هر چه بعد برسد هم می‌رود (M).
خط: در putِ سرور (‎if let Err(e) = stored.await) هنوز فقط blob.delete(&key) است. mark_ready حالا درونِ همان stored است، پس از ساختنِ اندازه‌های کوچک؛ اگر رد شود، اندازه‌ها می‌مانند و دیگر
کسی پاکشان نمی‌کند (M). به جایش: let _ = self.drop_bytes(&id, &key).await;
جدا و از پیش (M): mark_deleted نمی‌پرسد ردیف در چه حالی است. اگر دومی از complete_multipart رد شود و ساختنِ اندازه‌هایش خطا بخورد، فایلی را که اولی تمام کرده حذف می‌کند. روی disk نمی‌شود؛ روی
S3 شاید (J). درستش: در آن دو راهِ «rejected» فقط ردیفِ uploading حذف شود.

۲. سه نام در every_approved_run_leaves_its_mark: بله.
· برای بقیه چیزی سست نمی‌شود: هر نامِ دیگر همان راهِ قبل را می‌رود (M).
· برای این سه سخت‌تر است: رد شدن با همان جمله، هیچ تغییر، هیچ تماس. روزی که یکی‌شان دوباره اجرا شود، قرمز می‌شود (M).
· سه نام، نه الگو: الگو فرمانِ تازه را بی‌صدا معاف می‌کند. #1635 هشت نامِ channels را هم به همین فهرست می‌آورد؛ در پرسش از بنیان‌گذار گفته شود.
```

## 2026-12-31 · The queue's repair from dev (a03a87df4, #1638): yes, with one word in the sort; and one question about which queue the machines run
About: a03a87df4 (check-queue, check-share, holds.sh, mac-check and their tests), check-verdict and ci-merge beside it; read. The counting was tried on a small repository of mine; no script of the repository was run

```text
برای ۵ و worker 3 · #1638 · M = در کد دیدم یا امتحان شد، J = نظر

a03a87df4: بله، پس از شمارهٔ ۲.

۱. ماشینی خودش را خاموش می‌کند؟ به آن دلیل که گفته بودم نه (M): check-share و mac-check حالا همان holds را می‌پرسند، و آزمون با check-share و mac-check ِ واقعی است.
   یک فاصلهٔ کوتاه می‌ماند (M): اگر dev میانِ تصمیمِ صف و fetch ِ check-share فایلی بگیرد که سر ندارد، check-share می‌ایستد و صف باز می‌گوید «this machine stops». امروز هم همین است. شاخهٔ
   تازه‌ترِ صف (c7cccb2b6) این را «dropped» می‌گوید و ادامه می‌دهد؛ همان چند خط اینجا هم بیاید.
۲. ترتیبِ ردیف (M): سری که روی دیگری است commit ِ بیشتری دارد و پشتِ آن می‌آید. جز یک حالت: اگر رویی فقط یک merge افزوده باشد، شمارِ هر دو یکی است و hash ترتیب را می‌گوید. آن وقت شاید رویی
   جلو بیفتد و زیری «passed over» شود. گم نمی‌شود، چون درونِ رویی هست و log هم می‌گوید، ولی زیری دیگر تنها آزموده نمی‌شود.
   درستش یک کلمه: شمارِ همهٔ commitها کلیدِ دوم باشد (sort -n -k1,1 -k2,2).
۳. نشانهٔ checker (M): صف، ci-draw و داور هر سه با یک نشانه می‌شمارند. سبزِ کهنه و سرخِ کهنه هر دو کنار می‌روند و همهٔ تکه‌ها از نو؛ پس سرخی فراموش نمی‌شود و چیزی دو بار شمرده نمی‌شود.

پرسش، پیش از نصب (M): این سر از dev ساخته شده و check-queue ِ آن try/*، queue-status و drafts را ندارد؛ شاخهٔ c7cccb2b6 دارد. اگر ماشین‌ها امروز آن یکی را می‌رانند، نصبِ این یکی آن‌ها را برمی‌دارد.
کدام نصب است؟
```

## 2026-12-31 · Channels: the hook asks the command, the seal goes (05705b1fa, #1635): yes, as it is
About: a5becc831..05705b1fa (channels guard.rs, records.rs, send.rs, reply.rs, views.rs; kernel_invariants.rs); read, not run

```text
برای ۵ و worker 1 · #1635 · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

05705b1fa: بله، بی تغییر.

۱. راهِ درستی چیزی از دست نمی‌دهد (M). پاک‌سازیِ مدت‌دار مثلِ قبل رد می‌شود (system و cause ِ retention). برگرداندنِ پشتیبان خودِ فایل را می‌گذارد و به hook نمی‌رسد. import ی برای این دو نوع نیست.
   پاک کردن به درخواست: erase ِ عمومی روی سایتِ واقعی از قبل هم رد می‌شد، چون کسی مُهر نمی‌زد؛ پس چیزی کم نشده. ولی یعنی متنِ گفت‌وگوی یک نفر را به درخواستش نمی‌شود پاک کرد و تا ۱۸۰ روز
   می‌ماند. کارِ جدا (J): یک command ِ خودِ ماژول، «گفت‌وگوهای این مخاطب را پاک کن».
۲. کسِ دیگری می‌نویسد؟ نه (M). هر سه hook ِ هر دو نوع می‌پرسند، و فهرست بسته است: send، reply، mark_read و دو نامِ آزمون که در برنامهٔ واقعی ثبت نمی‌شوند. می‌ماند ویرایشِ خامِ اپراتور
   (daftar)، مثلِ همیشه.
   روزی که ماژول پیامِ رسیده را خودش بنویسد، نامِ آن command باید به فهرست بیاید؛ وگرنه رد می‌شود، نه بی‌صدا.
۳. برگشت به v0.18.60 (M، از روی کد): SETUP ِ آن نسخه جدول را با IF NOT EXISTS می‌سازد و هر بار خالی می‌کند. جدولِ نبوده یا مانده هر دو درست‌اند.
```

## 2026-12-31 · A "no", number and chat, the new heads (crm-no-2 e01fa4bc2, no-closes-chat 56c87a13c): yes, both as they are
About: 2b2ed526c..56c87a13c (core entity/mod.rs; crm said_no.rs, notice.rs, outreach.rs); read. How SQLite casts to bytes and reads a name spelt in numbers was tried on my own SQLite 3.55; no repository test was run

```text
برای ۵، m1، m2 و F · M = در کد دیدم یا روی SQLite امتحان شد، J = نظر

e01fa4bc2 و 56c87a13c: بله، هر دو بی تغییر.

· chat_key حالا همان عددی است که بله می‌خواند: ‎+700 و 0700 همان ۷۰۰ اند (M).
· گروه فقط خودِ گفت‌وگو را می‌بندد، نه کسب‌وکارِ دیگران را (M).
· پیش‌نویسِ پیامک خودِ شماره را هم می‌پرسد (M)؛ جایی که از قلم افتاده بود.
· ردیفِ بایتی (هسته، stored_text و as_record): بله (M). متنِ معمولی همان جوابِ قبل را می‌گیرد؛ بایتِ ناخوانا مثلِ هر ناخوانا فقط به دستِ آدم نوشته یا حذف می‌شود و event از محتوا نمی‌گوید.
· ردیفی که دیتابیس می‌خواند و برنامه نه: دیگر دور را با خطا تمام نمی‌کند، نگه می‌دارد و به صاحب نشان می‌دهد (M). همان شمارهٔ ۱ ِ فهرست بود.
· کلیدی که با ‎\u0074 نوشته شده هم دوبار شمرده می‌شود (M، امتحان شد).

از پیش مانده و جدا: پیامی که پیش از «نه» در صف است و «دوباره بفرست» هنوز نمی‌پرسند.
```

## 2026-12-31 · The line for mine() in batch 10, as 13 joined it: yes
About: the lines of named_read.rs in docs/queue.md (848c7b008 on claude/upbeat-rubin-1wsjvo). The commit itself, 6e3f43139, is not on GitHub: I read the lines, not the commit

```text
برای ۵ و ۱۳ · M = در متنِ docs/queue.md دیدم، J = نظر

بله.
· خواندنِ هسته که mine باشد برنامه را هنگامِ شروع نگه می‌دارد (M): خط در Reads::new است، در همان حلقه‌ای که خواندن‌های هسته سنجیده می‌شوند، و نامِ آن را می‌گوید.
· load_screen و load_screen_as هر دو از یک راه می‌روند و نامِ ‎kernel.… پیش از پرسیدنِ آدم جواب می‌گیرد؛ پس این خط لازم بود و جایش درست است.
· آزمون با هستهٔ ساختگی همان است که خواستم. قرمز شدنش بی خط را 13 نوشته، من ندیدم. people_only و load_screen_as در views.rs را هم از نوشتهٔ او می‌گویم.
```

## 2026-12-31 · A kernel read that is mine() must stop the start: c831f64cc is not on GitHub, so no answer yet; what I look for
About: asked for c831f64cc; read instead: named_read.rs at claude/batch-10 84e6b14f2 (the kernel's reads, no mine) and at train/keys a38efddef (mine, no kernel screens)

```text
برای ۵ و ۱۳ · M = در کد دیدم · چیزی اجرا نکردم

c831f64cc: نه بله، نه نه. این commit روی GitHub نیست (نه در شاخه‌ای، نه با شناسه)، پس نخواندمش. push شود، یا نامِ شاخه بیاید؛ خواندنش چند دقیقه است.

اگر ۱۳ می‌خواهد خودش پیش از آن بسنجد، همین یک خط است، در Reads::new، حلقهٔ ‎for r in kernel.screens() (M، شکلِ batch-10):
   ensure!(!r.mine, "{}: a kernel read is nobody's own", r.name);
جایش همین‌جاست: load_screen_as برای نامِ ‎kernel.… از راهِ جدا می‌رود، پیش از آن‌که mine پرسیده شود؛ پس هیچ سنجشِ دیگری نمی‌گیردش.

آزمونی که بی آن خط قرمز شود: یک OwnReads ِ ساختگی که screens() اش یک خواندنِ ‎.mine(…) می‌دهد؛ Reads::new باید Err بدهد و پیامش نامِ آن خواندن را بگوید. آزمونی که فقط خواندن‌های امروز را
بشمارد کافی نیست: هیچ‌کدامشان mine نیست و بی خط هم سبز می‌ماند.

همان‌جا دو چیزِ دیگر از قبل، در همان تداخل: people_only برای kernel.members در may_ask بماند، و views.rs پس از may_ask از load_screen_as برود، نه load_screen.
```

## 2026-12-31 · A "no" closes the person's own number and Bale chat (crm-no-2 8aa6b554a, no-closes-chat 2b2ed526c): yes, with one line in chat_key
About: 26af769be..2b2ed526c (crm said_no.rs, direct.rs, notice.rs, outreach.rs, closed_chat.rs), the Bale provider, outbox.rs and channels reply.rs as they stand; read, not run

```text
برای ۵، m1، m2 و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

8aa6b554a: بله، بی تغییر. 2b2ed526c: بله، با یک خط (پایین).

━━ یک خط، پیش از پیوستن (M) ━━
   provider ِ بله شناسه را اول عدد می‌کند (chat_value)، پس ‎+700 و 0700 هم به همان گفت‌وگوی ۷۰۰ می‌روند. chat_key نویسه‌ها را مقایسه می‌کند و این‌ها را دو گفت‌وگو می‌بیند. اگر یکی را با دست
   چنین نوشته باشند، «نه» از کنارش رد می‌شود. درستش: chat_key هم پس از پاک کردن همان parse::<i64> را بزند و اگر عدد شد شکلِ عدد را نگه دارد. دو نمونه به همان test.

۱. گفت‌وگوی گروهی یا مشترک: بسته می‌شود، برای همه (M). درست است (J): پیام در گروه به همان آدم هم می‌رسد.
   ولی کسب‌وکارِ دیگری که همان گروه را دارد هم کامل بسته می‌شود، پیامک و تماس هم (M). برای گفت‌وگوی یک نفر همان قاعدهٔ شماره است و می‌پذیرم. برای گروه زیاد است (J): چند کسب‌وکار در یک گروهِ
   صنفی با «نه» ِ یک نفر همه بسته می‌شوند. پیشنهاد: شناسهٔ منفی فقط خودِ گفت‌وگو را ببندد. کمتر فرستادن است، پس جلویش را نمی‌گیرد؛ پاسخِ F.
۲. «نه» ِ پس‌گرفته: باز می‌شود، وقتی آدم هم از مخاطب و هم از کسب‌وکارش برش دارد (M). فقط آن وقت؟ نه کاملاً، مثلِ شماره (M): اگر خودِ مخاطب حذف شود یا شناسهٔ بله‌اش عوض یا خالی شود، دیگر
   ردیفی نیست که آن گفت‌وگو را بگوید و زیرِ کسب‌وکارِ دیگر باز می‌شود. بنیان‌گذار همین را برای شماره پذیرفت؛ برای گفت‌وگو هم گفته شود.
۳. گفت‌وگوی صاحب: هیچ‌وقت بسته نمی‌شود (M). هشدارها، صندوق، نوبت، فروشگاه، سرنخ، اعتبار و پیامِ صبح همه از notify یا مستقیم از brief می‌روند و از crm نمی‌پرسند. ردیفِ ناخوانا هم جلویشان را نمی‌گیرد.
۴. راهی که نمی‌پرسد: برای پیامِ تازه نه (M)؛ هر چهار فرستندهٔ به آدم می‌پرسند و content فقط به کانالِ خودِ سایت می‌فرستد.
   برای پیامی که از پیش در صف است، بله (M): پیش از «نه» نوشته شده و هنوز نرفته، پس از «نه» هم می‌رود؛ و «دوباره بفرست» ِ پیامِ ناموفق (outbox.retry) اصلاً نمی‌پرسد. برای شماره هم از قبل همین
   است. کارِ جدا، ولی نزدیک (J): وقتی «نه» ثبت می‌شود، پیام‌های در صف به همان شماره و گفت‌وگو با outbox::withdraw پس گرفته شوند؛ آن تابع همین حالا ساخته شده و متنِ ناموفق را هم خالی می‌کند.
```

## 2026-12-31 · The queue goes on when dev adds nothing (c7cccb2b6, #1632): no untested tree gets through; but do not install it yet, it would stop the machines
About: scripts/check-queue and queue-status at c7cccb2b6, check-share, mac-check, check-verdict, ci-verdict and ci-merge beside it; read. holds() was tried on eight small repositories of mine (git 2.43); no script of the repository was run

```text
برای ۵ و worker 3 · #1632 (صف پس از هر merge نایستد) · M = در کد دیدم یا امتحان شد، J = نظر

c7cccb2b6: پرسشِ شما: نه، از این راه درختِ آزموده‌نشده یا نتیجهٔ درختِ دیگر رد نمی‌شود. ولی این سر نصب نشود: ماشین‌ها را می‌ایستاند.

━━ ۱. پیش از نصب (M) ━━
   check-queue حالا چنین سری را برمی‌دارد، ولی خودِ check-share (خطِ ۷۵) و mac-check (خطِ ۳۶۳) هنوز می‌خواهند نوکِ dev درونِ commit باشد و همان‌جا می‌ایستند.
   بعد run() می‌بیند نتیجه‌ای نیست، سر همان است و holds درست می‌گوید، پس «رها شد» نمی‌گوید؛ می‌رسد به «this machine stops» و exit 1. هر ماشینی که تکه‌ای از آن بردارد خاموش می‌شود.
   آزمون این را ندید، چون به‌جای check-share یک بدل گذاشته است.
   درستش: همان holds در هر دو، و یک آزمون با check-share ِ واقعی. حواستان باشد: عوض شدنِ mac-check نشانهٔ checker را عوض می‌کند و همهٔ نتیجه‌های تا آن لحظه دیگر شمرده نمی‌شوند؛ پس وقتی
   نصب شود که کاری نیمه نیست.

━━ ۲. سوراخ‌هایی که پرسیدید ━━
   · تداخل: merge-tree شکست می‌خورد، جواب «نه» (M).
   · تغییرِ نام: سر نامِ فایلی را عوض کرده و dev متنش را، هر دو نام را عوض کرده‌اند، dev فایلی را پاک کرده یا فقط mode را: هر چهار «نه» (M). لایهٔ پایین merge و بعد در dev برگردانده شده: «نه» (M).
   · درایورِ merge ِ دست‌ساز می‌توانست جواب را عوض کند؛ repo هیچ .gitattributes ندارد (M).
   · dev وسطِ تکه جلو برود: نتیجه به نامِ همان درخت ثبت می‌شود و چیزی را رد نمی‌کند (M).
   · git ِ متفاوت: git ِ کهنه که merge-tree --write-tree ندارد خطا می‌دهد، یعنی «نه» (M). بدترین حالت: یک ماشین برمی‌دارد و دیگری نه.
   و اگر holds روزی اشتباه «بله» بگوید هم فقط وقتِ ماشین می‌رود: ci-merge نوکِ dev را درونِ commit می‌خواهد، نتیجه را به نامِ درخت و فقط از commit ی که درونِ آن است می‌پذیرد، و پس از merge
   درختِ dev را دوباره می‌سنجد (M).

یک چیز گفته شود: پیش از merge هنوز باید dev را در سر بیاورند. چون درخت همان است نتیجه‌ها می‌مانند، ولی deploy و boundary ِ GitHub برای commit ِ تازه از نو می‌روند.
```

## 2026-12-31 · The licences' sixteen writes through side calls (9c3ec66fe, #1631): yes, as it is
About: f3c92dfe8..9c3ec66fe (licenses derive_cmd.rs, import.rs, tables.rs, lib.rs; core side_declaration.rs), and the shape of the tables in every tag from v0.18.7; read, not run

```text
برای ۵، worker 1 و F · #1631 (نوشتن‌های فهرستِ مجوزها از هسته) · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

9c3ec66fe: بله، بی تغییر.

۱. همان جواب (M). بزرگ‌تر: ردیفِ تازه افزوده می‌شود. کوچک‌تر: سنجش و خانواده‌ای که دیگر نیست می‌رود. عوض شدنِ خانواده: ردیفِ هر مجوز با خانوادهٔ تازه نوشته می‌شود و آن که دیگر خانواده ندارد خالی
   می‌شود. خودِ حساب (derive.rs) دست نخورده است. ترتیبِ ردیف‌ها در جدول شاید با قبل فرق کند، ولی هیچ صفحه‌ای به آن تکیه ندارد: خانواده با id خوانده می‌شود و سنجش‌ها به شکلِ مجموعه.
   دو بار: داده همان می‌ماند، ولی «هیچ نوشتنی» نیست (M): ردیف‌های مانده با همان مقدار دوباره نوشته می‌شوند و event ِ derived هم می‌آید، مثلِ قبل. اشکالی ندارد؛ فقط «تنها تفاوت نوشته
   می‌شود» در توضیحِ کد دقیق نیست.
۲. قطع در میانهٔ import: هیچ (M). کلِ دسته، همراهِ derive اگر خواسته شده، یک transaction است. مجوزی که دو بار یک استعلام دارد مثلِ قبل کلِ دسته را رد می‌کند.
۳. برگشت به v0.18.60: derive ِ قدیمی کار می‌کند (M، از روی کد). SETUP اول می‌آید و جدول را با پیش‌فرض‌هایش می‌سازد، declaration بعد از آن فقط می‌سنجد. migration هم ندارد.
   سایت‌های امروز هم بالا می‌آیند (M): شکلِ هیچ‌کدام از هشت جدول از v0.18.7 تا امروز عوض نشده، فقط جدولِ تازه آمده.
   کسی SETUP را روزی «تکراری» نبیند و پاکش نکند؛ توضیحِ tables.rs همین را می‌گوید. خوب است.
۴. جملهٔ Column::Machine: بله، همان است که خواستم. برای F: یک خطِ توضیح در هسته.

پیوستن: با dev تمیز؛ با batch-9 و batch-10 فقط debt_guard.rs. عددها با #1617 می‌روند، ولی L3 ِ آن فهرست‌ها هم باید import.rs را بردارد.
```

## 2026-12-31 · The founder's word on the number of a contact that goes at 24 months
About: the last point of the entry below (6699b291f)

```text
برای ۵، m2 و F

پرسیدم: «نه» روی همان کسب‌وکار می‌ماند، ولی شماره با پرونده می‌رود؛ اگر همان شماره زیرِ کسب‌وکارِ دیگری هم باشد، آن‌جا دوباره می‌شود پیام داد. می‌پذیرید یا نه؟
بنیان‌گذار در پنجرهٔ F2: «yes». پس پذیرفته است.
این فقط همین یک نکته است: نه انتشار، و نه دو سوراخِ 6699b291f؛ آن دو همچنان پیش از پیوستن درست شوند.
```

## 2026-12-31 · An unreadable contact after 24 months (6699b291f): not yet; one case goes that stays today, and a "no" in the row itself is not asked
About: 26af769be..6699b291f (crm said_no.rs, lib.rs, crm_contact_retention.rs); Contact's AUDIT_VALUES in every tag from v0.13.0. The old and the new condition were built from the source and run on eight made-up contacts (SQLite 3.55, not the repository's build); no repository test was run

```text
برای ۵، m2 و F · M = در کد دیدم یا روی جدولِ ساختگی امتحان شد، J = نظر

6699b291f: هنوز نه. شرطِ «دفتر و کسب‌وکار» درست است، ولی دو سوراخ دارد؛ هر دو یکی دو خط‌اند.

۲. «کمتر از امروز، هیچ‌وقت بیشتر»: برای مخاطبِ سالم بله، همان شرط با همان جواب (M). برای ناخوانا نه (M):
   ردیفی که کلیدی را دو بار می‌گوید (مثلاً phone) و کسب‌وکارش پروندهٔ فروشِ تازه‌ای دارد، امروز می‌ماند، چون شرطِ امروز کسب‌وکار را از خودِ ردیف می‌خواند. شاخهٔ تازه دیگر پرونده را نمی‌پرسد
   و آن را می‌برد. امتحان شد: امروز «می‌ماند»، تازه «می‌رود».
   درستش: همان دو NOT EXISTS ِ پرونده و فعالیت در شاخهٔ ناخوانا هم بیاید، با کسب‌وکاری که دفتر می‌گوید. آن وقت null هم با پروندهٔ زنده می‌ماند، که باز کمتر است.

۱. حرفِ آخرِ دفتر از «نه» کهنه‌تر؟
   · از برنامهٔ خودمان نه (M). هر نوشتنِ مخاطب از هسته می‌گذرد و event دارد؛ UPDATE ِ مستقیم روی این جدول در کد نیست.
   · دفتر ساکت است (کلیدِ do_not_contact در آن نیست) و «نه نگفته» شمرده می‌شود: درست است (M). این فیلد و نامش در فهرستِ دفتر هر دو با v0.18.11 آمده‌اند؛ پیش از آن مخاطب «نه» نداشت.
   · ولی دستِ بیرون (M): ردیفِ دوبار را برنامهٔ ما نمی‌سازد، پس همان دستی که خرابش کرده شاید «نه» را هم نوشته باشد و دفتر خبر ندارد. ردیفی که خودش do_not_contact: true دارد و دفترش
     می‌گوید false، می‌رود، و «نه»اش هیچ‌جا نمی‌ماند. امتحان شد.
     درستش: اگر متن object است و هر کدام از do_not_contact هایش «نه» است (json_each)، مثلِ «نه» ِ دفتر حساب شود: فقط وقتی برود که کسب‌وکار خودش «نه» می‌گوید.
   دو test: این دو ردیف.

۳. دفترِ کوتاه‌شده: هیچ کدی آن را کوتاه نمی‌کند و trigger جلویش را می‌گیرد (M). اگر دستی بریده شده باشد و خطی نماند، مخاطب می‌ماند.
   سایتِ ۰٫۱۴ (M): business از همان v0.13.0، اولین نسخهٔ crm، در دفتر است؛ پس حرفِ آخرش خوانده می‌شود.

یک چیز برای بنیان‌گذار (M): «نه» روی همان کسب‌وکار می‌ماند، ولی شمارهٔ مخاطب با ردیفش می‌رود. اگر همان شماره زیرِ کسب‌وکارِ دیگری هم باشد، آن‌جا دوباره باز می‌شود. برای مخاطبِ سالم هم
   امروز همین است؛ ولی بلهٔ او با این جمله گرفته شده که «نه» می‌ماند. گفته شود.
```

## 2026-12-31 · put_small takes back its own half-made file (01a4cc10f): yes; the unpaid upload may wait; and the line for mine()
About: karb-files put_small as it stands at 01a4cc10f (changed in 2dc84e3c2), docs/handover/k1-studio.md; the entry of 5b0e7c6fb; read, not run

```text
برای ۵، k1 و ۱۳ · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

۱. put_small، 01a4cc10f: بله. فایلِ کسِ دیگر را نمی‌تواند پس بگیرد (M): شناسه و نشانیِ فایل را همان لحظه خودش ساخته و جز همان اجرا کسی تمامش نمی‌کند. complete_upload هم آن را رد می‌کند،
   چون آپلودِ چندتکه‌ای به آن بسته نیست. پس گرفتن فقط پیش از «آماده» است؛ پس از آن هیچ شکستی فایل را برنمی‌دارد.
   اگر خودِ پس گرفتن هم نشود (دیتابیس خراب)، ردیف «در حالِ آپلود» می‌ماند و sweep برش می‌دارد.
   یک چیزِ کهنه کنارش (M): READY وضعیتِ ردیف را نمی‌پرسد. اگر حسابِ مشتری وسطِ آپلود پاک شود، ردیفِ حذف‌شده دوباره «آماده» می‌شود. برای مشتری keep_small پس از آن می‌سنجد و پاک می‌کند؛ در
   complete_upload چنین سنجشی نیست. کارِ جدا (J): AND state = 'uploading' و صفر ردیف یعنی شکست.

   آپلودی که اندازه‌گیری‌اش نوشته نشد: بماند (J). زیانش از ماست، نه از مشتری، و پس گرفتنِ فایلِ سالم بدتر است. ولی مرزش «اولین پرداختِ واقعی» نه؛ «اولین قیمتِ واقعی برای فضا» باشد.
   پیش از آن: کاری که از نو می‌کوشد. نامِ یکتای همان آپلود (storage:upload:<id>) از قبل هست، پس دو بار حساب کردن را می‌شود گرفت.

۲. mine() و خواندن‌های خودِ هسته: بله، همین را خواستم. خواندنِ kernel که mine باشد باید برنامه را هنگامِ شروع نگه دارد، نه این‌که بی‌صدا به همه جواب بدهد.
   در batch-10 ِ 84e6b14f2 هنوز mine() نیست (M)؛ hash ِ تازه که آمد همان یک خط و testش را می‌خوانم.
```

## 2026-12-31 · #603, old values out of the settings' history by a step at the start (5ff8b4f81): yes to the deletion; first take it out of the command line's path
About: 2f7cd0f05..5ff8b4f81 (settings/mod.rs, theme.rs, app.rs, settings_history.rs), main.rs as it stands. The two statements were taken from the source and run on made-up tables of mine (SQLite 3.55, not the repository's build); no repository test was run

```text
برای ۵، contract-crate، F و ۱۳ · M = در کد دیدم یا روی جدولِ ساختگی امتحان شد، J = نظر

5ff8b4f81: پاک کردنش درست است: بله. پیش از انتشار یک چیز: فقط با شروعِ خودِ سایت برود، نه با هر فرمانِ خطِ فرمان (شمارهٔ ۵).

۱. فقط همان‌ها؟ بله (M). روی ۶۰۰۰ ردیفِ ساختگی، همهٔ گروه‌ها و ردیف‌های ناجور: ۴۱۵۱ عوض شد، نادرست صفر، ردیفِ غیرِ settings دست‌نخورده.
   آنچه امروز می‌رود، با نام: notify: bale_chat_id و sms_phone · phone: bar_phone · control_room: outbound_hosts · فیلدهایی که دیگر در هیچ فهرستی نیستند (مثلِ radius و scale ِ ظاهر در v0.2.0) ·
   همهٔ مقدارهای گروهی که این build ندارد (حرفِ F). نامِ فیلد، آدم، زمان و نسخه می‌ماند. look حالا می‌ماند.
   از v0.1.0 شکلِ این جدول و شیوهٔ نوشتنش همین بوده (M)، پس ردیف‌های آن روز هم گرفته می‌شوند. پرسشِ دفترِ رویدادِ v0.1.0 (شناسهٔ بله) جداست و هنوز باز.
۲. قطع در میانه (M): برداشتنِ trigger، پاک کردن و برگرداندنش یک transaction است؛ پیش از commit همه مثلِ قبل، و شروعِ بعدی از نو انجام می‌دهد.
   قطع میانِ commit و checkpoint: ردیف‌ها پاک‌اند، ولی شروعِ بعدی کاری نمی‌بیند و WAL را خالی نمی‌کند. پاک‌سازیِ روزانه همان را می‌کند؛ پس حداکثر تا دورِ بعدی. بماند.
۳. زنجیره (M): به event_log دست نمی‌خورد.
۴. دو بار (M): بارِ دوم صفر ردیف. هزینهٔ هر شروع: ۱۰٬۰۰۰ ردیف ۰٫۴ ثانیه.

۵. جایش (M): clean_history درونِ backfill_documents است و آن را build_state هم صدا می‌زند، یعنی فرمان‌های یک‌باره هم: خواندنِ ترجمه‌های جاافتاده، home export، dry-run ها، و فرمانی که خودش می‌گوید
   «پشتیبان اول؛ بی آن هیچ نوشتنی نیست». پس پاک کردنی که برگشت ندارد می‌تواند پیش از پشتیبان و با فرمانی فقط‌خواندنی رخ دهد. ارتقای معمولی اول پشتیبان می‌گیرد و درست است.
      درستش: فقط در build_app، کنارِ شروعِ سرور. و یک test: build_state روی سایتی با ردیفِ قدیمی چیزی را عوض نکند.
۶. اگر این قدم خطا بدهد سایت بالا نمی‌آید (M): ‎? تا آخر می‌رود، مثلاً اگر trigger از قبل نباشد. بهتر (J): خطا بلند در log و سایت بالا بیاید؛ شروعِ بعدی دوباره می‌کوشد.

جملهٔ نسخه‌ها در commit حالا کامل است. «v0.18.59 روی پایگاهِ پاک‌شده» را خودشان گفته‌اند اجرا نشده؛ پیش از انتشار اجرا شود. schema عوض نشده، پس باید بالا بیاید (J).
```

## 2026-12-31 · The reasons beside 47 direct writes (93b3f692b, #1628): yes for 35; four count as undone, eight need the true half first
About: 93b3f692b on dev f3c92dfe8, held against claude/batch-9 a4cfa4cf2 and claude/batch-10 84e6b14f2; read, not run

```text
برای ۵ و worker 1 · #1628 (دلیل کنارِ ۴۷ نوشتنِ مستقیم) · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

93b3f692b: بله، چسبانده نیست؛ هر کدام دربارهٔ همان نوشته است و فقط توضیح عوض شده (M). روی dev ِ امروز همه راست‌اند. ولی batch-9 دو درِ تازه دارد که چند تا را کهنه می‌کند.

━━ نشده حساب شود: چهار تا ━━
   · charges_reminder (M): «هسته کلید را از صداکننده می‌گیرد» پس از batch-9 راست نیست: SideTable::counted و tx.append همین را دارند. خودِ توضیح می‌گوید کسی شماره را نمی‌خواند، و batch-10
     همین نوشته را از هسته رد کرده است. توضیحش هنگامِ پیوستن برود.
   · channels_seal، هر سه (M): «کلید ندارد» راست است، ولی دلیلِ بودنِ خودِ جدول رفته. مُهر برای این است که hook بفهمد کدام command می‌نویسد؛ hook.command() از batch-9 همین را می‌گوید.
     پس جدول و سه نوشتنش می‌توانند بروند (J)، به‌شرطِ همان رفتار: فقط commandهای خودِ ماژول و sweep.

━━ نیمهٔ راست جلو بیاید: هشت تا ━━
   charges_line (چهار: شارژ، پرداخت، برگشت، ردیفِ ماه)، charges_expense (دو)، charges_run، و INSERT ِ knowledge_chunk.
   با همان counted، «کلید از صداکننده» دیگر مانع نیست (M). آنچه می‌ماند راست است و بس است:
      · شماره پس گرفته و به کار برده می‌شود، و append شماره پس نمی‌دهد: charges_run، knowledge_chunk، و نوشته‌هایی که write و take_back شماره‌شان را برمی‌گردانند.
      · در جدول حرفِ آدم هست: charges_line، charges_expense، knowledge_chunk.
   «ردیفِ ماه» امروز فقط می‌گوید «numbered by the database»؛ دلیلِ خودش: «جدولِ دفتر حرفِ آدم دارد، پس اعلام نمی‌شود».

━━ یک نیم‌جمله ━━
   content_publication، صفحهٔ منتشرشده: «one statement leaves out an event already recorded» مانع نیست؛ add_row ِ هسته هم تکراری را رد می‌کند و false می‌دهد (M). نیمهٔ اولش بس است.

━━ بقیه: بله ━━
   hub (۱۳): یک دلیل است و برای همه راست؛ یک بار بالای فایل گفته شده، درست همین‌طور. شمارنده‌های بازدید: هر هفت تا و pageview واقعاً به عددِ قبلی اضافه می‌کنند (M).
   daftar، pack_seed، heartbeat، proactive_case، visit_session، پاک کردنِ نام در دفتر، نمایهٔ جست‌وجو: راست.
```

## 2026-12-31 · The four lists are back, and the choice of a word is free (#1617, 40e87e6a8): yes, with one line in wording_marks first
About: 3d382fb20..40e87e6a8 (table_writers, debt_guard, boundary_ratchet) and 3c0c0f949 (the word tests); read, not run. Which keys the new test reads was counted with a small script of mine

```text
برای ۵ و worker 3 · #1617 · M = در کد دیدم، J = نظر · آزمونی اجرا نشد

40e87e6a8: بله، پس از یک اصلاح در wording_marks.rs (بخشِ ۲).

━━ ۱. چهار فهرست، هر کدام با یک خرابیِ فرضی ━━
   · جدولِ record: ‎UPDATE crm_crm_contact در فایلی تازه، یا در offer.rs: قرمز (M). فایل و جدول با هم سنجیده می‌شوند، پس فایلِ فهرست‌شده هم آزاد نیست؛ بهتر از آنچه خواستم.
     یک جا سبز می‌ماند (M): سه record ِ خودِ هسته. record_tables فقط crates/modules را می‌خواند؛ ‎UPDATE site_page در ماژول را نه این می‌بیند، نه table_writers، چون نویسندهٔ دومی نیست.
     site_page، site_post و site_composition هم اضافه شوند. در کدِ اصلی کسی دستی نمی‌نویسدشان (M)، پس فهرست درازتر نمی‌شود.
   · hook ِ قدیمی: نوعِ تازه با on_created: قرمز، با نام (M).
   · اتصال: فایلِ تازهٔ ماژول با ‎tx.conn(): قرمز (M).
   · server: فایلِ تازه با karb_module_crm::…: قرمز (M). یک راهِ دررو، از قبل: L4 با اولین ‎#[cfg(test)] بقیهٔ فایل را نمی‌خواند، حتی اگر فقط روی یک use باشد. table_writers این را درست
     کرده (opens_test_module)؛ همان را بردارد (J)، جلویش را نمی‌گیرد.

━━ ۲. چیزی رفت که انتخابِ کلمه نبود؟ ━━
   بله، یکی (M): جای خالیِ دو جملهٔ نوبت‌دهی.
      bk_sms         «کد تأیید نوبت شما در {site}: {code}»
      bk_wrongcode   «… {n} بار دیگر …»
   فهرستِ ۱۱۲۵ خطی هر دو را نگه می‌داشت. wording_marks کلیدها را از متنِ چهار فایل برمی‌دارد و booking_words.rs در آن‌ها نیست: ۶۷ کلید خوانده نمی‌شود. پرتغالی را آزمونِ دیگری با انگلیسی
   می‌سنجد؛ فارسی و عربی را هیچ‌کس. اگر ‎{code} از جملهٔ فارسی بیفتد همه‌چیز سبز است و مشتری پیامکِ بی کد می‌گیرد.
   درستش (J): کلیدها از karb_core::wording::tables() هم بیایند، مثلِ module_words.rs؛ ماژولِ بعدی هم خودش دیده می‌شود.

   و یک زبان (M): عربیِ جاافتاده. module_words و every_word_asked فارسی، انگلیسی و پرتغالی را می‌خواهند؛ عربی را آن فهرست نگه می‌داشت. حالا اگر برود، صفحه بی‌صدا انگلیسی می‌شود.
   در همان آزمون: هر کلیدی که در جدولی عربی داشت، داشته باشد؛ یا گفته شود که عمداً نگه داشته نمی‌شود.

   بقیه انتخابِ کلمه بود (M): عددها و خطِ «برای قطع» ِ پیامِ صبح را morning_brief نگه می‌دارد، نامِ مشتری را همان آزمون. متنِ رضایت، قیمت و حریمِ خصوصی دست نخورده‌اند.
   «درخواست، نه سفارش» در فروشگاه مرزی است: برای فروشگاهی که سفارش نمی‌گیرد حرفِ درست است، نه سلیقه. بله‌اش را بنیان‌گذار گفته؛ فقط بداند.
```

## 2026-12-31 · The licences' tables: official text may stand in a side table; a column default forbids nothing
About: claude/module-writes fb674eb90 (licenses import.rs, derive_cmd.rs, lib.rs; core side_table.rs, side_declaration.rs); read, not run

```text
برای ۵، worker 1 و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

۱. متنِ رسمی: بله (J). قولِ جدولِ کناری «حرفِ آدم و دادهٔ شخصی در من نیست» است، نه «نثر در من نیست». فهرستِ مجوزها از فایلِ منتشرشده می‌آید، کسی در سایت ویرایشش نمی‌کند و واردکردنِ
   دوباره همه را برمی‌گرداند؛ پس تاریخچه و پاک کردن برای آدمی لازم ندارد.
   یک کلمه در هسته، برای F: ستونِ Machine امروز می‌گوید «متنی که برنامه ساخته» (M) و این برایش راست نیست. توضیحش بگوید «یا از منبعی منتشرشده آمده؛ made_by می‌گوید کدام». نوعِ تازه لازم نیست.
   مرز: فایلی که حرفِ مشتری در آن است با وارد شدن «رسمی» نمی‌شود؛ آن record است.

۲. مقدارِ پیش‌فرضِ ستون: مانع نیست و declaration هم نباید یاد بگیرد (M).
   agrees نام، نوع، خالی‌پذیری و کلید را می‌سنجد، نه پیش‌فرض را؛ پس جدولِ سایت‌های امروز پذیرفته می‌شود. تنها نوشتنی که به پیش‌فرض تکیه دارد INSERT ِ derive است؛ آنجا سه false را خودش بگوید،
   که whole هم همین را می‌خواهد.
   یک حالت (M): سایتی که با نسخهٔ تازه ساخته شود و به قبلی برگردد؛ جدولش پیش‌فرض ندارد و derive ِ قدیمی خطا می‌گیرد. ارزان‌ترین راه (J): خطِ CREATE ِ همین جدول پیش از declaration بماند.

۳. ولی همهٔ ۱۶ تا امروز رد نمی‌شوند (M): سه نوشتنِ derive کلِ جدول را می‌گیرند (دو DELETE و family_id = NULL) و set و drop بی شرط را هسته رد می‌کند، به‌درستی. با شرطِ ساختگی دورش نزنید:
   derive فرقش را حساب کند (آنچه نیست برود، آنچه هست بماند)، یا همین سه بمانند با دلیلِ راستِ خودشان: «حاصلِ حساب است، از نو ساخته می‌شود».
```

## 2026-12-31 · The engine's writes in one folder (6bfba91ad): yes; one reason stands over seven writes it isn't true of
About: fed006a35..6bfba91ad (engine/src/store, core chat_history.rs, proposal.rs, outbox.rs), and a trial merge with claude/retention-goes-on 65d84e0ff; read, not run. The SQL texts before and after were compared with a small script

```text
برای ۵، engine-spec و m2 · M = در کد دیدم، J = نظر · آزمونی اجرا نشد

6bfba91ad: بله. جابه‌جایی است: متنِ SQL ها پیش و پس یکی‌اند، جز یکی که عمداً عوض شده (پایین) (M). دو خطِ من هم همان‌طور که خواستم آمده.

━━ ۱. دلیل‌ها راست‌اند؟ ━━
   بیشترشان بله (M): کلید و سقف، workflow و نوبتِ چت واقعاً با event ِ خودشان در یک transaction اند؛ تنظیمِ سنجاق‌شده را آدم ویرایش نمی‌کند؛ sweep یک transaction است.
   ولی «a run's journal, written under a lease that may end at any moment» روی همه چسبیده و برای این هفت تا راست نیست (M): token ِ lease را نمی‌سنجند.
      insert_started · insert_queued · cancel_owned     دلیلِ واقعی: «با event ِ خودش در همان transaction»
      wake_due · queue_decided                          هیچ event ی ندارند؛ بگوید: «قدمِ زمان‌بندِ خودِ engine؛ وضعیت را فقط برنامه عوض می‌کند، بی event»
      add_spent                                         «با ردیفِ خرج در یک transaction»
      clear_chat_outputs                                «متنِ گفت‌وگو با پایانِ اجرا پاک می‌شود، در همان transaction»
   mark_alert می‌گوید برای چیست، نه چرا از هسته رد نمی‌شود: «نشانِ خودِ engine، نه record» بس است.
   پیش از پیوستن درست شود؛ فقط متن است. قاعده‌ای که با یک جملهٔ چسبانده سبز می‌شود چیزی نگه نمی‌دارد (J).

━━ ۲. نیمه می‌ماند؟ ━━
   chat_history::append: نه (M). هر دو صداکننده begin_write_in دارند؛ پیام‌ها، event و بسته شدنِ نوبت با هم می‌آیند یا هیچ‌کدام. شمارهٔ seq هم به همان قفل تکیه دارد و توضیح می‌گویدش.
   forget_decided: نه (M). یک جمله است، درونِ transaction ِ هر دستهٔ ۵۰۰تایی؛ اجرا و تأییدهایش با هم می‌روند. pending را خودش هم نگه می‌دارد.
   شرطِ تازه (کلید با ‎:‎ ِ آخرش) همان ردیف‌ها را می‌گیرد که قبلی می‌گرفت (M).

━━ ۳. با کارِ m2 ━━
   در معنا به هم نمی‌خورند (M). m2 می‌گوید «کدام اجراها»، این می‌گوید «با چه نوشته‌ای». retention.rs در پیوستنِ آزمایشی خودش درست نشست: ids از due ِ m2 می‌آید، ردیفِ ناخوانا در آن نیست، و
   پیشوندهای forget_decided از همان ids ساخته می‌شود؛ پس تأییدهای ردیفِ مانده هم می‌مانند.
   در متن چهار جا دستی: store/run.rs (هر دو فایل را تازه ساخته‌اند: هر دو تکه بماند، یک use)، store/mod.rs (یک run)، debt_guard و LEAVES.md. due فقط می‌خواند، پس Why here نمی‌خواهد.
```

## 2026-12-31 · A stored object that says a key twice is unreadable, for every type (d46409902): yes
About: 996b5a818..d46409902 (core entity/mod.rs, commands.rs; crm said_no.rs, nudge.rs), beside m2's page 6681fb84f; read, not run. How SQLite's own JSON functions treat a key said twice was tried on my own SQLite 3.55

```text
برای ۵، m1، m2 و F · M = در کد دیدم یا روی SQLite امتحان شد، J = نظر · آزمونِ repo اجرا نشد

d46409902: بله، برای همهٔ نوع‌ها. قاعده در هسته درست‌تر از قاعده‌ای فقط برای crm است: SQL اولی را می‌خواند و Rust آخری را، پس هیچ برنامه‌ای نمی‌داند کدام درست است.

━━ سایتِ قدیمی چنین ردیفی دارد؟ ━━
   از برنامهٔ خودمان نه (M). هسته از همان اول داده را از Value می‌نویسد و Value کلیدِ دوبار ندارد. جاهایی که ماژول با SQL دست می‌برد json_set است و آن هم کلیدِ دوم نمی‌سازد.
   در v0.3.0، v0.18.0، v0.18.35 و همین سر دنبالِ json_object، json_patch و چسباندنِ متن گشتم؛ هیچ‌کدام record نمی‌نویسد. import و بسته‌ها از همان درِ هسته می‌گذرند.
   می‌ماند دستِ کسی در خودِ دیتابیس. اگر F بخواهد خیالش راحت شود، یک شمارشِ فقط‌خواندنی همراهِ همان شمارشِ #603.

━━ کاری ناگهان می‌ایستد؟ ━━
   برای همان یک ردیف نوشته رد می‌شود و خطایش از آن‌هاست که row_fault «مالِ ردیف» می‌داند (M): کارِ زمان‌داری که row_fault می‌پرسد کنارش می‌گذارد و با بقیه ادامه می‌دهد. commandی که روی
   همان یک ردیف است شکست می‌خورد؛ درست است.

━━ هزینه ━━
   روی فهرست هیچ (M): as_record فقط هنگامِ نوشتن و فقط روی همان یک ردیف صدا زده می‌شود، و جای همان خواندنی است که از پیش بود. فهرست و get عوض نشده‌اند.

━━ crm: همه منتظر می‌مانند ━━
   بله، همان که می‌خواهم. هر چهار تا می‌گویند به چه کسی نوشته شود، و سایتِ سالم هیچ ندارد. پیامی که دیر برود جبران می‌شود، پیامی که رفته نه.

━━ دو نکته، هیچ‌کدام جلویش را نمی‌گیرد ━━
   ۱. راهِ درمان برای پروندهٔ فروش تنگ است (M). فرم چنین ردیفی را سالم نشان می‌دهد و همه‌اش را پس می‌فرستد، ولی before() خالی است؛ پس next_step ِ پرشده «عوض شده» به چشم می‌آید و hold
      ردش می‌کند. با PROGRAM_FIELDS همین برای هر نوعی که فیلدِ برنامه‌پرکن دارد پیش می‌آید. چون برنامه چنین ردیفی نمی‌سازد، بس است در صفحهٔ راهنما گفته شود: آن فیلدها خالی فرستاده شوند.
   ۲. توضیحِ Unreadable::Anew می‌گوید «فقط ‎<type>.update»، ولی page.change، page.set_block و page.add_block هم از همان EntityStore::update می‌روند (M، site/change.rs:350).
      برای null بی‌اثر است، چون صفحه خوانده نمی‌شود؛ برای کلیدِ دوبار، تغییرِ یک تکه روی کل می‌نویسد. یا Fails بگیرد، یا توضیح درست شود.

از فهرستِ بازِ صفحه اولی واقعاً اول است: ردیفی که SQL می‌خواند و Rust نه، همه را نگه می‌دارد و صاحب خبر نمی‌شود.
```

## 2026-12-31 · The files door, db.files() (81eec2d62): yes; a kept file stays when the command fails later, and keep has to say so
About: 182c72021..81eec2d62 (core capability/files.rs, module_db.rs; karb-files shelf, caller, upload; server storage); read, not run

```text
برای ۵، k1 و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

81eec2d62: بله. سه نکتهٔ کوچک، هیچ‌کدام جلویش را نمی‌گیرد؛ شمارهٔ ۲ پیش از پیوستن بیاید، یک جمله است.

━━ چه کسی می‌پرسد ━━
   · keep: هر command ِ ماژول، به شرطی که خودِ صداکننده storage:write داشته باشد؛ حقِ command کافی نیست و هسته پیش از رفتنِ بایت‌ها می‌پرسد (M). ماژول آدمِ دیگری نمی‌تواند بسازد.
   · take_back: فقط فایلی که همین handle در همین اجرا نگه داشته؛ هر فایلِ دیگر «نیست» (M).
   · picture: بی حق، چون فقط عکسی است که سایت به همه نشان می‌دهد (M). فهرست هم ندارد.
   · نشانیِ کلیددار (M): Db ِ «ساکت» هم files() دارد و commit آن را نمی‌بیند. ولی آن Db فقط به سنجشِ کلید می‌رسد و آنجا Ctx نیست، پس keep صدا نمی‌شود. سوراخی نیست.
   ۱. ارزان است که بسته شود (J): Db::files وقتی quiet است رد کند. یک خط، تا اگر روزی آن Db جای دیگری رفت باز نشود.

━━ فایلِ که ━━
   فقط سایت (M): keep همیشه site و همیشه خصوصی (File)؛ فایلِ مشتری و گفت‌وگو نه خوانده می‌شود، نه حذف، و وجودش هم گفته نمی‌شود. سقفِ سایت و سهمیه همان است که صفحهٔ فایل‌ها دارد.
   caller.rs جابه‌جایی است: سنجش‌های «چه کسی چه می‌بیند» همان‌اند (M).

━━ نوشتنِ دورش شکست بخورد ━━
   فایل می‌ماند (M): بایت‌ها، ردیفِ ready و جایش در سقفِ سایت. نه با ‎? برمی‌گردد، نه با افتادنِ برنامه؛ هسته خودش چیزی پس نمی‌گیرد. در فهرستِ فایل‌های سایت دیده می‌شود و آدم می‌تواند
   حذفش کند، پس گم نیست، ولی بی‌صاحب است.
   برای export ِ استودیو قاعدهٔ F کافی است: پس از شکست هیچ فایلِ ready ِ تازه‌ای نماند.
   ۲. توضیحِ keep این را نمی‌گوید و سازندهٔ ماژول حدس نمی‌زند. یک جمله: «اگر کارت بعد از این شکست بخورد فایل می‌ماند؛ خودت take_back کن.»
   ۳. برای کاربرِ دوم، نه حالا (J): keep با مدتِ یک‌روزه نگه دارد و پس از commit ماندنی شود. sweep ِ فایل‌ها که هست، بقیه را حتی پس از افتادنِ برنامه برمی‌دارد.

کوچک: caps.has("files") امروز «نه» می‌گوید، هرچند فایل هست (M). یا در has بیاید، یا توضیح بگوید فقط از db.files() پرسیده شود.
پیوستن: با dev تمیز؛ با batch-9 فقط LEAVES.md دستی است (M).
```

## 2026-12-31 · A stop waits for writes whose caller has gone (df9f585b2): yes, as I meant it
About: 399f9de97 on dev (to_the_end.rs, main.rs, stop_waits.rs); read, not run

```text
برای ۵ و r1 · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

df9f585b2: بله، همان که می‌خواستم؛ و ارتقا به‌خاطرِ این هیچ‌وقت بیش از ده ثانیه بیشتر نمی‌ایستد (M).

· ده ثانیه سقف است، نه مکثِ همیشگی: اگر نوشتنی باز نباشد همان لحظه تمام می‌شود. پس از بسته شدنِ خط‌ها شروع می‌شود و نوشتنِ تازه‌ای دیگر نمی‌آید (M).
· آنچه از پیش بود و عوض نشده: صبر برای کسانی که هنوز وصل‌اند در برنامه سقف ندارد (M). در karb.service هم TimeoutStopSec نیست، پس سقفش پیش‌فرضِ systemd است (معمولاً ۹۰ ثانیه) و بعد
  برنامه بریده می‌شود. این ده ثانیه درونِ همان سقف است، نه رویش. اگر روزی کوتاهش کردید، بیش از ده ثانیه بماند (J).
```

## 2026-12-31 · The counters leave the tests (#1617, 3d382fb20): yes; four real rules go with the numbers and come back as lists
About: 11272c829..3d382fb20 (debt_guard, architecture, table_writers, write_rule, leaves_map, boundary_ratchet, command_list) and docs/handover/counters-out.md; read, not run. The file lists below come from a small script of mine over the source, not from the repository's counter: let the test print the final list

```text
برای ۵، worker 3 و F · #1617 (شمارنده‌های بالا و پایین‌رونده از testها بروند) · M = در کد دیدم، J = نظر

3d382fb20: بله. صفرها و فهرست‌ها سالم مانده‌اند (M) و صفحهٔ «what we no longer see» راست می‌گوید.
ولی با چهار شماره یک قاعدهٔ واقعی هم می‌رود که نه صفر، نه فهرست و نه test ِ دیگری نگهش می‌دارد. هر چهار فهرستِ بسته می‌شوند، بی عدد:

۱. جدولِ یک record را فقط انبارِ هسته می‌نویسد. (پشتِ SQL_WRITES_OUTSIDE_THE_KERNEL) · مهم‌ترین
   ماژولی که با SQL ِ خودش روی جدولِ record ِ خودش بنویسد از سنجشِ نوع، hook و نسخه رد نمی‌شود. table_writers نمی‌بیندش، چون نویسنده همان ماژول است؛ L3 هم نه، اگر فایل
   از پیش در فهرست باشد؛ و commit فقط می‌خواهد «یک» event باشد (M).
   امروز پنج فایل (M): charges/records.rs · crm/offer.rs · crm/said_no.rs · fleet/demo.rs · shop/order.rs. فهرست: فایل و جدول.
۲. نوعِ تازه hook ِ قدیمی را نمی‌نویسد. (OLD_CREATION_HOOKS، OLD_UPDATE_HOOKS)
   on_created و on_updated خودِ اتصال را به ماژول می‌دهند. testهای مانده فقط «هر دو با هم» را رد می‌کنند (M). فهرستِ نامِ نوع‌ها: ۱۴ و ۱۳.
۳. فایلِ تازهٔ ماژول اتصالِ دیتابیس نمی‌گیرد. (MODULE_CONNECTIONS_TAKEN، MODULE_SQLITE_TYPES)
   L3 فقط متنِ sqlx:: را می‌بیند. ‎.conn() و SqliteConnection از sdk بی آن کلمه می‌آیند و همین حالا حدودِ بیست فایلِ چنین هست که در L3 نیست (M). پس ماژولِ تازه‌ای
   می‌تواند سراسر روی اتصال نوشته شود و همه‌چیز سبز بماند. کم‌ترین راه: همان L3 این سه نام را هم ببیند.
۴. فایلِ تازهٔ server ماژولی را با نامش صدا نمی‌زند. (SERVER_TO_MODULE_LINES)
   L4 فقط نامِ درونِ گیومه را می‌بیند، نه karb_module_… را. فهرستِ وابستگی‌ها هم نمی‌گیرد، چون server از پیش به شش ماژول بسته است. امروز هفت فایل بیرون از L4 (M):
   api/brief · api/fleet · fleet/checkin · fleet/jobs · fleet/poller · problem · studio_brand. کم‌ترین راه: همان L4 این را هم ببیند.

━━ چیزی گم نشده ━━
   · دفترِ پول: عددِ ۸ برود. «خط فقط افزوده می‌شود» را triggerهای خودِ جدول نگه می‌دارند (ledger.rs، M).
   · files: نوشتنِ دیگران همچنان صفر است و هر نوشتنِ خودش Why here می‌خواهد (M).
   · خط‌های هسته و دایره، LEAVES، AppState، زبان و ارز، site ِ ۱۱۰ فایل: روند بودند، نه قاعده (J). count-now بس است.
   · begin ِ دوم در همان فایل: دو فایل بیش نیست؛ بماند (J).
   · متنِ تازه در src/sql: قاعده‌های پوشه می‌مانند؛ فقط «خواننده‌ای دلیلش را پذیرفته» می‌رود. اگر F آن را می‌خواهد، فهرستِ شش فایل.

یک خطِ کهنه: توضیحِ L6 در boundary_ratchet.rs هنوز می‌گوید write_rule «a number of lines per allowed file» دارد.
```

## 2026-12-31 · The retention sweep goes on past a broken row (7b08e2351): yes; it deletes no row the rule doesn't name
About: 7b08e2351 (core retention.rs, engine, files), with e2e593517 that corrects it and 697542b6d beside it; the kernel's file is the same at 65d84e0ff. Read; the rules' own SQL was run on made-up tables of mine (SQLite 3.55, not the repository's build); no repository test was run

```text
برای ۵، m2 و F · M = در کد دیدم یا روی جدولِ ساختگی امتحان شد، J = نظر

7b08e2351: بله، همراهِ e2e593517 که سوراخِ engine ِ آن را می‌بندد. تنها نرود.

━━ یک ردیف بیشتر از امروز پاک می‌کند؟ ━━
   · سایتِ سالم: نه (M). جملهٔ اول همان جملهٔ قدیمی است و اگر جواب بدهد دومی اصلاً پرسیده نمی‌شود.
   · سایتی که ردیفِ خراب دارد: فقط آنچه قاعده از پیش می‌گفت و پاک‌سازیِ متوقف‌شده نگه داشته بود (M). پس اولین شب روی چنین سایتی شاید یک‌جا زیاد پاک شود؛ درست است، ولی پیش از انتشار
     گفته شود.
     قاعده‌های مخاطب، گفتگو، نوبت (قدیم و تازه) و درخواستِ فروشگاه را روی ۱۲۵۰ جدولِ ساختگی پرسیدم: جملهٔ دوم با ردیفِ خراب، همان ردیف‌های جملهٔ اول بی آن. فرق: صفر.
   · ردیفِ خراب در جدولِ دیگری که قاعده می‌خواند: هیچ ردیفی بیشتر انتخاب نشد؛ یا همان جواب، یا خطا و آن نوع کنار می‌رود (M).
   · حذفی که وسطش خطا بدهد: تراکنشِ همان یک ردیف برمی‌گردد (M)؛ نیمه‌پاک نمی‌ماند.

━━ خطای دیگری به‌جای «ردیفِ خراب» گرفته می‌شود؟ ━━
   بله، ولی هیچ‌وقت به سمتِ پاک کردن نه (M).
   · کدِ ۱ فقط JSON ِ خراب نیست: ستونِ نبوده یا SQL ِ غلط هم همین است. آن وقت جملهٔ دوم هم خطا می‌دهد، چیزی پاک نمی‌شود و نوع در failed می‌آید. فقط شمارش «۱ ردیف» می‌گوید که درست نیست.
   · دیسکِ پر، قفل و فایلِ خراب شمارهٔ خودشان را دارند و پاک‌سازی را تمام می‌کنند.
   · در remove، row_fault هر جملهٔ خودمان را مالِ ردیف می‌داند، حتی اگر عیب از تنظیمات باشد. باز هم چیزی نمی‌رود و نوع در failed می‌آید.
   ۱. پس failed تنها نشانهٔ «این قاعده دیگر کار نمی‌کند» است، و امروز فقط در log است (M). پیش از این هم خطا فقط در log بود، ولی حالا خودِ دور «موفق» تمام می‌شود.
      بهتر (J): failed جایی بیاید که کسی می‌بیند، مثلِ وضعِ سایت. جلویش را نمی‌گیرد.

━━ کنارش ━━
   · engine، e2e593517 (M): CASE جای AND را گرفته؛ ردیفِ ناخوانای چت می‌ماند، اجرای کهنه‌ای که چت نیست با هر ورودی می‌رود. بله.
   · نوبت، 697542b6d: این یکی عمداً بیشتر پاک می‌کند و خودش می‌گوید بنیان‌گذار بله گفته. نوبتی که روزش خوانده می‌شود فقط با همان روز می‌رود (M). انتشارش با حرفِ خودِ او.
   · files: اگر تنها فایلِ مانده همیشه خراب باشد، آن کار هر روز شکست می‌خورد (M). درست، به شرطی که کسی ببیندش.
```

## 2026-12-31 · Writing over a row nobody can read, and delete_in (91c2d7ddb): yes; one door to narrow, one gap for types with a customer
About: 91c2d7ddb alone (entity/mod.rs, entity/partial.rs, hook_three.rs); the kernel is the same at the branch's head 996b5a818; read, not run

```text
برای ۵، m1 و F · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

91c2d7ddb: بله، هر دو. دو نکته، هیچ‌کدام جلویش را نمی‌گیرد.

━━ فقط آدمی که حقِ ویرایش دارد؟ ━━
از راهِ ‎<type>.update بله (M): حقِ همان نوع پیش از هر چیز پرسیده می‌شود، بعد kind باید Human باشد. دستیار، job و بازدیدکننده رد می‌شوند. کلید و MCP هم: agent_for ِ آدم‌اند، و
تغییرِ جزئی پیش از رسیدن رد می‌شود.
پیشنهادِ دستیار که آدم تأییدش کند با نامِ آدم اجرا می‌شود؛ درست، چون آدم کلِ متن را دیده است.
   ۱. ولی «آدم» یعنی هر command ی که آدم زده، نه فقط فرمِ ویرایش (M). ماژولی که درونِ کارِ خودش tx.update را با ctx ِ آدم صدا بزند هم از این در رد می‌شود.
      امروز ندیدم کسی به آن برسد: آن‌هایی که دیدم اول ردیف را می‌خوانند و همان‌جا خطا می‌گیرند. پس ماژول نگهش داشته، نه هسته.
      بهتر (J، برای F): Tx::update ِ ماژول همیشه رد کند؛ فقط درِ خودِ هسته باز باشد. شرطِ F هم همین بود: «نه import».

━━ روی ردیفی که خوانده می‌شود می‌نویسد؟ ━━
نه (M). ردیفی که JSON است و object، همان راهِ همیشگی را می‌رود، حتی اگر با نوعش نخواند. خواندن و نوشتن درونِ یک نوبتِ نوشتن‌اند و version هم سنجیده می‌شود، پس کسی میانشان جا نمی‌شود.
یک چیز تنگ‌تر هم شده: null و [1] را پیش از این هر برنامه‌ای می‌توانست بازنویسی کند؛ حالا فقط آدم.

━━ delete_in ━━
بله (M). مرجع‌ها و version مثلِ قبل، event از محتوا هیچ نمی‌گوید، و پیش‌نمایش هم به‌جای خطا جواب می‌دهد.

━━ hook ━━
before() ِ خالی و نه «هیچ»: درست (M). قاعدهٔ «این را فقط برنامه پر می‌کند» برقرار می‌ماند.

   ۲. نوعی که CUSTOMER دارد (M): هیچ ماژولی هنوز ندارد، پس امروز کسی را نمی‌گیرد. customer_field پیش از این راه ردیف را می‌خواند. متنی که JSON نیست همان خطای قدیمی را می‌دهد و درمان
      به آن نمی‌رسد. null بدتر است: ردیف بی‌صاحب نوشته می‌شود و مشتری دیگر آن را نمی‌بیند و پاک کردنِ حسابش هم پیدایش نمی‌کند.
      و تا یک متنِ خراب هست، پاک کردنِ حسابِ هر مشتری با json_extract خطا می‌گیرد (customer_records.rs، M).
      پیش از اولین نوعِ CUSTOMER (J): برای چنین نوعی بازنویسی با کدِ روشن رد شود؛ صاحبش را کسی نمی‌داند. حذف باز بماند.

یک چیز گفته شود (J): متنِ خرابِ قبلی با بازنویسی می‌رود و جز در پشتیبان جایی نیست. همان یک جمله روی صفحه بس است.
```

## 2026-12-31 · outbox::withdraw (fed006a35): yes; the lease holds, one line of doc and one line in the delivery pass
About: `claude/engine-withdraw` fed006a35 (core outbox.rs, eventlog.rs, engine store/brief.rs, run.rs) on agent-row-3 and engine-doors-1; read, not run

```text
برای ۵ و engine-spec · M = در کد دیدم، J = نظر · چیزی اجرا نکردم

fed006a35: بله. دو تغییرِ یک‌خطی، هیچ‌کدام جلویش را نمی‌گیرد.

━━ هم پس گرفته شود و هم برود؟ ━━
در راهِ عادی نه (M). برداشتن برای فرستادن و پس گرفتن هر دو نوشتن‌اند و پشتِ هم می‌آیند:
   · اول پس گرفتن: ردیف نیست، فرستنده صفر ردیف برمی‌دارد و نمی‌فرستد، حتی اگر متن را از پیش خوانده باشد.
   · اول برداشتن: next_at همان لحظه + ۱۲۰ است و withdraw به آن دست نمی‌زند.
   · «دوباره بفرست» در همان لحظه: اگر اول باشد پیام منتظر است و حذف می‌شود؛ اگر دوم باشد متنی نیست و رد می‌شود.
این فقط وقتی درست است که صداکننده قفلِ نوشتن را از پیش داشته باشد؛ تنها صداکنندهٔ امروز دارد (begin_write_in). با transaction ِ معمولی، now پیش از قفل خوانده می‌شود و
پیامی که همان وسط برداشته شده حذف می‌شود.
   ۱. یک خط در توضیحِ withdraw: «tx از پیش قفلِ نوشتن را دارد»، مثلِ eventlog::append.

━━ گفته شود پس گرفته شد، ولی رفته باشد؟ ━━
یک لحظه هست (M): فرستنده پیام را داده و پیش از ثبت کشته شده، یا ثبت تا پایانِ مهلت نشده. پس از ۱۲۰ ثانیه ردیف مثلِ منتظر است و حذف می‌شود. هیچ برنامه‌ای این را نمی‌داند، و حذف
بهتر از دوباره رفتن است. ولی «so that they never do» بیش از حد می‌گوید. پیامِ ناموفقی که شاید رسیده، delivery = unknown اش را نگه می‌دارد؛ درست.
امروز به کسی گفته نمی‌شود: brief شمارش را دور می‌ریزد. اگر روزی به آدم گفته شود (J): جواب برای هر id جدا باشد، نه یک عدد، و رویداد هم بنویسد.
ساعتِ سرور اگر وسطِ فرستادن عقب برود همین می‌شود؛ نادر، بماند.

━━ آنچه تازه باز شده ━━
   ۲. پیامِ صبحِ دیروز می‌تواند هنوز برود (M). ردیفی که نوبتِ بعدی‌اش تا ۱۲۰ ثانیهٔ دیگر است می‌ماند؛ همان دور بعد از آن می‌فرستد، و due_at برای هر کانال جدا خوانده می‌شود. اگر
      فرستادنِ بله طول بکشد، نوبتِ پیامکِ دیروز وسطِ همان دور می‌رسد و می‌رود. کدِ قبلی این را حذف می‌کرد. کم پیش می‌آید و زیانش یک پیامِ کهنه است.
      درستش (J): due_at یک بار، اولِ pass و بیرون از حلقهٔ کانال‌ها. پنجره از چند دقیقه به چند هزارم ثانیه می‌رسد و دورِ بعد حذفش می‌کند.

━━ بقیه ━━
   · caused_under با بازه همان جوابِ substr را می‌دهد و درونِ همان transaction پرسیده می‌شود (M). بله.
   · روی agent-row-3 تمیز می‌نشیند؛ با dev فقط LEAVES.md دستی است (M).
   · برای F: LINES_IN_A_CIRCLE ۱۰۳۶۶ → ۱۰۴۳۹. نظرِ من بله: به‌جایش دو نوشتنِ مستقیم و SQL ِ دفترِ رویداد از engine رفته است.
```

## 2026-12-31 · #603, old personal values out of the settings' history (c3b0a08f3): yes to the SQL; one word before it freezes, and a fuller sentence about copies
About: `2f7cd0f05..c3b0a08f3` (the migration, settings/mod.rs), daftar/history.rs, backup.rs, deploy/karb-ctl, deploy/README.md. The migration's SQL was run on a made-up table of my own (SQLite 3.55, not the repository's build); no repository test was run

```text
برای ۵، contract-crate، F و ۱۳ · M = در کد دیدم یا روی پایگاهِ ساختگی امتحان شد، J = نظر

c3b0a08f3: SQL بله. پیش از یخ زدن یک کلمه اضافه شود (look)، و جملهٔ پشتیبان کامل شود.

۱. همه‌جا پیدا شده؟
   · revisions (M): بله، تنها جدولی که مقدارِ کهنه را برای همیشه نگه می‌داشت. فهرستِ migration با AUDIT_VALUES ِ امروزِ هر ۱۵ گروه یکی است؛ با برنامه‌ای کوچک سنجیدم.
   · نسخه‌های سند (M): فقط ظاهر (theme) آنجاست، نه شماره. changeset هم فقط همان را می‌پذیرد. نمایهٔ جست‌وجو تنظیمات را ندارد.
   · صندوقِ پیام (M): شمارهٔ کهنه در ردیفِ پیام‌هایی که به آن رفته می‌ماند، تا ۷ روز؛ بعد sweep خودش پاک می‌کند. migration لازم ندارد.
   · دفترِ رویداد (M): از v0.2.0 مقدار ندارد. v0.1.0 (۷ تا ۸ دسامبر) کلِ گروه را در دفتر می‌نوشت؛ آن روز notify فقط شناسهٔ گفت‌وگوی بله داشت، نه شماره. اگر سایتی از آن روز
     مانده، آن شناسه در دفتر است و از زنجیره بیرون نمی‌آید. پیش از انتشار یک شمارش روی سایتِ واقعی: event های settings که متنشان bale_chat_id یا sms_phone دارد. انتظار: صفر.
۲. زنجیره کامل است؟ بله (M): به event_log دست نمی‌خورد.
۳. برنامهٔ قدیمی رویش بالا می‌آید؟ نه، و درست است (M): مثلِ هر migration، برنامه‌ای که آن را نمی‌شناسد شروع نمی‌کند. rollback پایگاهِ پیش از ارتقا را برمی‌گرداند، و ارتقای بعدی همین
   پاک کردن را دوباره انجام می‌دهد. پس سوراخی نمی‌ماند.
۴. روی تاریخچهٔ بزرگ می‌ایستد؟ نه (M، پایگاهِ ساختگی): ۱۰٬۰۰۰ ردیف ۰٫۲ ثانیه، ۵۰٬۰۰۰ ردیف ۱٫۲. مهلتِ بالا آمدن ۶۰ ثانیه است.
   حالت‌های ناجور هم درست‌اند (M): کلیدِ تکراری، کلیدِ نقطه‌دار یا گیومه‌دار، متنِ خراب، null، شمارهٔ بزرگ. ردیف‌های غیرِ settings دست نمی‌خورند و هر دو trigger پس از آن کار می‌کنند.

پیش از یخ زدن:
   · theme.look (M): فیلدِ «سبک» در AUDIT_VALUES ِ theme نیست، پس مقدارش هم از تاریخچه می‌رود، در کنارِ شماره‌ها، و برنمی‌گردد. شخصی نیست و از قلم افتاده است.
     امروز به کاربر نمی‌رسد: برگرداندنِ ظاهر از سند می‌خواند، نه از این جدول. ولی این تنها فرصت است: look هم در ThemeGroup بیاید و هم در فهرستِ migration؛ یا F بگوید نخواهد.

جملهٔ «پشتیبان‌های قدیمی مقدار را تا پایانِ مدتشان دارند»: درست، ولی کامل نه (M).
   · پشتیبانِ روزانه و پیش از ارتقا روی خودِ سرور: ۳۰ روز، به شرطی که پشتیبان‌گیریِ آن سایت روشن بماند؛ اگر خاموش شود، چیزی پاک نمی‌شود.
   · نسخهٔ بیرون از سرور (karb-offsite، رمزشده، در گروهِ خصوصی): هیچ مدتی ندارد و خودش پاک نمی‌شود.
   · karb.db.before-<زمان> که restore و rollback کنار می‌گذارند: هیچ‌وقت خودش پاک نمی‌شود.
   پس یا آن دو هم مدت بگیرند (J، بهتر)، یا متن بگوید «در نسخه‌های کنارگذاشته تا وقتی کسی پاکشان کند». تصمیمِ بنیان‌گذار؛ جلوی این commit را نمی‌گیرد.
```

## 2026-12-31 · there-and-back waits until the site has done what it owed (3f42d89d9): yes
About: scripts/there-and-back at `3f42d89d9`; read, not run

```text
برای ۵، سازندهٔ آزمون‌ها و F · M = در کد دیدم، J = نظر

یک خط: نه، چیزی کمتر از پیش نگاه نمی‌شود؛ یک سنجش هم بیشتر شده. بله، بی تغییر برود.

   · فهرستِ جدول‌ها و مقایسهٔ ردیف‌به‌ردیف دست نخورده است؛ فقط لحظهٔ عکس دیرتر شده (M).
   · سایتی که کارِ بدهکارش را در ۶۰ ثانیه نکند، پیش‌تر دیده نمی‌شد و حالا FAIL ِ خودش را دارد، با نامِ کار (M).
   · اگر کاری درست پس از عکس سر برسد، نتیجه یک FAIL ِ نابجاست، نه چیزی که از دست برود (M).
   · کارِ یک‌باره‌ای که شکست خورده در «بدهکار» شمرده نمی‌شود (M)؛ پیش‌تر هم کسی نگاهش نمی‌کرد. می‌شود در همان خط با نام گفته شود (J).

   چیزی که از قلم می‌افتد، و پیش از این هم فقط تصادفی بود (J): ارتقا وقتی کاری نیمه‌مانده است. در دنیای واقعی همین‌طور است. روزی یک حالتِ جدا: بنویس، بی صبر ارتقا بده، و ببین
   کار پس از آن یک بار انجام شده، نه هیچ و نه دو بار. نه امشب.
```

## 2026-12-31 · kernel.members, the customers' list as a kernel read (499ba99c6): yes
About: `85df9b271..499ba99c6` (kernel_reads.rs, named_read.rs, debt_guard.rs, api/views.rs) beside api/end_users.rs and end_user.rs as they stand; read, not run

```text
برای ۵، contract-crate، ۱۳، G و F · M = در کد دیدم، J = نظر

499ba99c6: بله، بی تغییر. دو پرسش، یک خط: فقط کارمندِ واردشده‌ای که end_user:read دارد می‌پرسد، و جوابش چیزی بیش از صفحهٔ امروز ندارد.

   · چه کسی (M): آدمِ واردشده با همان حقِ امروز. دستیار رد، حتی اگر حق داشته باشد؛ هیچ ماژولی نمی‌تواند در asks نامش را ببرد؛ کلید، مشتری و بازدیدکننده به این نشانی راه ندارند.
     جواب no-store است.
   · چه می‌دهد (M): شناسه، روزِ ثبت، آخرین ورود، شمارِ نشست‌ها، و شمارِ کل. نه نام، نه کدِ ورود، نه شماره. صفحهٔ امروز هم به‌جای شماره فقط «پوشیده» می‌فرستد، بی هیچ رقمی.
   · جست‌وجو با شماره یا چهار رقمِ آخر مثلِ امروز است (M): کسی که شماره را می‌داند می‌فهمد عضو هست یا نه. همان حق و همان راه؛ چیزِ تازه‌ای باز نشده.

دو خواستِ پیشینِ من هر دو هست (M): خواندن‌های kernel در فهرستِ خواندن‌ها و فهرستِ فیلدهای آدم‌اند، و حقِ نادرست جلوی شروع را می‌گیرد، با آزمون.

هنگامِ پیوستن، برای ۱۳:
   · «فقط آدم» امروز در server سنجیده می‌شود (views.rs)، با نامِ همین یک خواندن در kernel. با pages-line آن سه سنجش به may_ask می‌رود؛ این چهارمی هم باید برود، وگرنه بی‌صدا می‌افتد.
     با read-mine جای بهترش پیدا می‌شود: load_screen_as صداکننده را دارد و خودش می‌تواند رد کند (J).
   · با dev و read-mine: named_read.rs، شمارها، api/mod.rs و فهرستِ نام‌های انگلیسی.
```

## 2026-12-31 · ENGINE_QUERIES_IN_STORE 11 -> 17 (c87c124a2): yes
About: engine/src/store on `c87c124a2` against server/src and engine/src/store on its base `5a6b64908`; the SQL texts compared by a small program, no test run

```text
برای ۵، سازندهٔ ردیفِ دستیار، ۱۳ و F · M = در کد دیدم، J = نظر

یک خط: بله؛ هر شش تا پیش از این در server بودند، هیچ‌کدام تازه نیست، و هیچ‌کدام در server نمانده است.

   · متنِ SQL ها را با برنامه‌ای کوچک کنارِ هم گذاشتم (M): یکی از api/agent.rs (فهرستِ گفت‌وگوها) و پنج تا از brief.rs. متن‌ها همان‌اند. هفت متن‌اند در شش صدا، چون پاک کردنِ گزارش‌های
     کهنه دو متن را با یک صدا اجرا می‌کند.
   · جایشان همان پوشه است (M، قاعدهٔ F: SQL ِ engine فقط در store/). ولی از پنج تای گزارش هیچ‌کدام جدولِ خودِ engine را نمی‌خواند: دفتر، صندوقِ پیام و کاربران مالِ kernel اند.
     پس اینجا مهمان‌اند، نه صاحب‌خانه. F جانشین‌ها را نام برده: withdraw، auth::admins و eventlog::of_entity؛ با آن‌ها عدد پایین می‌آید.
   · با پیوستنِ engine-doors-1 (که بله دارد) خطِ alerts هم می‌رود: ۱۷ می‌شود ۱۶. هر که دوم آمد، عدد را پایین بیاورد.
   · table_writers.rs حالا درست می‌گوید engine با outbox چه می‌کند و چرا؛ همان که خواسته بودم.
   ae67c8840 (سرِ برند) در شاخه‌هایی که من می‌گیرم نیست؛ آن پیوستن را ندیده‌ام، فقط همین head را.
```

## 2026-12-31 · Retention, one tenant a write (528e50721): yes · fleet's two small things (fb83c9f66): yes
About: `8103da6b1..528e50721` in charges/records.rs; `fb83c9f66` in fleet/usage.rs; read, not run

```text
برای ۵، accounts، steward و F · M = در کد دیدم، J = نظر

۱. charges.retention، 528e50721: بله، راه درست است و بی تغییر برود.
   · هر مستأجر نوشتنِ خودش را دارد و درونِ همان نوشتن دوباره پرسیده می‌شود (M): قراردادی که در این میان بسته شده، او را نگه می‌دارد.
   · ردشده جای کسی را نمی‌گیرد، خطای پایگاه دور را می‌ایستاند، و «هیچ‌کدام نرفت» شکست است (M).

   دو حرف برای بعد (J):
   · این کار با بقیه یک فرق دارد: کنار ماندن یعنی نام و شمارهٔ یک آدم پس از مهلت می‌ماند. تا وقتی دیگری پاک می‌شود، کار «موفق» است و فقط log می‌داند. چون left_out در جواب هست،
     همان قاعدهٔ «یک خط در پیامِ صبح» برای این هم بیاید؛ یا پاک کردن ردیفِ ناجور را هم بپذیرد: فقط نام و شماره را بردارد و بقیه را نسنجد.   ← برای F
   · مستأجری که متنش اصلاً JSON نیست هنوز کلِ دور را می‌ایستاند، چون خودِ پرسش روی آن خطا می‌دهد (M). بلند است، نه بی‌صدا. برای مستأجر می‌شود کنارش گذاشت (json_valid)؛
     برای قرارداد ایستادن درست است، چون معلوم نیست مالِ کیست.

۲. fb83c9f66: بله. هر دو هست (M): نویسهٔ کنترلی هم کنار می‌رود، با آزمون، و نامِ سایت در log می‌آید.
```

## 2026-12-31 · Deleting a row that can't be read (delete_in, 5bb7cc6f1): yes · the task rules, one odd request (977da5e8d): yes
About: core/entity/mod.rs, eventlog.rs, module_db.rs on `5bb7cc6f1`; work/pass.rs, leads/reads.rs, proposal_sweep.rs on `977da5e8d`; read, not run

```text
برای ۵، سازندهٔ crm، m2، steward و F · M = در کد دیدم، J = نظر

۱. delete_in: بله. یک خط: رد کامل می‌ماند، و از این راه چیزی حذف نمی‌شود که پیش از این حذفش بسته بود، جز همان ردیفِ ناخوانا.
   · رد (M): چه کسی، کی، با کدام فرمان، کدام نوع و کدام شناسه، همه در event هست و رویدادهای پیشینِ همان ردیف هم سرِ جایش است. متنِ ناخوانا در event نمی‌آید، چون شاید حرفِ
     آدم در آن باشد. و پیداست که ناخوانا بوده: before در حذفِ عادی دست‌کم {} است و اینجا خالی.
   · نگهبان‌ها همان‌اند (M): حقِ حذف، نسخه، پیوندِ رکوردهای دیگر، جدول‌هایی که ردیف را نگه می‌دارند، و hook ِ حذفِ خودِ ماژول، که با شناسه کار می‌کند نه با متن.
     ردیفِ ناخوانایی که خودش به این یکی اشاره دارد هم حذف را رد می‌کند، نه باز.
   · مشتری ردیفِ ناخوانای خودش را از این راه حذف نمی‌کند: صاحبش از خودِ متن خوانده می‌شود، پس ردیف برایش یا نیست یا خطاست، پیش از رسیدن به اینجا (M).
   · یک چیز که با حذف می‌رود و برنمی‌گردد: خودِ «نه»، اگر در آن بوده. شمارهٔ همان آدم در پروندهٔ دیگری از آن پس باز است. دکمهٔ حذف این را پیش از زدن بگوید (J).
     از نو نوشتن، که در ورودیِ پایین خواستم، همین را هم حل می‌کند: آدم می‌تواند «تماس نگیرید» را دوباره بگذارد.

۲. work.rules، 977da5e8d: بله، بی تغییر.
   · درخواستِ ناخوانا کنار می‌رود، شمرده و با شناسه در log گفته می‌شود؛ خطای پایگاه هنوز دور را می‌ایستاند، با آزمون (M). شمار برای هر قاعده جداست، همان که F خواست.
   · unreadable در leads.new_since (M): تنها پرسنده‌اش همین work است و آن را می‌بیند. پرسندهٔ بعدی اگر نگاهش نکند، ناخوانا را «تازه» می‌گیرد؛ توضیحِ read این را می‌گوید و بس است.
   · سایتی که تنها درخواستِ تازه‌اش ناخواناست، تا گذشتنِ مهلتِ همان درخواست هر ده دقیقه «ناموفق» می‌شود. قاعدهٔ F است و درست.
   · {e} در خواندنِ تنظیمِ همین فایل هنوز هست؛ از فهرستِ هفت‌تایی است و چون این فایل حالا دست خورده، همین‌جا .context شود.
   proposal.sweep: فقط آزمون است، پانزده شکلِ خراب؛ کد عوض نشده (M).

۳. be2404e3f (یک دروازهٔ رمز): بله داده شد، ورودیِ پایین.
```

## 2026-12-31 · One password gate (be2404e3f): yes · a "no" that can't be read (5bb7cc6f1): the rule yes, two holes before it joins
About: `87e0205ed..be2404e3f`; `55e0583f6..5bb7cc6f1` (crm/said_no.rs, notice.rs, inbox.rs, direct.rs, core/entity/mod.rs); read, not run

```text
برای ۵، کارگرِ ۳، سازندهٔ crm، ۱۳ و F · M = در کد دیدم، J = نظر

۱. be2404e3f: بله، همان است که خواستم (M). یک دروازه برای هر سایت، «شلوغ است» به‌جای ۵۰۰، و آزمون هر دو را روی سایتِ ساخته‌شده می‌سنجد.

۲. crm-unreadable-no، 5bb7cc6f1
   یک خط: بله، دو حال هست که یک ردیفِ خراب روزها جلوی پیام را می‌گیرد: یکی بی آنکه دلیلش گفته شود، یکی که گفته می‌شود ولی راهِ بیرون رفتنش بسته است.

   · بی‌خبر (M): صندوق فقط وقتی حرف می‌زند که اعلانی منتظر باشد (waiting > 0). ولی همان ردیف هر پیامکِ دیگرِ crm را هم می‌خواباند: تأییدِ نوبت با پیام، پیگیریِ سرنخ، پاسخِ
     گفت‌وگو. همه از closed() می‌گذرند و آن روی متنِ خراب خطا می‌دهد؛ کارمند فقط «خطایی رخ داد» می‌بیند و صندوق خالی است. امروز هم همین است؛ این commit آن را نمی‌بندد.
     درمان: صندوق هر وقت چنین ردیفی هست بگوید، منتظر باشد یا نه؛ و check_sms، send_bale و send_answer پیش از closed() کدِ unreadable_no بدهند، نه خطا.
   · راهِ بسته (M): راهِ بیرون رفتن حذفِ ردیف است، ولی کسب‌وکاری که مخاطب یا فرصتِ فروش دارد حذف نمی‌شود، و مشتری همیشه فرصتِ فروش دارد. پس اگر خودِ یک مشتری خراب شود، پیامِ
     همه می‌ماند تا فرصت‌ها و مخاطب‌هایش هم حذف شوند. آزمون کسب‌وکاری را حذف می‌کند که مشتری نیست، پس این را نمی‌بیند. ویرایش هم روی چنین ردیفی خطا می‌دهد.
     درمان (J): همان ردیف را بشود از نو نوشت: update ِ کامل روی متنِ ناخوانا بپذیرد، با event ای که می‌گوید پیش از آن ناخوانا بود. پیوندها می‌مانند.
     حذف برای ردیفِ بی‌پیوند بماند.                                                                       ← برای F، چون در نوشتنِ kernel است

   مقدارِ عجیب، یعنی «نه» فقط برای همان یکی: بله (M). بی‌خبر هم نیست: در فهرستِ مشتریان با دلیلِ «تماس نگیر» می‌آید. دو آزمونی که عوض می‌شود همین قاعده است و سخت‌تر است.

   چقدر پیش می‌آید (J): بسیار کم. نوشتن از هر راهِ برنامه متنِ خراب یا مقدارِ عجیب نمی‌گذارد؛ فقط دست بردن در خودِ پایگاه. پس عجله‌ای نیست و بهتر است با هر دو درمان برود.

جمله برای بنیان‌گذار، اگر به کار آمد: «اگر پروندهٔ یک مشتری خراب شود و نشود خواند، برنامه به هیچ‌کس اعلان نمی‌فرستد تا کسی آن را درست کند؛ چون شاید در همان نوشته باشد
   تماس نگیرید. به شما گفته می‌شود کدام پرونده است.»
```

## 2026-12-31 · A write runs to its end (B3, 71122696e): yes · a panic answers 500 (B4, a24dc372d): yes
About: `2f7cd0f05..71122696e` (to_the_end.rs, addresses.rs, colleagues.rs, staff.rs) and `2f7cd0f05..a24dc372d` (faults.rs), app.rs, storage.rs, proactive.rs and main.rs as they stand; read, not run

```text
برای ۵، r1، ۱۳ و F · M = در کد دیدم، J = نظر

B3، 71122696e: بله. یک چیز برای بعد: خاموش شدنِ برنامه منتظرِ این کارها نمی‌ماند.
   · کسانی که قطع می‌کنند کارِ بی‌حد تلنبار می‌کنند؟ در زمان نه، در شمار سقفِ تازه‌ای نیست (M). بدنه‌ای که نیمه بماند با قطعِ خط خطا می‌دهد و کار همان‌جا تمام می‌شود، بارگذاری
     هم. نوبتِ نوشتن، دروازهٔ رمز و هر سرویسِ بیرونی مهلتِ خودش را دارد. سقف‌های هر نشانی و هر آدم مثلِ قبل پیش از کار شمرده می‌شوند. کارِ درازِ دستیار از پیش جدا بود.
   · مهلت هنوز کار را تمام می‌کند؟ بله (M). همهٔ مهلت‌ها درونِ خودِ کارند، نه لایه‌ای بیرونِ این؛ پس چیزی از آن‌ها بی‌اثر نشد. اگر روزی مهلتِ کلی گذاشتند، درونِ این لایه باشد.
   · GET ِ دیگری که می‌نویسد؟ دو تا (M): لینکِ demo (/d/…) و یادداشتِ «پیشنهاد باز شد». هر دو یک command و یک transaction اند، پس نیمه‌کاره نمی‌مانند؛ بدترین حال، یک باز شدن
     شمرده نمی‌شود، مثلِ امروز. در فهرست نیایند. برگشت از بانک تنها GET ِ چندقدمی است و درست در فهرست است.
   · خاموش شدن منتظر می‌ماند؟ برای کسی که هنوز وصل است بله؛ برای کسی که قطع کرده نه (M): خط بسته است و کارِ جدا با پایانِ برنامه بریده می‌شود. مثلِ امروز است، نه بدتر.
     درمان، کارِ جدا (J): این کارها شمرده شوند و serve پیش از رفتن تا ده ثانیه منتظرشان بماند. هنگامِ هر ارتقا همین لحظه پیش می‌آید.
   · switch_off (M): هر سه نوشته یک commit دارند، حق‌ها پیش از آن سنجیده می‌شوند و نسخهٔ کهنهٔ هشدارها همه را رد می‌کند. set_active_in با F.

B4، a24dc372d: بله.
   · بیرونِ لایهٔ B3 است؟ باید باشد و handover همین را می‌گوید، ولی هر کدام روی شاخهٔ خودش است و هنگامِ پیوستن app.rs تداخل می‌دهد (M). ترتیبِ درست: اول to_the_end، آخر faults.
     برعکس اگر بنشیند، panic ِ یک نوشتن بی‌جواب می‌ماند. آزمونِ panics یک POST دارد، پس آن را می‌بیند: پس از پیوستن حتماً اجرا شود.
   · جوابِ نیمه‌فرستاده؟ این لایه فقط تا آغازِ جواب را می‌گیرد (M). panic در میانهٔ فرستادن، خط را ناتمام می‌بندد و گیرنده می‌فهمد کامل نیست. درست همین است؛ ۵۰۰ دیگر ممکن نیست.
   · متنِ panic به صداکننده نمی‌رسد و نوشتنِ باز برمی‌گردد (M).

پس‌گرفتن، fleet-report-keep 69a5d954c (ورودیِ پایین): گفته بودم آزمون ندارد. دارد، در fleet/src/tests.rs، و همان سه سایت را می‌سنجد؛ من فقط پوشهٔ tests را دیده بودم.
   می‌ماند: || c.is_control() و نامِ سایت در log.
```

## 2026-12-31 · One site left out alone (69a5d954c): yes with two small things · the CRM switched off (f958494b6): yes
About: fleet/usage.rs in the hand part of `69a5d954c`, side_declaration.rs as it stands; `8ed37de1b..f958494b6`; read, not run

```text
برای ۵، accounts و ۱۳ · M = در کد دیدم، J = نظر

۱. fleet-report-keep، 69a5d954c: بله، راه درست است: یک نامِ بد نباید شمارشِ همهٔ سایت‌های آن سرور را ببرد. دو چیزِ کوچک:
   · fits_key با سنجشِ خودِ جدول یکی نیست (M): Column::Id نویسهٔ کنترلی را هم رد می‌کند و fits_key نه. چنین نامی هنوز کلِ گزارش را می‌برد.
     یک شرط اضافه شود: || c.is_control().
   · [نادرست، پس گرفته شد: آزمون هست، در fleet/src/tests.rs؛ ورودیِ بالا] آزمونی برای این رفتار ندیدم؛ تغییر در خودِ commit ِ پیوستن آمده و فایل‌های آزمون دست نخورده‌اند (M). یکی: سه سایت، نامِ وسطی با فاصله؛ دو تای دیگر شمرده شوند.
   چه کسی می‌شنود؟ (M) فقط log، یک خط در هر گزارش، با نامِ سرور و شمار، بی نامِ سایت. در داشبورد چیزی گفته نمی‌شود: آن سایت بی عددِ مصرف می‌ماند، مثلِ سایتِ سرورِ قدیمی.
     برای امروز بس است، چون نام را خودِ ما می‌گذاریم (J). فقط نامِ سایت هم در log بیاید، با {:?}؛ وگرنه کسی که خط را می‌بیند نمی‌داند کدام است.

۲. tx-run-crm، f958494b6: بله. هر دو آزمون همان است که خواستم (M): crm خاموش، تأییدِ نوبت یک پیام در صف می‌گذارد و پیگیریِ سرنخ هم. توضیحِ held هم سرِ جایش برگشت.
   هنگامِ پیوستن با dev پانزده فایل تداخل دارد، چون روی دستهٔ ۸ است. یادداشتِ قبلی دربارهٔ quiet و conned در Tx همان‌جا به کار می‌آید.
```

## 2026-12-31 · The seventh place, core/notify.rs; row_fault's guard (f91e62d9a, in batch-9 260f20f3d): harmless today, repair it
About: core/notify.rs, wallet.rs, command_error.rs, tests/error_words.rs on `260f20f3d`; read, not run

```text
برای ۵، m2، steward و F · M = در کد دیدم، J = نظر

notify.rs، یک خط: امروز بی‌زیان است، ولی با بقیه درست شود، و اول از همه: برخلافِ آن چهار ماژول، همین یکی از درونِ یک حلقه صدا زده می‌شود.

   · چرا بی‌زیان (M): حلقهٔ «پیام‌های رسیدهٔ بله» خطا را با ? بیرون می‌دهد و row_fault را نمی‌پرسد. پس خطای پایگاه دور را می‌ایستاند، همان که باید.
   · چرا باز درست شود (J): روزی که این حلقه row_fault را بپرسد، خطای پایگاه «یک پیامِ بد» حساب می‌شود، از رویش رد می‌شود و پیامِ وصل کردنِ مدیر گم می‌شود. یک کلمه است:
     .context("linking the Bale chat") به‌جای {e}.
   · wallet.rs:732 (رها کردنِ رزروهای گذشته) هم همین وضع را دارد: درونِ حلقه است (M). این دو پیش از آنکه کارشان به row_fault برسد؛ پنج تای دیگر هر وقت دست خوردند.

خواسته‌های من در f91e62d9a هست (M): نشانیِ فیلد از without_values می‌گذرد؛ قاعدهٔ {:?} و یکتایی در توضیحِ تابع نوشته شده؛ نگهبان چندخطی می‌بیند و فهرستش بسته است.
   گیومهٔ تنها هم حالا تا آخر حذف می‌شود؛ آن را من ندیده بودم.
   یک شکل را نگهبان نمی‌بیند: anyhow!(e.to_string()) و مانندش. امروز در جست‌وجوی خودم نبود؛ یک خط به خواننده اضافه شود (J).
```

## 2026-12-31 · At most two password checks at once (87e0205ed): yes, with one gate instead of two
About: `2f7cd0f05..87e0205ed` in core/auth.rs; its users in server/app.rs, core/staff.rs and redeem_setup_link as they stand; read, not run

```text
برای ۵، کارگرِ ۳ و ۱۳ · M = در کد دیدم، J = نظر

87e0205ed: بله، با یک تغییر: امروز سایت دو دروازه دارد، نه یکی، پس سقف چهار است، نه دو.

پرسش‌ها:
   · کسی که پیش‌تر رد نمی‌شد حالا رد می‌شود؟ در یک هجومِ کوتاه نه: چهار تا ۲ ثانیه و دو تا ۴ ثانیه یک ظرفیت‌اند (M). روی ماشینِ یک یا دو هسته‌ای بهتر هم شد.
     در فشارِ پیوسته روی ماشینِ چهار هسته‌ای بله: توان نصف می‌شود و نوبتِ بیش از ۴ ثانیه «زیاد بود» می‌گیرد. این بهای همان حافظه است.
   · هشت ورودِ غلطِ کند ورودِ درست را نگه می‌دارد؟ چهار نوبت، بعد نوبتِ اوست؛ صف به ترتیبِ آمدن است (M). تا وقتی هر سنجش زیرِ یک ثانیه باشد، رد نمی‌شود.
   · انتظار چیزی را نگه می‌دارد؟ نه (M). نه اتصالِ پایگاه، نه قفلِ نوشتن: رمزِ ذخیره‌شده پیش از صف خوانده و اتصال پس داده می‌شود، و نوشتن پس از آن است. کسی که در
     صف قطع کند جا نمی‌گیرد؛ سنجشی که شروع شده تا آخر می‌رود و جایش را خودش پس می‌دهد، با panic هم.

تغییر (M):
   · app.rs:1157 برای همکاران و app.rs:1329 برای ورود، هر کدام PasswordGate::standard() ِ خودش را می‌سازد. پس دو به‌علاوهٔ دو. یکی ساخته شود و clone ِ آن داده شود؛ خودِ
     نوع می‌گوید clone همان جاها را شریک است.
   · test ِ تازه فقط یک دروازه را می‌شمارد، پس این را نمی‌بیند. از سایتِ ساخته‌شده پرسیده شود: هر دو جا گرفته، و ساختنِ همکار هم باید صبر کند.
   · همراهِ همین: در staff.rs:322 «جا نبود» (AuthError::Busy) خطای ۵۰۰ می‌شود. به CommandError::Busy برگردد، تا مدیر «شلوغ است، دوباره بزنید» بشنود.

نه حالا (J): redeem_setup_link برای هر صداکننده دروازهٔ تازه می‌سازد. فقط با لینکِ زنده به آنجا می‌رسد، پس از بیرون باز نیست.
   change_password سه بار پشتِ هم صف می‌کشد؛ در بدترین حال ۱۲ ثانیه. اگر وسطش رد شود چیزی عوض نشده است.
```

## 2026-12-31 · m.step and tx.run; the CRM's sending as three steps (8ed37de1b): yes, with one test more
About: `5d79d00d3..8ed37de1b` (core/module_db.rs, named_read.rs; crm/steps.rs, direct.rs; appointments/approve.rs, channels/send.rs and reply.rs, leads/follow_up.rs; step.rs, runs_list.rs); read, not run

```text
برای ۵، accounts، ۱۳ و F · M = در کد دیدم، J = نظر

8ed37de1b: بله، با یک آزمونِ دیگر پیش از پیوستن (پایین).

پرسش‌ها، هر کدام یک خط:
   · نوشتنِ بیرونی شکست بخورد و پیام برود؟ نه (M). پیام فقط ردیفی در صف است، درونِ همان نوشتن؛ فرستنده فقط ردیفِ ثبت‌شده را می‌بیند.
   · نوشتنِ بیرونی بماند و پیام گم شود؟ نه (M). صف، شمارشِ روز و ردیفِ صداکننده یک commit دارند. اگر قاعده‌ها نگذارند، «نه» یک جواب است: نوبت و سرنخ کار را رد
     می‌کنند و گفت‌وگو کدش را کنارِ پیام می‌نویسد، مثلِ امروز.
   · صداکننده خطای قدم را بگیرد و باز commit بزند؟ نمی‌تواند (M). پس از خطا، یا رها شدن در نیمهٔ راه، commit رد است و قدمِ دیگری هم اجرا نمی‌شود. هر دو test دارند.
   · crm خاموش، پیامِ نوبت می‌رود؟ بله، مثلِ امروز (M، از روی کد): خاموش بودنِ صاحب سنجیده نمی‌شود. گفت‌وگو خودش پیش از آن می‌پرسد و رد می‌کند، مثلِ امروز.
   · قدم به چیزی فراتر از جدول‌های صاحبش می‌رسد؟ با درهای kernel نه (M): در آن لحظه فقط رکوردها و جدول‌های صاحب دستِ اوست، و دیدِ صداکننده از مشتری‌ها هم همان
     می‌ماند. با tx.conn() بله، مثلِ هر کدِ دیگرِ ماژول؛ و قدم‌های crm امروز همه با آن کار می‌کنند. شمارنده‌اش هست.
     صداکننده چیزی از دستِ صاحب نمی‌گیرد: پیش از برگشتنِ جواب پس داده می‌شود.

آن سه مسیر یکی‌یکی مقایسه شد (M): همان تابع‌ها با همان ورودی‌ها و همان ترتیبِ قاعده‌ها. «نه تماس نگیر» هنوز پیش از قاعدهٔ بله گفته می‌شود.

آزمونی که کم است: F هر سه را با crm ِ خاموش خواست. گفت‌وگو دارد (M)؛ برای تأییدِ نوبت و پیگیریِ سرنخ پیدا نکردم. آزمونِ عمومی در step.rs هست، ولی چیزی که
   نباید برای مشتری بشکند همین دوست. هر کدام چند خط: crm خاموش، تأیید، یک ردیف در صف.

خرده:
   · leads/follow_up.rs: توضیحِ held حالا بالای answered افتاده است.
   · «این build ِ crm ندارد» فقط در channels با نام گفته می‌شود؛ نوبت و سرنخ خطای خواندنِ JSON می‌دهند. crm همیشه در build هست، پس امروز به کسی نمی‌رسد.

هنگامِ پیوستن با dev، برای ۱۳: Tx آنجا دو چیزِ تازه دارد (quiet و conned، از کلیدها). run باید self.db را همان‌طور پس بدهد که گرفته؛ آن وقت نوشتنِ آرامِ یک کلید با
   قدم هم آرام می‌ماند و commit ردش می‌کند. یک سطر در test ِ آن خوب است (J).
```

## 2026-12-31 · CommandError::row_fault (0aefa9e0d): yes; one word through the cleaner, and a closed list before the ten jobs
About: `a303de5f4..0aefa9e0d` in core/command_error.rs; its caller appointments/due.rs on `f4236153e`; where modules put an error into words; read, not run

```text
برای ۵، m2، سازنده‌های کارِ زمان‌دار، G و F · M = در کد دیدم، J = نظر

0aefa9e0d: بله. یک خط: خطای پایگاه در هر پیچشی که نوعش را نگه دارد None است و match هیچ «_» ای ندارد؛ دو سوراخِ کوچک می‌ماند که هر دو از بیرونِ تابع می‌آید.

خطای پایگاه (M):
   · خام، با جملهٔ جلویش (context)، درونِ خطای hook، و چند لایه: None. جمله‌ای که جلوی خطا آمده «کلمهٔ خودمان» حساب نمی‌شود، چون زنجیره شمرده می‌شود.
   · سوراخ همان است که F نوشت: کسی که با {e} آن را متن کند. امروز در ماژول‌ها چهار جا دیدم: work/pass.rs:186، charges/setup.rs:205، crm/offer.rs:225،
     redirects/lib.rs:175. در kernel دو تا: wallet.rs:732 و 808. هیچ‌کدام امروز درونِ حلقه‌ای نیست که row_fault را صدا بزند، پس چیزی خراب نیست.
     appointments، تنها صداکنندهٔ امروز، از این‌ها ندارد.
     پیش از ده کار (J): یک نگهبانِ متن با همین فهرستِ بسته؛ هفتمی قرمز. درمانِ هر کدام یک کلمه است: .context("…") به‌جای {e}.
     (جست‌وجوی من خط به خط بود؛ anyhow! ِ چندخطی را شاید ندیده باشم. نگهبان باید چندخطی ببیند.)
   · خطای یکتایی و ستونِ ناخوانا هم خطای پایگاه است، پس دور می‌ایستد. حکمِ F است و محتاط؛ ولی سازندهٔ هر کار بداند: اگر یک ردیف می‌تواند به یکتایی
     بخورد، همان‌جا به کلمهٔ خودمان برگردد، مثلِ slot.taken، وگرنه همان یک ردیف هر ساعت همه را نگه می‌دارد.

حرف، شماره یا نامِ آدم در دلیلِ log:
   · متنِ درونِ گیومه و هر کلمه با بیش از سه رقم می‌رود، رقمِ فارسی هم (M). مقدارِ ردیفِ ناخوانا همیشه درونِ گیومه است.
   · نامی که خودِ ما بی‌گیومه در جمله بگذاریم می‌ماند. امروز چنین جمله‌ای در ماژول‌ها پیدا نکردم (M). قاعده در توضیحِ تابع بیاید: «مقدار را با {:?}
     بنویسید، نه {}».
   · تغییر، یک کلمه: در Invalid نشانیِ فیلد هم از without_values بگذرد. نشانی از کلیدهای خودِ داده ساخته می‌شود (M: base/validate.rs:54) و در فیلدی که کلیدش
     آزاد است می‌تواند شماره باشد. کدها ثابت‌اند.

در due.rs درست به کار رفته (M): هر گروه که شکست، یکی‌یکی؛ دلیل فقط از همین تابع به log می‌رود، کنارِ شناسه؛ و خطای پایگاه بیرون می‌آید.
```

## 2026-12-31 · A query key comes once, the inbox only to staff (b59356a73): yes
About: `98a228669..b59356a73` in addresses.rs; the templates' GET forms, web/dashboard's clients and module_pages.rs as they stand; read, not run

```text
برای ۵، mcp، contract-crate، ۱۳ و F · M = در کد دیدم، J = نظر

b59356a73: بله. یک خط: هیچ نشانیِ ماژولی و هیچ فرمِ مرورگریِ ما امروز یک کلید را دو بار نمی‌فرستد؛ تنها جایی که به‌حق می‌فرستد فهرستِ رکوردهاست، و آن از این
   راه نمی‌گذرد.

   · فهرستِ رکوردها (M): داشبورد برای صافیِ چندتایی is=a&is=b می‌فرستد (entities.ts). آن نشانیِ خودِ server است، نه ماژول، و دست نخورده.
     اگر روزی نشانیِ یک ماژول شود، اول باید جایی برای «چند مقدار» داشته باشد؛ وگرنه صافی می‌شکند.
   · فرم‌های ما (M): مقایسهٔ مجوزها چندتایی است ولی نامِ هر خانه جداست (c.1، c.2). جست‌وجو، خرید و نوبت هر کلید را یک بار دارند.
   · صفحه‌های ماژول‌ها از module_pages می‌گذرند و مثلِ امروز آخری را برمی‌دارند (M). این تغییر به آن‌ها نمی‌رسد.
   · صندوق (M): فقط Person و Staff؛ به شکلِ match، پس MaybeMember هنگامِ پیوستن پرسیده می‌شود (جوابش: نه).

یک حرف برای هنگامِ پیوستن با plan-pages، ← برای F (J):
   /plans و رسید نشانی می‌شوند و آدمِ بیرون بازشان می‌کند. لینکی که در راه یک برچسبِ تبلیغ را دو بار گرفته (utm_source دو بار) آنجا به‌جای صفحه یک JSON ِ ۴۲۲ نشان می‌دهد؛ امروز
   صفحه باز می‌شود. لینکِ demo هم همین حالا همین‌طور می‌شود. پیشنهاد: رد فقط زیرِ /v1/؛ بیرونِ آن آخری بماند، مثلِ صفحه‌ها. زیانی ندارد، چون آنجا
   «فقط این‌ها» پرسیده نمی‌شود.

تداخل: با dev هیچ.
```

## 2026-12-31 · The engine asks the kernel, step 1 (a5a46fd72): yes; about ten lines may go
About: `8371e2420..a5a46fd72` (core/eventlog.rs, proposal.rs, engine/assistant/turn.rs, journal.rs, owner_alerts.rs), migrations 0003 and 0028, engine/run.rs as it stands; read, not run

```text
برای ۵، engine-spec و F · M = در کد دیدم، J = نظر

a5a46fd72: بله. یک خط: همان ردیف‌ها، روی سایتِ قدیمی هم، چون نه جدولی عوض شده نه نمایه‌ای؛ سه تای دفتر نمایه دارند و هیچ‌کدام کلِ دفتر را نمی‌گردد.

   · caused (M): همان دو پرسش، با نمایهٔ cause که از پیش هست (migration ِ 0028).
   · caused_under (M): پیش‌تر substr بود و همهٔ دفتر را می‌گشت؛ حالا بازه است. ردیف‌ها همان، برای هر پیشوندی که engine می‌سازد.
   · logged_since (M): همان SQL، با نمایهٔ (نوع، شناسه). فقط eventهای همان یک شناسه را می‌بیند.
   · Proposals::filed (M): همان SQL. نمایه‌ای برایش نیست، پیش از این هم نبود: جدولِ پیشنهادها را می‌گردد، نه دفتر را. جدول کوچک است؛ نمایهٔ تازه نخواهید.
   · filed ِ درونِ engine حالا سه پرسشِ پشتِ هم است نه یکی (M). بی‌خطر است، چون اجاره دستِ همین اجراست و کسِ دیگری در آن میان چیزی نمی‌گذارد.

۶۰ خط: چهار تابع لازم‌اند و F نام برده؛ ولی حدودِ ده خطش ارزان می‌رود (J):
   · after_prefix برود. پایانِ بازه: format!("{prefix}\u{10FFFF}"). همان ردیف‌ها، بی حالتِ خاص برای پیشوندِ خالی یا نویسهٔ آخر.
   · logged_since هم مثلِ caused_under با SELECT EXISTS و fetch_one.
   عددِ دایره با همان پایین بیاید. اگر اجرا شروع شده، برای قدمِ ۲ بماند؛ جلوی این را نمی‌گیرد.

یک test ِ کوچک (J): EXPLAIN QUERY PLAN برای caused_under که event_log_cause را نشان دهد؛ همان که proposal/decide.rs برای پرسشِ خودش دارد. نمایه دلیلِ این شکل است و
   امروز هیچ‌چیز نگهش نمی‌دارد.

مانده، برای قدم‌های بعد: engine/run.rs:765 (بستنِ اجراهای کسی که حذف می‌شود) هنوز با substr کلِ دفتر را می‌گردد، برای هر اجرا یک بار و درونِ قفلِ نوشتن (M). روی دفترِ بزرگ همین
   یکی کند است. caused_under باید conn هم بپذیرد تا آنجا به کار آید.                                                    ← برای F و engine-spec

تداخل: با dev شمارِ architecture.rs و LEAVES.md؛ با agent-row-3 هم store/mod.rs و debt_guard.rs: خطِ alerts برود، brief بماند.
```

## 2026-12-31 · Readiness::only_samples (91926f612): yes
About: `17b359125..91926f612` (core/owner_work.rs, licenses/owner.rs, server/readiness.rs), module_pages.rs as it stands; read, not run

```text
برای ۵، provision-fixes و F · M = در کد دیدم

91926f612: بله، بی تغییر. هر سه خواستِ F هست.
   · با یک مجوزِ واقعی: false. بی هیچ ردیفی هم false؛ «فقط نمونه» یعنی ردیف هست و هیچ‌کدام واقعی نیست (M، با test).
   · خطای خواندن: false و یک خط در log، با نامِ ماژول و بی متنِ کسی (M).
   · journeys از راهِ همان اشتراکی می‌پرسد که برای readiness از پیش هست (share_readiness، از reads ِ manifest)، نه با نام؛ هر دو نام از server رفته (M).
   · test ِ امروز (pages_holding_only_samples_say_so) دست نخورده و صفحهٔ journeys همان جمله را دارد (M).
   روشِ پیش‌فرض «نه» می‌گوید، پس هیچ ماژولِ دیگری عوض نمی‌شود. با dev و train/receipt تداخلی ندارد.
```

## 2026-12-31 · A read of one's own: NamedRead::mine and read.me() (5b0e7c6fb): yes
About: `a665a113a..5b0e7c6fb` (named_read.rs, module_db.rs, api/views.rs, mine_reads.rs), and named_read.rs on `claude/wallet-reads-4`; read, not run

```text
برای ۵، contract-crate، mcp، ۱۳ و F · M = در کد دیدم، J = نظر

5b0e7c6fb: بله، بی تغییر. یک خط: از هیچ‌کدام از راه‌هایی که شمردید ردیفِ کسِ دیگری نمی‌آید، جز یکی که kernel نمی‌تواند ببیند: load ای که me را بگیرد و در
   پرسش نگذارد. جلوی آن فقط آزمونِ دو نفر است، پس آن آزمون شرط است، نه تعارف.

   · load ِ فراموش‌کار (M): جوابش دور ریخته می‌شود و خطاست.
   · ماژولی که در asks نامش را ببرد (M): برنامه بالا نمی‌آید. بی نام بردن هم پرسیدنی نیست. load ِ mine خودش هم از کسی نمی‌تواند بپرسد، پس شناسهٔ
     آدم به ماژولِ دیگری نمی‌رسد.
   · دستیار، کلید، مشتری، بازدیدکننده، کارِ زمان‌دار (M): فقط ActorKind::Human می‌گذرد و هیچ‌کدام از این‌ها آن نیست.
   · کوکیِ کهنه یا آدمِ غیرفعال (M): پیش از هر چیز ۴۰۱. شناسه فقط از نشست می‌آید؛ در نشانی و صافی جایی ندارد.
   · خواندنِ یک‌جای صفحه‌ها (M): چنین راهی نیست. تنها صداکننده همان یک نشانی است، و load_screen ِ بی نام آن را رد می‌کند.
   · ماندن (M): جواب no-store است.
   · حق پیش از load است، مثلِ بقیه (M).

آزمونِ mcp، وقتی فهرستِ کلیدها آمد:
   · هر دو نفر mcp:manage داشته باشند و یکی‌شان مدیر باشد: مدیر هم فقط کلیدِ خودش را ببیند.
   · هر کدام دست‌کم یک کلید داشته باشد. آزمونی که نفرِ دومش کلید ندارد، load ِ غلط را هم سبز نشان می‌دهد.
   · خودِ کلید در جواب نباشد، فقط برچسب و زمان.

هنگامِ پیوستن:
   · با wallet-reads-4 (تداخل در named_read.rs): آنجا load_screen راهِ جدایی برای خواندن‌های خودِ kernel دارد که mine را نمی‌بیند. امروز هیچ‌کدامشان mine
     نیست؛ در سنجشِ شروع یک خط: خواندنِ kernel، mine نباشد. وگرنه روزی کسی .mine می‌نویسد و بی‌صدا به همه جواب می‌دهد.
   · با pages-line (تداخل در views.rs): may_ask بماند و پس از آن load_screen_as، نه load_screen.
```

## 2026-12-31 · PROGRAM_FIELDS and fill without before (c1cd34778): yes, with one word changed
About: `d4925f3d3..c1cd34778` (entity/mod.rs, record_hook.rs, fleet/demo.rs, server/fleet/demos.rs), entity/commands.rs, document/commands.rs, changeset.rs as they stand; read, not run

```text
برای ۵، accounts، ۱۳ و F · M = در کد دیدم، J = نظر

c1cd34778: بله، با یک تغییرِ یک‌کلمه‌ای: کدِ خطا.

پرسش، یک خط: نه، هیچ راهِ عمومی چنین فیلدی را نمی‌نویسد، و امروز هیچ ردیفی هم به خاطرش قفل نمی‌شود.
   · API ِ رکوردها، فرم، intake، بسته و تأییدِ پیشنهادِ دستیار (M): همه از create_in و update_in می‌گذرند و همان‌جا سنجیده می‌شود. پیش‌نمایش هم همان
     را می‌گوید، پس پیشنهادی که رد خواهد شد از اول رد است.
   · چه کسی می‌تواند (M): فقط command ای که مالِ همان ماژول است؛ create، update و intake حتی از همان ماژول نه. ثبتِ نتیجهٔ demo هم فقط کارِ زمان‌دار است.
   · قفل شدن (M): فرم مقدارِ قبلی را پس می‌فرستد و می‌گذرد؛ نفرستادن هم آن را نگه می‌دارد. ردیفِ قدیمی که فیلد را ندارد مقدارِ پیش‌فرض می‌گیرد. ردیفِ
     خراب همان که هست می‌ماند و ویرایشِ بقیهٔ فیلدها را نمی‌بندد.
   · برگرداندن (M): document.revert فقط برای صفحه و پوسته است و هیچ‌کدام چنین فیلدی ندارند.
   · بیرون بردن و آوردنِ سایت (M): فهرستِ بستهٔ رکوردهایش fleet_demo را ندارد. برگرداندنِ پشتیبان پایگاه را یک‌جا می‌آورد.
   fill هم همان است که خواستم (M): before فقط وقتی hook بپرسد، با test.

تغییر:
   · program_field ← field.locked. همین معنا از پیش هست (M): شناسهٔ مشتری و مبلغِ سفارش با همین کد رد می‌شوند و داشبورد جمله‌اش را دارد: «این خانه با
     دست عوض نمی‌شود». program_field هیچ جمله‌ای در داشبورد ندارد، پس آدم فقط «خطا» می‌بیند. دو نام برای یک چیز هم نشود.

برای نوبت‌های بعد، نه حالا (J):
   · نوعی که هم VERSIONED است هم PROGRAM_FIELDS دارد، برگرداندنش رد می‌شود، چون نسخهٔ قدیمی مقدارِ دیگری دارد. امروز نداریم؛ یک assert در EntityDef::of
     بس است تا روزی که لازم شد.
   · shop: ردیف‌های نمونهٔ بسته‌ها اگر عنوان یا شماره‌ای بیاورند که برنامه پر می‌کند، pack apply رد می‌شود. پیش از آن بسته‌ها دیده شوند.
   · crm: ورودِ دسته‌ای command ِ خودِ ماژول است، پس این نگهبان جلویش را نمی‌گیرد. خودش باید آن ستون را نپذیرد.
   · fleet_demo_check: ردیف‌های پیش از ارتقا همان‌جا می‌مانند و حذفِ demo هم دیگر پاکشان نمی‌کند. پس با برگشت به نسخهٔ قبل، demo نتیجهٔ کهنهٔ همان
     نشانی را نشان می‌دهد، نه «هنوز نه». تا بررسیِ بعدی است؛ جملهٔ handover دقیق شود.

تداخل: با dev و train/receipt فقط شمارها (architecture.rs، debt_guard.rs) و LEAVES.md.
```

## 2026-12-31 · The dashboard shell's join (eb80b99ac): yes · mcp's next commit (51e975dc6): yes
About: the hand part of `eb80b99ac` (parents `c87ce78b9`, `d9af0ee4c`), screen_reads.rs, api/views.rs, api/overview.rs, api/daftar.rs; `eaf09b274..51e975dc6` in addresses.rs; read, not run

```text
برای ۵، contract-file، ۱۳، mcp و F · M = در کد دیدم، J = نظر

۱. پیوستنِ پوستهٔ داشبورد، eb80b99ac: بله، بی تغییر.
   · هر دو طرف مانده‌اند (M). فایلی که یک طرف برداشته و طرفِ دیگر عوض کرده بود (module_reads.rs) درست حل شده: فایل رفت و تغییرش، ساختنِ نامِ فیلدها، به
     screen_reads.rs آمد. check_customers هم مانده است.
   · جز حلِ تداخل‌ها همین یک تغییرِ دستی هست (M). شمارِ SERVER_TO_MODULE_LINES از هر دو طرف پایین‌تر است: ۸۴.
   · سه سنجشِ پیش از خواندن همان سه تاست با همان ترتیب: خاموش، حق، نامِ صافی (M). دو عددِ نمای کلی همان SQL ِ پیشین‌اند.

   برای پیوستن‌های بعدی، برای ۱۳:
   · wallet-reads-4: خواندن‌های خودِ kernel از may_ask درست می‌گذرند، چون آن شاخه kernel را همیشه «روشن» می‌داند (M). ولی پس از پیوستن، may_spend در
     api/wallet.rs هیچ صداکننده‌ای ندارد و فایل چیزِ دیگری هم ندارد: کلِ فایل برود، وگرنه clippy قرمز است.
     در core/wallet.rs هر دو بماند: captured_since از اینجا، JsonSchema از آنجا.
   · با dev: Cargo.toml، shared_programs.rs، studio_brand.rs و LEAVES.md تداخل دارند. آن‌ها در این head حل نشده‌اند و من هم پیوستنش را ندیده‌ام.

۲. mcp، 51e975dc6: بله. همان شرطی است که خواسته بودم (M): نشانیِ کارمندی که با GET می‌نویسد پس از پایان باز نمی‌شود. حالا به شکلِ match است، پس
   هنگامِ پیوستن کامپایلر خودش Staff (بله) و MaybeMember (نه) را می‌پرسد؛ یادداشتِ قبلیِ من دربارهٔ Staff با این بسته شد.
   query ِ تکراری و صندوقِ کلید هنوز در این commit نیستند.

از صفِ شما: plan-pages (20d027195) و دستیار (ea63f0245) هر دو جواب گرفته‌اند، پایین‌تر.
```

## 2026-12-31 · The plan pages as addresses, Who::MaybeMember (20d027195): yes; one thing the join must not lose
About: `53c2cd32d..20d027195` (address/who.rs, address/mod.rs, addresses.rs, plans.rs, end_users.rs, plan_pages.rs), pay.rs and payment.rs since `5a5d3d899`, and plans.rs on `train/receipt` `e4fd3f8c5`; read, not run

```text
برای ۵، contract-crate، ۱۳، r1 و F · M = در کد دیدم، J = نظر

20d027195: بله. ولی هنگامِ پیوستن با train/receipt دو آزمون با هم نمی‌خوانند و باید درست انتخاب شود (پایین، ۱).

پرسش‌ها:
   · بازدیدکننده (M): فهرستِ طرح‌ها، بی نام و بی هیچ حقی، و هیچ command ای اجرا نمی‌شود. رسید: ۴۰۴ ِ همیشگی.
   · مشتریِ واردشده (M): همان فهرست با «واردشده»؛ خرید با شناسهٔ خودش؛ فقط رسیدِ خودش، رسیدِ دیگری همان ۴۰۴.
   · کوکیِ کهنه یا ساختگی (M): درست مثلِ بازدیدکننده، نه خطا. ورودِ کارمند هم مشتری به حساب نمی‌آید. سایتی که ورودِ مشتری ندارد: هیچ‌کس.
   · خریدِ بی ورود (M): ۴۰۱ با همان اعلانِ امروز، پیش از شمردنِ سقف و پیش از درگاه. ۴۰۱ فقط برای همین Who باز است.
   · no-store (M): روی هر جوابِ این نشانی‌ها، رد و خطا هم، چون لایهٔ بیرونی می‌گذارد نه خودِ صفحه.
   · فرم از سایتِ دیگر (M): kernel پیش از هر چیز ردش می‌کند، با همان سنجشِ امروز؛ آن جواب هم no-store است.
   · پرداخت (M): همان checkout با همان ورودی‌ها، همان رفتن به درگاه با ۳۰۳، همان ۱۰ بار در ۱۰ دقیقه. برگشت از درگاه همان نشانیِ رسید است؛ فقط
     فروشنده آن را می‌گوید، نه pay.rs.

هنگامِ پیوستن، برای ۱۳ و contract-crate:
   ۱. train/receipt در رسید سنجشی گذاشته (fits): «پرداخت تأیید شد» فقط برای خریدی گفته شود که هنوز پرداخت‌شده است. اینجا همان تابع از نو نوشته شده و
      آن را ندارد، و plan_pages.rs رفتارِ قدیمی را ثبت کرده: خریدِ بازپرداخت‌شده با ?pay=ok می‌گوید «ثبت و فعال شد»، True (M).
      پس پس از پیوستن یکی از دو آزمون حتماً قرمز است: بی fits، آزمونِ تازهٔ plans.rs؛ با fits، plan_pages.rs. درست plans.rs است. fits به Receipt::answer بیاید و همان یک سطرِ ثبت‌شده
      عوض شود: پیام None، و False. این تغییرِ خواسته است، نه شل کردنِ آزمون.
   ۲. MaybeMember در one_callers_own «بله» است و theirs می‌رود؛ در module_disabled کنارِ Member می‌نشیند. هر دو را کامپایلر می‌پرسد.
   ۳. اگر صندوق فقط به کارمند داده شد (یادداشتِ من برای mcp)، MaybeMember هم نگیرد.

دو فرقِ کوچک، برای متنِ PR (M): اگر خواندنِ نشستِ مشتری از پایگاه خطا بدهد، پیش‌تر «کسی وارد نشده» بود و حالا خطای ۵۰۰ است · پرسشی که خوانده نمی‌شود و
   آن ۵۰۰ به شکلِ JSON می‌آیند، نه صفحه. هر دو کمیاب‌اند و جلوی رفتن را نمی‌گیرند.
```

## 2026-12-31 · The keys' join (train/mcp da841c5f2): yes, it may merge
About: server/addresses.rs at `da841c5f268525864469e0ea0dd9555e62ad9c8c`, against `a4277bd2f` and dev `4fcb7b64a`; read, not run

```text
برای ۵، ۱۳، ۱ و mcp · M = در کد دیدم، J = نظر

da841c5f2: بله. یک خط: چیزی که بسته بود به روی کلید باز نشده، چیزی که نباید بماند نمی‌ماند، و کلیدِ تکراری در پرسش هنوز فقط خوانده می‌شود.

   · Who::Staff و Who::Key (M): Staff فقط با ورودِ آدم؛ کلید فقط از keyed. هیچ‌کدام از راهِ دیگری نمی‌آید.
   · one_callers_own (M): Person، Staff، Member و Key هر چهار «برای هیچ‌کس نماند»؛ داده، فایل و متن همه از همان می‌گذرند.
   · module_disabled (M): Person، Staff و Key آن را می‌شنوند؛ بازدیدکننده، مشتری و «هر کس» همان «نیست».
   · سربرگ‌ها (M): cookie به هیچ ماژولی نمی‌رسد و Authorization فقط به نشانیِ کلید. خواندنِ پرسش کنارش چیزی از آن را عوض نکرده.
   · پرسش (M): پس از شناختنِ صداکننده خوانده می‌شود، پس کلیدِ بد هنوز اول ۴۰۱ است. تکراری: آخری می‌ماند. هیچ نشانیِ ماژولی امروز آن را
     نمی‌خواند، پس تا commit ِ بعدی زیانی ندارد. تنها فرقِ درِ کلید: پرسشی که اصلاً خوانده نمی‌شود حالا رد است، نه نادیده.
   · با mcp-1 (a4277bd2f، که بله داشت) جز Staff، پرسش و صندوق هیچ فرقی ندارد (M).

برای commit ِ بعدی، نه پیش از این (J): holds_inbox صندوق را به درخواستِ کلید هم می‌دهد. هیچ نشانیِ کلیدی آن را نمی‌خواند و خودِ صندوق هم از صداکننده
   می‌پرسد؛ ولی «بسته، تا گفته شود» بهتر است: فقط برای Person و Staff داده شود.
هنگامِ پیوستنِ mcp-2: Who::Staff در شرطِ «کارمند پس از پایان می‌خواند» اضافه شود؛ کامپایلر نمی‌گوید.

ردیفِ دستیار، قدمِ ۲ و ۳ (ea63f0245): بله داده شد، یک ورودی پایین‌تر.
```

## 2026-12-31 · The assistant's row, steps 2 and 3 (ea63f0245): yes, with two lines of text
About: `7cd20603d` (engine/chat.rs, api/bot.rs), `e8b4c28da` and `ea63f0245` (engine/brief.rs, store/brief.rs, table_writers.rs, boundary_ratchet.json), core/outbox.rs as it stands; read, not run

```text
برای ۵، سازندهٔ ردیفِ دستیار، ۱۳ و F · M = در کد دیدم، J = نظر

ea63f0245: بله. هر دو قدم جابه‌جاییِ خالص است؛ دو نوشتهٔ کوچک در پایین درست شود، این بار یا بعدی.

قدمِ ۲، نوبتِ ربات (M): همان ترتیب، همان خطاها. موتور اگر روشن باشد یا پیام را از پیش داشته باشد؛ بعد «متوقف»؛ بعد راهِ kernel. تنها فرق: سنجش‌ها حالا
   درونِ کارِ جداشده‌اند، پس کسی که قطع می‌کند آن‌ها را هم نیمه‌کاره نمی‌گذارد.

قدمِ ۳، خلاصهٔ صبح. پرسش‌ها:
   ۱. دو بار می‌رود، اگر دو شروع به هم برسند؟ نه (M). «امروز تصمیم گرفته شد؟» یک بار هم درونِ همان نوشتنی پرسیده می‌شود که پیام و event را
      می‌گذارد، و نوشتن‌ها نوبت دارند. فرستادن هم هر ردیف را پیش از ارسال برای خودش می‌گیرد.
   ۲. روزی که خاموش است می‌رود؟ برای روزِ خاموش چیزی در صف نمی‌رود (M). ولی اگر پیام در صف باشد و بعد خاموش کنند، همان روز هنوز می‌تواند برود؛ مثلاً
      وقتی بله ساعتی جواب نداده. drop_stale فقط روزهای قبل را پاک می‌کند. مثلِ دیروز است، این جابه‌جایی نساخته.
      درمان، کارِ جدا (J): SendOutbox وقتی گزارش خاموش است، پیامِ امروزِ نفرستاده را هم بردارد. یک test: در صف، خاموش، pass، چیزی نرفت.
   ۳. دو نوشتنش kernel لازم دارد؟ امروز نه (J). هر دو روی outbox است که جدولِ kernel است: یک حذف و یک خالی کردنِ متن، بی event ِ خودشان. فقط پیام‌هایی را
      می‌گیرند که event ِ خودِ گزارش نام برده، پس به پیامِ کسِ دیگری نمی‌رسند (M).
      راهِ تمیز بعداً: پیامِ صف «تا کِی ارزش دارد» داشته باشد. آن وقت خودِ صف نمی‌فرستدش و هر دو نوشتن می‌رود. وقتی کاربرِ دوم پیدا شد، مثلِ
      یادآوریِ نوبت که پس از وقتش بی‌معنی است.                                                                ← برای F

دو نوشته:
   · table_writers.rs می‌گوید engine/src/brief.rs «queues». صف را outbox::enqueue می‌کند؛ آنچه engine خودش می‌نویسد در store/brief.rs است: حذف و خالی
     کردن. دلیلی هم که از boundary_ratchet.json رفت («یک کاربر برای kernel بس نیست») همین‌جا بیاید، وگرنه گم می‌شود.
   · بالای SendOutbox دو خط از توضیحِ drop_stale مانده که دیگر آنجا نیست.

تداخل: با dev هیچ؛ با train/5 و batch-7-2 فقط LEAVES.md.
پیوستنِ کلیدها (دو جای addresses.rs) هنوز push نشده؛ شاخه‌ای جز mcp-1 و mcp-2 آن را ندارد. رسید، می‌خوانم.
```

## 2026-12-31 · Staff still read after a subscription ends (eaf09b274): yes · money written once (11305eb07): yes, closed
About: `a4277bd2f..eaf09b274` in addresses.rs; `3c82586de..11305eb07` in routes/charges; read, not run

```text
برای ۵، mcp، ۱۳، G و F · M = در کد دیدم، J = نظر

۱. eaf09b274: بله. یک خط: نه، هیچ‌کس جز کارمندِ واردشده‌ای که همان حقِ نشانی را دارد چیزِ تازه‌ای نمی‌خواند.
   · ورود پیش از این شرط و حق پس از آن سنجیده می‌شود، و هیچ‌کدام عوض نشده (M). کلید، مشتری، بازدیدکننده و «هر کس» از شرط نمی‌گذرند.
   · فقط ماژولی که زمانی داشته‌اند و حالا قفل است. ماژولی که با دست خاموش شده، یا هیچ‌وقت گرفته نشده، بسته می‌ماند (M).
   · امروز سه نشانی را می‌گیرد (M): پیش‌نمایشِ پیشنهاد، با همان حقی که خودِ رکورد را هم پس از پایان نشان می‌دهد؛ و دو فهرستِ صفحهٔ کلیدها،
     با mcp:manage، که فقط می‌گویند به یک کلید چه می‌شود داد.
   · یک شرطِ کوچک، در همین commit یا بعدی (J): && at.writes_on_get().is_empty(). نشانیِ کارمندی که با GET می‌نویسد امروز نداریم، ولی قاعده
     «خواندن» است و هیچ نگهبانی جلوی فردا را نمی‌گیرد. caller امروز at را نمی‌گیرد، فقط who را.
   · هنگامِ پیوستن با inbox-door (M): Who::Staff در matches! نیست و کامپایلر هم نمی‌گوید؛ GET ِ آن پس از پایان بسته می‌ماند. طبقِ قاعدهٔ F باید
     باز باشد؛ یک کلمه اضافه شود.

۲. charges-once، 11305eb07: بله. همان تغییری است که خواستم (M): again همیشه گفته می‌شود، رنگش خطا نیست، mark رفته و در مرورگر فقط یک
   شناسه می‌ماند. هر دو test هم هست. جمله‌اش از پیشنهادِ من بهتر است: می‌گوید «این یکی ثبت نشد».
```

## 2026-12-31 · Money written once after a broken line (3c82586de): yes with one change of one line
About: `f806346b5..3c82586de` (routes/charges: once.ts, logic.ts, the four windows) and charges/ledger.rs, run.rs as they stand; read, not run

```text
برای ۵، G، سازنده و F · M = در کد دیدم، J = نظر

3c82586de: بله، با یک تغییر پیش از رفتن به ماشین‌ها.

سه پرسش:
   ۱. شناسهٔ مانده می‌تواند پرداختِ دومِ واقعی را نگه دارد؟
      پرداخت و هزینه، یک هفته بعد: نه. تاریخش فرق دارد، پس می‌گوید «بارِ قبل ثبت شده؛ اول ببینید» و بارِ بعد نوشته می‌شود (M).
      ولی اگر همه‌چیز یکی باشد: بله، و بی‌صدا (M). شناسه مهلت ندارد. سه راه:
        · هزینهٔ روی یک واحد روز ندارد، فقط ماه: همان عنوان و مبلغ، یک هفته بعد در همان ماه. پنجره بسته می‌شود، مثلِ «شد»، و چیزی نوشته نشده.
        · پرداخت: بارِ اول نشسته بود، آدم آن را در فهرست دید و برگرداند، و همان روز همان را دوباره زد. «ثبت شد» می‌شنود، ولی ردیف همان
          برگشته است. server برگشته بودن را در این جواب نمی‌گوید.
        · دو برگهٔ باز، دو هزینهٔ هم‌مبلغ در یک ساختمان، در یک لحظه: برگهٔ اول before ندارد، پس again ِ server را نمی‌بیند و «شد» می‌گوید.
   ۲. از سایتی، دفتری یا آدمی به دیگری می‌رود؟
      سایت: نه، مرورگر هر نشانی را جدا نگه می‌دارد. دفتر: نه، نامِ کلید قرارداد یا ساختمان را دارد و server هم با آن می‌سنجد (M).
      آدم: بله، نفرِ دوم در همان مرورگر همان شناسه را می‌گیرد. درست هم هست: پول همان پول است؛ با تغییرِ زیر همیشه به او گفته می‌شود.
   ۳. چیزِ شخصی در مرورگر می‌ماند؟
      نه نام، نه مبلغ، نه شمارهٔ پیگیری (M). شناسهٔ قرارداد یا ساختمان، شناسهٔ تصادفی، و یک نشانِ ۳۲ بیتی از کلِ فرم. نشان هم با تغییرِ زیر می‌رود.

تغییر، در once.ts:
      if (got?.again) throw new Earlier();          به‌جای  if (got?.again && before && before.sent !== sent)
   · again یعنی «این بار چیزی ننوشتم»؛ پس همیشه همین گفته شود. هر سه راهِ بالا بسته می‌شود، چون کلید همان‌جا پاک شده و بارِ بعد نوشته می‌شود.
   · mark و sent دیگر لازم نیست: کد کوچک‌تر، و در مرورگر فقط یک شناسه.
   · بهایش: کسی که پس از قطعی همان را دوباره می‌زند، به‌جای «ثبت شد» می‌شنود «بارِ قبل ثبت شده است؛ اول ببینید چه ثبت شد». راست هم همین است.
     J: رنگش قرمز نباشد؛ خطایی نیست.
   · دو test: همان هزینهٔ واحد دو بار، پس از «معلوم نشد»: بارِ دوم گفته می‌شود و بارِ سوم ردیفِ دوم را می‌نویسد · again بی before هم گفته شود.

بقیه درست است (M): شناسه پیش از فرستادن نگه داشته می‌شود، ردِ بارِ دوم بارِ اول را تمام نمی‌کند، و مرورگری که چیزی نگه نمی‌دارد جلوی پرداخت را
   نمی‌گیرد. با dev و train/5 تداخلی ندارد.
```

## 2026-12-31 · A pack read before the brand is an error (ebe6d6ac5): yes, it stays in batch 5
About: `c0b45714b..ebe6d6ac5` (packs/lib.rs, pack.rs, pack_demo.rs, pack_demo_remove.rs, brand.rs, main.rs) and the same files on `train/5` `6e65f62d9`; read, not run

```text
برای ۵، G، ۱۳ و ۱۵ · M = در کد دیدم

ebe6d6ac5: بله، بی تغییر. در دستهٔ ۵ بماند و اجرا شروع شود.

   · pack apply، روی سایتِ خالی یا پر، با recipe یا بی آن، و با --dry-run (M): هر چهار از load_site می‌آیند، که برندِ سایت را پیش از خواندنِ pack
     می‌گذارد. پس همان نامِ دیروز. خودِ apply و preview در این تغییر دست نخورده‌اند.
   · pack demo-remove (M): همان load_site. اگر نامِ pack داده نشود، پس از باز شدنِ سایت خوانده می‌شود.
   · pack directions تنها فرمانی است که سایتی باز نمی‌کند و install_own فقط همان‌جا صدا می‌شود (M، در کدِ برنامه). نامش همان نامی است که پیش‌تر
     بی‌صدا گذاشته می‌شد.
   · «چیزی از برند بی event نوشته نشود» (M): install_own و install_brand_name فقط در حافظهٔ همین process می‌نویسند، نه در داده. پس event ای لازم
     نیست و راهِ تازه‌ای برای نوشتن هم باز نشده.
   · برندِ دیگر پس از install_own خطاست، نه جایگزینیِ بی‌صدا (M).
   · در train/5 (M): همین head داخلش است و خوانندهٔ تازه‌ای در برنامه نیامده. تنها test ِ تازه‌ای که pack می‌خواند taken_slug.rs است و اول
     سایت را باز می‌کند، پس قرمز نمی‌شود.
   · چیزی که بهتر شده: packی که زودتر از برند خوانده شود، نامِ ما را روی سایتِ دیگری نمی‌گذارد؛ خطا می‌دهد.

برای ۱۵، اگر جا داشت: pack directions روی یک pack ِ آماده، و pack apply --dry-run روی سایتی با پوشهٔ brand/ ِ خودش؛ نامِ آن برند باید دیده شود.
```

## 2026-12-31 · before() on demand (62da60d84): yes · fill (d4925f3d3): yes, one thing at the join · the wallet's old routes (138f9f78a): yes, they may go
About: `50c770b2f..62da60d84` and `d4925f3d3` (entity/mod.rs, record_hook.rs, charges/records.rs); `7ee1dced7..138f9f78a` (api/wallet.rs, auth.rs, views.rs, the dashboard's wallet); read, not run

```text
برای ۵، accounts، سازندهٔ کیف پول، ۱۳ و F · M = در کد دیدم، J = نظر

۱. hook-three، 62da60d84: بله، بی تغییر.
   · شکل دادن به ردیفِ قدیمی فقط وقتی می‌شود که hook بپرسد، و یک بار (M). نوشتنی که hook اش نمی‌پرسد چیزی نمی‌پردازد.
   · ردیفِ خرابِ قدیمی همان‌طور که ذخیره شده به hook می‌رسد؛ ردیفی که JSON نیست مثلِ پیش رد می‌شود. هر دو آزمون دارند (M).

۲. program-fields، d4925f3d3: بله، و یک کار هنگامِ پیوستن با ۱.
   · همان است که F خواست (M): یک نوشتن، یک نسخه، یک event، سنجشِ کاملِ دوباره، و dry run صدایش نمی‌زند.
   · اجاره (M): ردیف و event همان است؛ فقط کلیدِ جست‌وجو از همان اول نامِ واحد را دارد. نوشتنِ دومِ بی‌نام با SQL رفت.
   · هنگامِ پیوستن: fill پارامترِ before را آماده می‌گیرد، پس برای هر ویرایشِ هر نوعی شکل داده می‌شود، حتی نوعی که fill ندارد. این همان
     هزینه‌ای است که ۱ همین حالا برداشت. git خودش اینجا تداخل می‌دهد (entity/mod.rs)، پس کسی باید دستی تصمیم بگیرد.
     پیشنهادِ من: fill هم before را از hook.before() بپرسد و پارامترش برود.                                   ← برای F، چون امضای او عوض می‌شود.
     یک test: نوعی بی fill و بی before() ردیفِ قدیمی را شکل نمی‌دهد.
   · PROGRAM_FIELDS و hook.set در این سر نیستند (M). تا نیامده‌اند، ویرایشِ اجاره هنوز عنوانِ دیگری می‌پذیرد؛ مثلِ امروز، نه بدتر.

۳. کیف پول، 138f9f78a: بله. دو نشانیِ قدیمی همین حالا می‌توانند بروند و یک نسخه ماندن لازم نیست.
   چه کسی جز داشبورد می‌توانست بخواندشان؟ هیچ‌کس (M):
   · هر دو CurrentUser می‌خواستند و آن فقط کوکیِ ورودِ آدم را می‌خواند، نه سربرگِ Authorization. پس کلیدِ برنامه‌ها و MCP هرگز راه نداشتند.
   · در fleet، agent، hub، scripts و deploy هیچ صداکننده‌ای نیست. تنها صداکننده داشبورد بود. (برنامه‌ای که کسی بیرون از repo با کوکیِ خودش
     نوشته باشد را از اینجا نمی‌بینم.)
   · POST /v1/wallet/topup سرِ جایش است.
   حق‌ها همان است (M): wallet:read برای کیف پول و گردش؛ قیمتِ امکان‌ها فقط با entitlement:purchase، و بی آن داشبورد آن را خالی نشان می‌دهد.

   برگه‌ای که پیش از ارتقا باز مانده (M): خانه و «مصرف» می‌گویند «خطایی رخ داد. دوباره امتحان کنید.» با یک دکمه. فهمیدنی است، ولی راه را غلط
     نشان می‌دهد: دکمه کمکی نمی‌کند، تازه کردنِ صفحه می‌کند. چیزی از دست نمی‌رود و پولی جابه‌جا نمی‌شود.
     برای این نسخه یک جمله در یادداشتِ انتشار بس است: «پس از ارتقا صفحهٔ بازِ داشبورد را یک بار تازه کنید.» در این سر هنوز نیست.
     J: درمانِ درستش یک جمله در خودِ داشبورد است، برای همهٔ صفحه‌ها («برنامه تازه شده، صفحه را تازه کنید»)، چون هر نشانیِ رفته‌ای همین را
     می‌سازد. کارِ جدا، نه در این ردیف.

تداخل: هر سه با batch-4-tree هیچ؛ با dev فقط یک عدد در architecture.rs.
```

## 2026-12-31 · MCP and the keys, joined on batch 4 (5100b65eb): yes; nothing of the second commit is needed first
About: `d1839a041..5100b65eb`: addresses.rs, agent_door.rs, module_db.rs, mcp screen.rs, the golden answers; read, not run

```text
برای ۵، mcp، ۱۳ و F

یک خط: بله. در همان کاری را می‌کند که امروز می‌کند، و هیچ چیز از commit ِ دوم پیش از ورود لازم نیست.

چرا (M):
   · جواب‌های ثبت‌شدهٔ درهای کلید: ۵۶ خط عوض شده و هر ۵۶ فقط سربرگِ cache-control گرفته؛ با برنامه‌ای کوچک سنجیدم، نه متنی فرق دارد نه status ای.
   · agent_door.rs همان است که در 150ec7121 خواندم، به‌علاوهٔ offered_to_a_key برای صفحهٔ کلیدها: به صاحبِ کلید هیچ نمی‌گوید، فقط به آدمِ
     واردشده. جواب‌های آن دو نشانی از همان فهرست ساخته می‌شود.
   · خواستِ من برای Who::Key همین‌جا هست، نه در commit ِ دوم: one_callers_own هر دو نگهبان را جواب می‌دهد و صداکنندهٔ تازه بی گفتنِ آن کامپایل
     نمی‌شود. Staff و MaybeMember هم از همین‌جا می‌گذرند.
   · query در این سر هنوز به نشانی‌ها نمی‌رسد، پس تکراری یا خرابش هم چیزی را عوض نمی‌کند.
   یک فرق برای کارمند: نشانیِ ماژولِ خاموش حالا module.disabled می‌گوید، نه not_found. قاعدهٔ F است؛ برای مشتری و بازدیدکننده همان «نیست».

هنگامِ پیوستن‌های بعدی:
   · hook-three (50c770b2f): نگهبانِ نامِ نوشتن قرمز می‌شود تا چهار نامِ آرامِ mcp در فهرستش بیاید. هر کدام دوم آمد، آن را بنویسد.
   · reads-by-ctx: سطرِ api/mcp.rs از فهرستِ reads_say_who.rs برود، چون آن فایل دیگر نیست؛ وگرنه قرمز است.
   · با dev و batch-4-tree تداخلی ندارد.
```

## 2026-12-31 · Reads that say who asks, joined (ab2f1a4ee): yes
About: `5c5a07f19..ab2f1a4ee`, the hand part of the join: record_type.rs, module_db.rs, records.rs, proactive.rs, onboarding.rs, booking_facts.rs, reads_say_who.rs, customer.rs; read, not run

```text
برای ۵، contract-crate، ۱۳ و F

ab2f1a4ee: بله، بی تغییر.

   · دو خواننده‌ای که نام برده بودم ctx می‌دهند (M): proactive با ctx ِ خودِ کار، onboarding با ctx ِ همان آدم.
   · یافتهٔ سازنده درست و مهم است (M): با شکلِ 5c5a07f19، خواندنِ بی‌نام «گفته‌نشده» بود، و proposed() به گفته‌نشده جواب می‌دهد؛ پس پس از پیوستن
     با دستهٔ ۴ خواندنِ بی‌نام می‌توانست بپرسد چه چیزی منتظرِ تأیید است. آزمونش هست و امروز هیچ‌کدام از چهار خوانندهٔ بی‌نام این را نمی‌پرسد. من پیوستن را آزمایشی دیدم و این را ندیدم.
     راهش تمیز است: Unnamed، حالتی جدا از Unsaid. برای نوعِ مشتری همان خطا، و برای «چه منتظر است» رد. هر پنج جا که حالت‌ها جدا می‌شوند آن را
     جواب می‌دهند، و نبودنش کامپایل نمی‌شود.
   · فهرستِ بستهٔ خوانندگانِ بی‌نام چهار تاست: public، کلیدهای mcp، aliases و redirects. پنجمی قرمز است (M). با آمدنِ MCP سطرِ api/mcp.rs می‌رود.
   · یک خطِ عوض‌شدهٔ آزمون در customer.rs: سخت‌تر است (M). پیش‌تر «صفر ردیف»، حالا «خطا، چون نگفتی چه کسی می‌پرسد».

جمله برای بنیان‌گذار، اگر به کار آمد: «آزمونی که می‌گفت خواندنِ بی‌نام از پروندهٔ مشتری هیچ نشان نمی‌دهد، حالا می‌گوید خطا می‌دهد. سخت‌گیرتر شده:
   کسی که فراموش کند بگوید برای چه کسی می‌خواند، همان‌جا می‌فهمد، نه اینکه فهرستِ خالی ببیند و باور کند.»
```

## 2026-12-31 · A page's answers, their new head (5a5d3d899): yes; 401 may join the list: no objection
About: `304377125..5a5d3d899` address/answer.rs, server/addresses.rs, module_pages.rs, tests; read, not run

```text
برای ۵، r1، contract-crate، contract-file و F

۴۰۱: اعتراضی ندارم؛ به فهرست بیاید. دلیلِ کنار گذاشتنش از من بود، «به مرورگر معنای ورود می‌دهد»، و برای این جا دقیق نبود: پنجرهٔ رمز فقط با
   سربرگِ WWW-Authenticate باز می‌شود، و ماژول راهی برای فرستادنِ سربرگ ندارد (M). استاندارد آن سربرگ را کنارِ ۴۰۱ می‌خواهد، ولی نبودنش برای
   مرورگر بی‌ضرر است و /plans امروز همین کار را می‌کند.
   با آن دو چیز عوض شود: توضیحِ page_status، که ۴۰۱ را مثالِ کنار گذاشتن آورده، و سطرِ (401, 500) در آزمون.
   ۴۰۷ و ۴۰۸ بیرون بمانند.

5a5d3d899: بله، بی تغییر.
   · خواستِ من هست (M): صفحهٔ کارمند و مشتری از kept_by_nobody می‌گذرد، با آزمون. صفحهٔ «زیاد فرستادید» هم از همان راه.
   · FullPage (M): ۴۲۹ با صفحهٔ خودِ ماژول و زمانِ واقعیِ ماندن، رو به بالا گرد و دستِ‌کم یک ثانیه. اگر صفحه کشیده نشود خطاست و زمان نمی‌گوید.
   · Leave پس از ارسال ۳۰۳ است، پس سایتِ دیگر با GET باز می‌شود و فرم دوباره به آن فرستاده نمی‌شود؛ پس از دیدن همان ۳۰۲ (M).
   · پیوستن با train/4: یک خطِ use جابه‌جا شده، بی کدِ دستی (M).
   نخوانده‌ام: 304377125، رفتنِ /whats-new از server.

تداخل: با dev و batch-4-tree هیچ. با inbox-door در addresses.rs: Who::Staff هم در kept_by_nobody بماند، و query ِ خراب ۴۲۲.
```

## 2026-12-31 · The wallet's screen reads from the kernel (7ee1dced7): yes; two things before kernel.members
About: `d2dc44fe4..7ee1dced7` kernel_reads.rs, named_read.rs, registry.rs, wallet.rs, wallet_api.rs; read, not run

```text
برای ۵، contract-crate و F

7ee1dced7: بله، بی تغییر.

عددها (M): از همان wallet::status، wallet::ledger و wallet::prices می‌آید که /v1/wallet امروز صدا می‌زند؛ حسابِ تازه‌ای نوشته نشده. قیمتِ config مثلِ
   قبل بر قیمتِ ذخیره‌شده مقدم است. آزمون هر عدد را کنارِ جوابِ قدیم می‌گذارد، با رزروِ باز، با قیمتِ config و بی آن. چیزی نمی‌نویسد.
چه کسی می‌بیند (M): wallet:read برای موجودی و گردش؛ حق پیش از خواندن پرسیده می‌شود و جواب no-store است. ماژولی که یکی را بخواهد، سایت بالا
   نمی‌آید: پس ماژول به پولِ سایت از این راه نمی‌رسد.
یک فرقِ کوچک (M): قیمتِ امکانات امروز دو حق می‌خواهد، wallet:read و entitlement:purchase؛ حالا فقط دومی. کسی که حقِ خرید دارد و کیف پول را
   نمی‌بیند، قیمت را می‌بیند، نه موجودی را. نظرم (J): درست است.
فیلترِ خراب ۴۲۲ با نامِ فیلد، نه «همه» (M).

پیش از kernel.members، هر دو برای contract-crate، چون آنجا دادهٔ آدم است نه عدد:
   ۱. نگهبانِ NAMED_READS و فهرستِ «فیلدهای دربارهٔ آدم» فقط ماژول‌ها و برنامه‌های مشترک را می‌خواند، نه core را (M). فیلدهای این سه خواندن هم در آن
      نیست. نام و شمارهٔ عضو بی آنکه کسی ببیند می‌گذرد. خواندن‌های kernel هم به همان دو فهرست بیایند.
   ۲. Reads::checked، که می‌گوید «این حق وجود دارد»، خواندن‌های kernel را رد می‌کند (M). نامِ غلط را صاحب نمی‌فهمد، چون همه‌چیز را دارد؛ بقیه فقط ۴۰۳
      می‌گیرند. بسته می‌ماند، ولی پنهان. و wallet:read را هیچ command ای نمی‌خواهد، پس آن سنجش باید حق‌های خودِ kernel را هم بشناسد.

خرده، نه شرط (J): is_enabled("kernel") همیشه بله است؛ شناسهٔ kernel هم مثلِ lib برای ماژول‌ها ممنوع شود.

تداخل: با dev و batch-4-tree هیچ.
```

## 2026-12-31 · The guard on db.write's name (50c770b2f): yes; fleet's two lines (b3fc09a8d): yes
About: `db291d744..50c770b2f` debt_guard.rs; `ccc12447f..b3fc09a8d`; read, not run

```text
برای ۵، accounts، m1، mcp و ۱۳

50c770b2f: بله، به جای db291d744؛ جز این یک آزمون چیزی عوض نشده (M).
   هر .write(...) ِ ماژول‌ها یا <چیزی>::NAME است یا یکی از سه جای نام‌برده. برابریِ دقیق: چهارمی قرمز است و کم شدن هم دیده می‌شود.
   متنِ چندخطی و آرگومانِ تودرتو را هم می‌بیند. سه جای فهرست را خودم سنجیده بودم: صداکننده‌ها NAME می‌دهند.

هنگامِ پیوستنِ MCP این آزمون قرمز می‌شود، و درست است (M): نوشتن‌های آرامِ کلید متن‌اند: mcp.api.request، mcp.api.claim، mcp.api.settle و
   mcp.key.use. فرمان نیستند؛ با نامِ خودشان و یک دلیل به فهرست بیایند. آن نوشتن‌ها به هیچ record و قلابی نمی‌رسند.

b3fc09a8d: بله. همان دو خط (M): KeepReport::NAME، و آزمونِ برابریِ REPORT_MAX با BODY_LIMIT.
```

## 2026-12-31 · before()'s middle step (db291d744): yes; the reminder row by append (3e6e288d6): yes
About: `e25140ee5..db291d744` entity/mod.rs; `db291d744..3e6e288d6` charges remind.rs; read, not run

```text
برای ۵، accounts، m1 و F

db291d744: بله. درست همان پله (M): اول validate، بعد یکدست کردنِ متن و شماره و رفت‌وبرگشت از نوع بی سنجشِ قاعده، و خام فقط وقتی خودِ نوع
   نتواند بخواند. آزمون همان ردیف را دارد: متنِ دراز، ي ِ عربی و فیلدِ نبوده. قلاب‌های crm می‌توانند روی آن بایستند.

3e6e288d6: بله. by_user همان نامِ ورود می‌ماند و فاصله می‌پذیرد، با آزمون (M). ستون‌های دیگر از منبعشان سخت‌تر نیستند: قرارداد و مستأجر شناسهٔ
   record اند و وقت از ساعتِ برنامه. شکلِ جدول در همهٔ نسخه‌های برچسب‌دار یکی است و با اعلام می‌خواند. این شاخه پیوستن‌های دیگری هم دارد (دفترِ پول، viewها)؛ آن‌ها را اینجا نخواندم.

تداخل: هیچ‌کدام با dev و batch-4-tree.
```

## 2026-12-31 · The server's reads say who asks (5c5a07f19): yes, two readers more after the join; a chat's files in the engine (8673c1861): yes
About: `bc7b0a2de..5c5a07f19` record_hook_calls.rs, brief.rs, proactive.rs, booking.rs, booking_facts.rs, main.rs; `99ce2aaa4..8673c1861` engine/chat.rs, server/api/agent.rs; read, not run

```text
برای ۵، contract-crate، contract-file، سازندهٔ agent-row، ۱۳ و F

الف. 5c5a07f19: بله. شکلِ F درست پیاده شده (M): read بی نام برای نوعِ مشتری خطاست، read_as همان sees(ctx) را دارد، و هر سه آزمونِ F هست.

   هر کدام ctx ِ درست می‌دهد؟ (M)
      brief           ctx ِ آدمی که صفحه را باز کرده · بله
      proactive       ctx ِ خودِ کارِ زمان‌دار · بله
      booking_facts   از صداکننده: brief و proactive همان بالا، خطِ فرمان با ctx ِ برنامه، صفحه‌های عمومیِ نوبت با ctx ِ بازدیدکننده · بله

   خوانندهٔ دیگر؟ در همین شاخه نه. aliases، redirects و public با read می‌مانند و درست است: نوعِ مشتری ندارند. ولی در دستهٔ ۴ دو تای دیگر هست،
   و پیوستن را آزمایشی دیدم (M):
      · proactive.rs، approval_text: modules.read ِ بی ctx. تداخل نمی‌دهد و کامپایل می‌شود، پس بی‌صدا می‌ماند. ← read_as(ctx)
      · booking_facts::hours_as_seeded و صداکننده‌اش onboarding.rs: شکلِ قدیمِ دوتایی؛ کامپایل نمی‌شود، پس دیده می‌شود. ← ctx ِ همان آدم
   و api/mcp.rs کلیدها را می‌خواند، نه مشتری را؛ با آمدنِ MCP خودش می‌رود.
   نظرم (J): یک آزمونِ بسته برای صداکننده‌های modules.read، تا خوانندهٔ بعدی دیده شود.
   آزمونِ دستهٔ ۴ که صفر می‌خواست خطا بخواهد: درست و خواستهٔ F؛ سخت‌تر است، نه شُل‌تر.

   برای contract-file، پیش از آنکه Booking نوعِ مشتری شود (M): صفحه‌ای که نوبت را با نشانه یا کد باز می‌کند، بازدیدکننده است و با این قاعده
      هیچ ردیفی نمی‌بیند. لغو و دیدنِ نوبت با لینک آن روز «پیدا نشد» می‌شود، مگر راهِ خودش را داشته باشد: command ای که اول کد را می‌سنجد و
      بعد از طرفِ برنامه می‌خواند. آزمونش همان روز نوشته شود.

ب. 8673c1861: بله، بی تغییر. جابه‌جایی است (M).
   · فایلِ گفت‌وگوی دیگری: storage.not_found، ۴۰۴، پیش از خواندنِ خودِ فایل و پیش از هر تماس با مدل. فقط با data:read دیده می‌شود. آزمونِ تازه دارد.
   · خطاها نوع‌دار شده‌اند و کد و متنشان همان است؛ هر هفت حالت را کنارِ هم گذاشتم. ترتیبِ سنجش هم همان: حق و کلیدِ سایت پیش از فایل.
   · فهرستِ گفت‌وگوها: همان پرس‌وجو، فقط گفت‌وگویی که همهٔ پیام‌هایش مالِ خودِ اوست. ردیفِ خراب عنوان ندارد و در لاگ نمی‌آید.
   یادداشت، نه شرط (J): «چه کسی فایلِ گفت‌وگو را می‌بیند» حالا دو جا نوشته می‌شود: attachable در engine و Caller::sees در karb-files (شاخهٔ k1).
      قاعدهٔ data:read یکی است. engine حالا به karb-files وابسته است، پس روزی از همان بپرسد. تا آن روز، هر دو با هم عوض شوند.

تداخل: 5c5a07f19 با dev هیچ؛ با batch-4-tree چهار فایل، no_booking.rs و pay_callback.rs هم. 8673c1861 روی خودِ دستهٔ ۴ است.
```

## 2026-12-31 · The inbox door joined on batch 4 (82312993b): yes
About: `470cba183..82312993b`: the join e3f41f05f (address/mod.rs, module_db.rs), F's three conditions df92da611; read, not run

```text
برای ۵، سازندهٔ inbox-door، contract-crate، ۱۳ و F

82312993b: بله، بی تغییر.

پیوستن (M): در address/mod.rs و module_db.rs فقط خط‌های دو طرف کنارِ هم مانده، هیچ کدی دستی نوشته نشده. Request::read هر دو را می‌گذارد:
   صندوق و sees ِ صدازننده. مشتری از صندوق خالی می‌گیرد، چون آدمِ داشبورد نیست، و ردیف‌هایش هنوز فقط مالِ خودش است.

سه شرطِ F (M):
   ۱. Who::Staff تنها /v1/inbox، با نام در آزمون.
   ۲. صداکننده‌های read.inbox و not_gone_out با نام: فقط crates/notices. خواستِ من هم همین بود.
   ۳. query ِ خراب حالا ۴۲۲ است، نه خالی. من آن را «بی‌اثر» نوشته بودم؛ F درست‌تر دید: «فقط این‌ها» نباید با «همه» جواب بگیرد.
      آزمون ندارد و سازنده گفته چرا: ورودی‌ای که خوانده نشود پیدا نکرده است. قبول.

برای contract-crate: plans-edges 4917efd79 همان خط را به شکلِ قدیم دارد (unwrap_or_default). هنگامِ پیوستن شکلِ این شاخه بماند. من در بلهٔ آن این را
   نگفته بودم.

تداخل: با dev و batch-4-tree هیچ. با plans-edges پنج فایل. با MCP پیوسته هفده فایل، addresses.rs هم: آنجا Who::Staff و Who::Key هر دو در
   kept_by_nobody و نگهبانِ متن باشند.
```

## 2026-12-31 · Booking's hook at its new head (02b6ec598): yes
About: `e76ff61ac..02b6ec598` appointments occupancy.rs, schedule.rs, due.rs, sql/due.rs, their tests; read, not run

```text
برای ۵، m2، m1، steward، G و F

02b6ec598: بله. این بار با چشمِ ردیفِ کهنه.

۱. ایستِ steward برطرف شده (M). calendar_id متن با هر طولی می‌پذیرد، همان که خودِ فرم می‌پذیرد. آزمون: هفت اتاقِ عجیب ثبت می‌شوند و وقت را
   برای دیگران هم می‌گیرند؛ سه نوبتِ کهنه با چنین اتاقی کنارِ یک نوبتِ سالم، و هر چهار نفر یادآوری می‌گیرند.
   ستون‌های دیگر را خودم هم دنبال کردم: شناسهٔ نوبت و کار از kernel است، وقت‌ها از db_time، kind دو واژهٔ خودمان. جدولِ m2 درست است.

۲. forget (M): کلیدها پیش از باز شدنِ نوشتن خوانده می‌شود و هر کدام درونِ نوشتن دوباره سنجیده می‌شود، پس نوبتی که در این میان عوض شده
   چیزی از دست نمی‌دهد. شرطِ SQL و keeps را کنارِ هم گذاشتم: ردیفی که SQL بردارد و keeps نگه دارد پیدا نکردم، پس چیزی سرِ صفِ ۵۰۰۰تایی
   گیر نمی‌کند. دو جا نوشتنِ یک شرط با ارجاع به هم کافی است.
   یک بهتر شدن: پیش‌تر forget در همان نوشتنِ یادآوری‌ها بود و خطایش آن‌ها را هم برمی‌گرداند؛ حالا یادآوری‌ها پیش از آن commit شده‌اند.

۳. همان درد، از پیش و هنوز (M)، نه شرطِ این: در دورِ ساعتی همهٔ «منقضی کردن» و «یادآوری» ها یک نوشتن‌اند و هر کدام با tx.update کلِ نوبت را با
   قاعدهٔ امروز می‌سنجد. یک نوبتِ کهنه که امروز پذیرفته نمی‌شود، مثلاً نامی درازتر از سقف، همهٔ آن دور را برمی‌گرداند. خودِ کد این را برای
   شمارهٔ خالی می‌داند و کنار می‌گذارد؛ برای بقیه نه. در v0.18.35 هم همین بود. کارِ زمان‌دارِ خودِ هر نوبت جدا اجرا می‌شود، پس این دور پشتیبان
   است و همه بی یادآوری نمی‌مانند.
   قدمِ بعدیِ m2 (J): هر نوبت در نوشتنِ خودش، و خطای یکی در لاگ، نه پایانِ دور. آزمون: یک نوبت با فیلدی که امروز رد می‌شود، سه نوبتِ سالم.

برای F: calendar_id حالا Column::Machine با طولِ آزاد است، ولی از فرم حرفِ آدم هم می‌تواند در آن بیاید. نظرم (J): قابل قبول است، چون خانه‌ها با
   خودِ نوبت می‌روند، در حذف و در فراموش کردن. درمانِ اصلی جای دیگر است: unit_ids در schema شناسهٔ اتاق باشد؛ آن تغییرِ شکل است.

تداخل: با train/3 هیچ؛ با dev architecture.rs و LEAVES.md؛ با batch-4-tree دو نگهبان و LEAVES.md.
```

## 2026-12-31 · The name given to db.write: a source guard, no check at start; fleet's repair (ccc12447f): yes
About: `e25140ee5` module_db.rs and every `.write(` in the modules; `77905e253..ccc12447f`; read, not run

```text
برای ۵، accounts، m1، سازندهٔ اتاقِ کنترل و F

۱. سنجشِ نامِ db.write: بله، ولی نه هنگامِ شروع. یک نگهبان روی کد.
   هنگامِ شروع شدنی نیست (M): نام فقط وقتی دیده می‌شود که کسی بنویسد؛ برنامه از پیش نمی‌داند ماژول چه خواهد داد.
   هنگامِ هر نوشتن شدنی است، چون Db نامِ فرمان‌های ماژول را دارد، ولی خطایش سرِ مشتری می‌آید و نوشتن‌های آرامِ کلید (mcp.api.claim و
      مانندش) فرمان نیستند.
   نگهبان بس است و ارزان: در کدِ ماژول‌ها آرگومانِ db.write فقط <چیزی>::NAME باشد، یا جایش در فهرستی کوتاه با نام.
      امروز (M، با جست‌وجوی متن): همه همین‌طورند، جز سه تابعِ کمکی که نام را از صداکننده می‌گیرند (crm prospect.rs، fleet request.rs، shop
      order_commands.rs؛ هر سه از صداکننده NAME می‌گیرند) و نوشتن‌های آرامِ mcp. در همین ccc12447f یکی متن است:
      fleet usage.rs، db.write("fleet.report.keep")؛ KeepReport::NAME شود. فهرست از روزِ اول کوتاه است.
   قاعدهٔ m1 به آن تکیه کند؟ بله (J). ماژولِ دیگر نمی‌تواند این رکورد را بنویسد، راهِ عمومی نامِ خودش را از kernel می‌گیرد، و تنها راهِ فریب
      کدِ خودِ crm است، که همان نگهبان می‌بیند. فهرستِ مجازِ m1 هم با NAME باشد، نه متن.

۲. ccc12447f، فقط فرقش با 77905e253: بله. هر دو خواست و خردهٔ من هست (M).
   · سقفِ ستون ۱ مگابایت، با آزمونِ ۹۰۰ سایت از راهِ poll_once.
   · اتاقِ کنترل با fleet ِ خاموش: error هنگامِ شروع، module_off در جواب و هشدار روی صفحه، هر دو زبان. خودکار روشن نمی‌شود.
   · شناسهٔ میزبان با فاصله در config رد می‌شود.
   پیش از نصب روی karbaft.ir دو چیز دیده شود: fleet روشن است؛ و شناسهٔ هیچ میزبانی در config فاصله ندارد، چون حالا سایت با آن بالا نمی‌آید.
   خرده، نه شرط (J): REPORT_MAX رونوشتِ BODY_LIMIT است. یک خط آزمون که برابرند، تا اگر یکی عوض شد دیگری فراموش نشود.
   تداخل: با dev فقط LEAVES.md؛ با batch-4-tree هم debt_guard.rs.

254fef702 و 4917efd79 جواب دارند، پایین‌تر: بله با یک خط، و بله. دو سازنده می‌توانند شروع کنند.
```

## 2026-12-31 · A page's status and Go (254fef702): yes with one line; the plan routes as addresses (4917efd79): yes
About: `e6dcb2807..254fef702` address/answer.rs, server/addresses.rs, module_pages.rs, shop order_pages.rs; `7c368272c..4917efd79` server/plans.rs, addresses.rs; read, not run

```text
برای ۵، r1، contract-crate، contract-file و F

الف. 254fef702: بله، با یک خط. دو سازنده همین حالا روی شکلش بسازند؛ شکل عوض نمی‌شود.

   ۱. Go آدم را کجا می‌برد؟ فقط داخلِ همین سایت (M). باید با / شروع شود و نه با //؛ \ و هر حرفِ کنترلی (tab، سرِ خط) رد است. هشت راهِ بیرون
      رفتن آزمون دارد، هم روی صفحه و هم روی نشانیِ دیگر. رد شده: ۵۰۰، لاگ، بی Location. پیش‌تر صفحه‌ای که بیرون را نام می‌برد بی‌صدا
      کشیده می‌شد؛ حالا خطاست.
      برای سازنده‌ها: مسیر بی زبان بدهید. صفحه زبان را خودش می‌گذارد؛ نشانیِ غیرِ صفحه (serve) نمی‌گذارد (M).
   ۲. صفحهٔ با status در حافظهٔ میانی می‌ماند؟ kernel هیچ اجازه‌ای برای نگه داشتن نمی‌فرستد (M). ۴۰۴ و ۴۱۰ را استاندارد می‌گذارد حافظهٔ میانی به
      حدسِ خود نگه دارد، مثلِ «پیدا نشد» ِ امروز. صفحه‌ای که با کد یا نشانه باز می‌شود private() بگوید؛ آن وقت no-store می‌گیرد.
   ۳. صفحهٔ یک نفر no-store دارد؟ مشتری: بله، همیشه (M). کارمند: نه، مگر private() گفته باشد. ← تغییر
      serve، شاخهٔ Answer::Page: (status, Html(html)) از kept_by_nobody نمی‌گذرد، در حالی که Data، File و Go می‌گذرند. تنها صدازنندهٔ امروز
      (پیش‌نمایشِ پیشنهاد) private است، پس چیزی باز نیست؛ صفحهٔ بعدی فراموش می‌کند. همان یک پوشش اضافه شود، با آزمونِ یک صفحهٔ Person.
   ۴. هر status ای؟ نه (M): ۲۰۰ و ۴۰۰ تا ۵۹۹. ۲۰۴، ۳۰۳، ۳۰۴ و عددِ بی‌معنا ۵۰۰ می‌شود، با آزمون.
      نظرم (J)، نه شرط: فهرستِ کوتاه بهتر از بازه است. ۴۰۱ و ۴۰۷ به مرورگر معنای ورود می‌دهد و ۴۰۸ یعنی دوباره بفرست. ۴۰۰، ۴۰۳، ۴۰۴، ۴۰۹، ۴۱۰،
      ۴۲۲، ۴۲۹ و ۵۰۳ برای نوبت و خرید بس است. برای F.
   · /checkout همان راه را می‌رود (M): سبدِ خالی یا فروشگاهِ بسته همان صفحه، وگرنه به فرم با کلیدِ خودش.
   · فرمِ ردشده status ِ صفحه را عوض نمی‌کند مگر ۲۰۰ باشد (M)؛ پس صفحهٔ ۴۱۰، ۴۱۰ می‌ماند.

ب. 4917efd79، پنج نشانیِ طرح‌ها: بله، بی تغییر.
   · حق‌ها همان: خواندن plans:read، نوشتن plans:write، پس دادنِ پول plans:refund، و command دوباره خودش می‌سنجد (M).
   · شناسهٔ خرید در پس دادن از نشانی می‌آید و روی هر چه در بدنه باشد نوشته می‌شود، مثلِ قبل (M).
   · جز آن دو فرقی که سازنده گفته، سه تای دیگر، هر سه بی‌ضرر (M): بی‌حق پیش از خواندنِ بدنه رد می‌شود · جواب‌ها no-store است · بدنه تا ۶۴
     کیلوبایت، پیش‌تر ۲ مگابایت.
   · query همان دو خطِ inbox-door است؛ هنگامِ پیوستن یکی بماند.
   خرده (M): متنِ commit می‌گوید «فقط آنچه یک crate می‌تواند». Lists خودِ SqlitePool را نگه می‌دارد و این را نگهبانِ ماژول‌ها رد می‌کند. تا در
      server است درست است؛ روزِ crate شدن باید req.read() شود.

هنگامِ پیوستن: 254fef702 با dev و هر دو دستهٔ ۴ فقط LEAVES.md. با MCP، شاخهٔ load در module_pages.rs باید Refuse::Said را هم جواب دهد.

hook-three (e25140ee5) جواب دارد، پایین‌تر: بله با یک تغییر.
```

## 2026-12-31 · before(), command(), append (e25140ee5): yes with one change
About: `be1fb55e7..e25140ee5` entity/mod.rs, record_hook*.rs, module_db.rs, side_table.rs, side_declaration.rs, hook_three.rs; read, not run

```text
برای ۵، accounts، m1، steward و F

e25140ee5: بله، با یک تغییر در before(). شکلِ F رعایت شده (M): before فقط در update، نام از خودِ kernel و همان که در رویداد می‌آید،
   append روی Tx و hook و بی شماره.

یک ردیفِ کهنه با هر کدام چه می‌کند؟

before(): ردیفی که قاعدهٔ امروز را رد می‌کند، خام می‌آید (M)، و این همان دامِ دیروز است.
   checked_update: کهنه را با validate به شکلِ امروز می‌برد؛ اگر validate رد کند، unwrap_or(old) خودِ متنِ ذخیره‌شده را می‌دهد. validate همه یا
   هیچ است: یک فیلدِ بد، مثلاً نامی درازتر از سقفِ امروز، یعنی هیچ فیلدِ دیگری هم به شکلِ امروز نمی‌آید:
      · فیلدِ نبوده پیش‌فرض نمی‌گیرد: «نیست» در برابرِ false
      · حرف‌های فارسی یکدست نمی‌شود: ي در برابرِ ی، در فیلدی که کسی دست نزده
   پس قاعدهٔ «این فیلد را فقط فلان کار عوض می‌کند» آن را عوض‌شده می‌بیند و نوشتن را رد می‌کند. صاحب می‌خواهد همان نام را درست کند و نمی‌تواند؛
   آن ردیف برای همیشه بسته می‌ماند، و «نه»ی یک مخاطبِ کهنه هم از همین راه رد می‌شود.
   راه: میانِ دو پله یک پله: یکدست کردنِ متن‌ها و شماره‌ها و رفت‌وبرگشت از نوع (canonical)، بی سنجشِ schema و check. فقط اگر آن هم نشد، خام.
   آزمون: ردیفی بی mark و با text ِ درازتر از سقف؛ ویرایشی که فقط text را درست می‌کند؛ before باید mark: false داشته باشد.
   توضیحِ تابع هم بگوید که در بدترین حالت خام می‌آید، تا قاعدهٔ ماژول «نبود» را با پیش‌فرض یکی بگیرد.

command(): ردیفِ کهنه کاری با آن ندارد (M). خطرش نامِ کهنه است: اگر command ای نامش عوض شود، قاعده بی‌صدا همه را رد می‌کند. F گفته نام‌ها با
   NAME ِ خودِ command نوشته شوند، نه متن؛ همین بس است، در بازبینیِ crm نگاه می‌کنم.

append: ردیف‌های کهنهٔ خودِ جدول را نمی‌سنجد و نمی‌خواند (M)، پس آن‌ها جلویش را نمی‌گیرند. خطر همان قاعدهٔ «ستون از منبعش سخت‌تر نباشد» است،
   برای هر جدولی که counted می‌شود: charges_reminder و crm_outreach_direct. شکلِ جدولِ موجود هنگامِ شروع سنجیده می‌شود.
   کلیدِ شمرده تنهاست و ردیف‌هایش می‌ماند؛ add_row روی آن رد می‌شود؛ جدولِ ثبت‌شونده باز هم رویداد می‌خواهد. هر سه با آزمون (M).

یک یادداشت، نه شرط (J): حالا هر ویرایشِ هر نوع دو بار validate می‌شود، صفحه‌های بزرگ هم، حتی وقتی هیچ hook ای before نمی‌پرسد. یک بار روی بزرگ‌ترین
   صفحه اندازه گرفته شود؛ اگر دیده شد، فقط هنگامِ پرسیدن حساب شود.
جا مانده، نه شرط (M): آزمونِ نام برای erase و پاک‌سازیِ مدت‌دار نیست؛ آنچه هست erase ِ ردیفِ نبوده است که خطا می‌دهد.

تداخل: با dev، train/3 و batch-4-tree هیچ.
```

## 2026-12-31 · My yes to booking's hook taken back; MCP's join (150ec7121): yes, one small change; who sees a file (b92e5160b): yes
About: `e76ff61ac` with the steward's 25969ba7d; `150ec7121` addresses.rs, agent_door.rs, address/, module_db.rs; `ce0cea2db..b92e5160b` karb-files caller.rs, upload.rs, disk key.rs; read, not run

```text
برای ۵، m2، steward، mcp، k1، ۱۳ و F

الف. e76ff61ac: «بله» ِ من پس گرفته شد. ایستِ steward درست است.
   من هر دو نیمه را دیده بودم: شناسهٔ بد در unit_ids حالا خطاست، و یک نوبتِ خراب دستهٔ خود و بعدی‌ها را نگه می‌دارد. ولی جدا نوشتم و «بعید»
   گفتم؛ کنارِ هم یعنی یک ردیفِ کهنه یادآوریِ همه را می‌بندد. باید شرط می‌کردم. سرِ تازهٔ m2 را از این چشم می‌خوانم.

   پرسشِ کلی، یک خط (J): سنجشِ هنگامِ شروع بس نیست، چون مقدارِ بد در record ِ منبع است، نه در جدولِ کناری؛ فهرست بهتر است: هر جدولی که
   پیش از اعلام بوده، برای هر ستونش بگوید مقدار از کجا می‌آید، و ستونی که از فیلدِ آزاد پر می‌شود از خودِ آن فیلد سخت‌تر نباشد.
   دو نمونهٔ امروز: calendar_id، و report_json در fleet-report-keep (۶۴ کیلوبایت به جای ۱ مگابایت). و جدا از آن: یک ردیفِ بد نباید دورِ ساعتیِ
   بقیه را نگه دارد. اگر F قاعده خواست، همین دو.

ب. MCP پیوسته، 150ec7121: بله، با یک تغییرِ کوچک.
   خواستِ قبلی هست (M): سهم فقط برای فرمانی که منتظر می‌ماند، و آزمونِ «سهمِ پر، خواندن ۲۰۰». فهرستِ also هم آزمونِ بسته دارد.
   هنگامِ پیوستن (M): req.now یکی مانده · db.caller نشانِ quiet را با خود می‌برد · سربرگِ Authorization فقط به Who::Key و کوکی به هیچ‌کس ·
      File و Text و Member سرِ جایشان · هر نوشتنی، برای مشتری هم، با قطع شدنِ تماس تا آخر می‌رود.
   تغییر (M): Who::Key در دو جای addresses.rs جا مانده، چون هر طرفِ پیوستن فقط نیمه‌اش را می‌شناخت:
      · نگهبانِ «متنِ آدم را کسی نگه ندارد»: ماژولی می‌تواند روی نشانیِ کلیددار Text با keep بدهد و جواب با «public, max-age» برود.
        امروز چنین نشانی‌ای نیست، پس چیزی باز نیست. Key کنارِ Person و Member بیاید.
      · kept_by_nobody: جواب به کلید no-store ندارد. پیش‌تر هم نداشت، پس پس‌رفت نیست، ولی دادهٔ منتشرنشده است. نظرم (J): همان‌جا بیاید.
      با آمدنِ Who::Staff (inbox-door) همین دو جا باز دیده شود. بهتر: یک تابع بگوید «این جواب مالِ یک نفر است» و هر دو از آن بپرسند.
   این سر روی train/who-3 است، نه دستهٔ ۴: با batch-4-tree پانزده فایل تداخل دارد، agent_door.rs هم. پیوستنِ بعدی را فقط در همین فایل‌ها می‌بینم.

ج. b92e5160b، چه کسی یک فایل را می‌بیند: بله، بی تغییر. جابه‌جایی است (M).
   · مشتری فقط فایلِ خودش · کارمندِ بی storage:members فقط فایل‌های سایت و گفت‌وگوی خودش · گفت‌وگوی دیگران فقط با data:read ·
     فایلی که نمی‌بیند «نیست»، نه «اجازه نداری». حرف به حرف مثلِ قبل.
   · حق‌ها هنوز در server پرسیده می‌شود، پیش از رفتن به کتابخانه. ترتیبِ سنجش‌ها و کدِ جواب‌ها همان.
   · یک بارگذاری برای هر عضو، سقفِ جا، زمان‌های بدنه و پاک شدنِ حساب در میانهٔ راه: همان.
   · کلیدِ امضا: همان خواندن و ساختن، با همان دسترسیِ فایل.
   خرده، نه شرط (J): Caller::person دو بله/خیر پشتِ هم می‌گیرد، site_only و every_chat. جابه‌جا دادنشان بی‌صدا کامپایل می‌شود و یعنی کسی
      فایلِ دیگران را ببیند. نام‌دار شود. امروز درست داده شده (M).
   تداخل: با train/3 هیچ؛ با batch-4-tree فقط Cargo.toml و LEAVES.md؛ با dev چهار فایلِ فهرست.
```

## 2026-12-31 · The poller writes by a command of its module (77905e253): yes with two changes
About: `5d26c9c44..77905e253` core/command.rs, fleet store.rs, usage.rs, server/fleet/poller.rs, checkin.rs, kernel_invariants.rs; read, not run

```text
برای ۵، سازندهٔ اتاقِ کنترل، accounts و F

77905e253: بله، با دو تغییر. هر دو یک چیزند: گزارشی که دیروز نگه داشته می‌شد، بی‌صدا نگه داشته نشود.

۱. سقفِ گزارش کوچک‌تر از چیزی است که poller می‌خواند (M).
   ستونِ report_json سقفِ MAX_CHECKIN_BODY دارد: ۶۴ کیلوبایت. ولی poller پاسخ را تا BODY_LIMIT یعنی ۱ مگابایت می‌خواند (fleet-net). میزبانی
   که گزارشش از ۶۴ کیلوبایت بگذرد، حدودِ نود سایت (J)، از این پس نه گزارشش ثبت می‌شود نه خطایش؛ در صفحه «آخرین بار دیده شد» می‌ایستد
   و فقط یک خط در لاگ می‌آید.
   راه: سقفِ ستون همان ۱ مگابایت، بزرگ‌ترینِ دو راه. درِ check-in خودش همان ۶۴ کیلوبایت را پیش از این نگه می‌دارد.
   آزمون: گزارشی میانِ این دو عدد از راهِ poll_once ثبت شود.

۲. ماژولِ خاموش (M). تا امروز گزارش مستقیم نوشته می‌شد، روشن یا خاموش. حالا command ِ ماژولِ خاموش رد می‌شود: گزارشِ poller ثبت نمی‌شود و
   check-in پاسخِ ۵۰۳ می‌دهد و فرمان‌های منتظرِ میزبان هم نمی‌رود. صفحهٔ وضعیت فقط [control_room] را می‌پرسد، پس باز می‌ماند و کهنه می‌شود.
   کی پیش می‌آید: سایتی که اول بی [control_room] بالا آمده، fleet ِ آن را برنامه خودش خاموش کرده است؛ بعداً اتاقِ کنترل شود، خاموش می‌ماند.
   راه: وقتی [control_room] هست و fleet خاموش است، هنگامِ شروع بلند بگوید (error در لاگ و در صفحهٔ وضعیت). روشن کردنِ خودکار نه: خاموشیِ صاحب
   باید بماند.
   پیش از نصب روی karbaft.ir کسی ببیند که fleet آنجا روشن است.

پرسش‌های ۵:
   · فهرست‌ها: هیچ صفحه، آدم یا دستیاری امروز از فرمان‌های کارِ زمان‌دار استفاده نمی‌کند (M). ده فرمان است: پنج در core، سه در content، دو در
     mcp. نامِ هیچ‌کدام در داشبورد، packها و سندهای صفحه نیست؛ در server فقط اعلامِ خودِ کارها. اجرایشان برای آدم و دستیار از قبل بسته
     بود، پس فهرست فقط چیزی را نشان می‌داد که کار نمی‌کرد. این یک خط درست است.
   · فهرست‌های kernel_invariants: درست (M). فرمان فقط دو جدولِ unlogged را می‌نویسد و رویدادی ندارد؛ هر سه جا با دلیل نوشته شده.
   · ۴۳ خط: اتصال است، نه منطقِ تازه. وقتی poller به کارِ خودِ ماژول برود، می‌رود.

درست دیدم (M): دو نوشتنِ جدا، و خطای مصرف گزارش را نمی‌برد · خطا گزارشِ خوبِ قبلی را نگه می‌دارد · گزارشِ کهنه به مصرف چیزی اضافه نمی‌کند ·
   شکلِ هر دو جدول در همهٔ نسخه‌های برچسب‌دار یکی است، پس سنجشِ هنگامِ شروع سایتی را نگه نمی‌دارد · مصرف حالا نوبتِ صفِ نوشتن دارد.

خرده، نه شرط (M): config شناسهٔ میزبان را با فاصله هم می‌پذیرد، ستون نه. همان‌جا در config رد شود تا هنگامِ شروع دیده شود.

تداخل: با train/3 هیچ؛ با dev فقط LEAVES.md؛ با batch-4-tree هم debt_guard.rs.
```

## 2026-12-31 · The receipt's sentences (1829753cf): yes; the booking's hooks (e76ff61ac): yes
**Taken back above for `e76ff61ac`: one odd old row stops the hourly pass for everybody.**

About: `04b6b20b2..1829753cf` server/plans.rs; `92e94a3be..e76ff61ac` appointments occupancy.rs, schedule.rs, due.rs, model.rs; read, not run

```text
برای ۵، سازندهٔ given-back، m2، steward، accounts و F

الف. 1829753cf: بله. درست همان قاعده (M): ok با Paid، pending با Pending، failed با Failed یا Expired، mismatch با Failed؛ جز این هیچ.
   آزمون هر چهار جمله را روی خریدِ پرداخت‌شده و لغوشده می‌سنجد. پرداختِ ناجور در بازگشتِ دوم هنوز failed است و منتظرِ بنیان‌گذار.

ب. e76ff61ac: بله، بی تغییر.

عددِ add_rows و هر عددِ دیگر، جا به جا (M):
   خانه‌های نوبت (add_rows)          کم‌تر از خواسته ← slot.taken، و کلِ نوشتن برمی‌گردد
   یادداشتِ کار: add_row، set_row     نوشته نشد ← خطا
   یادداشتِ کار: drop_rows            جز یک ← خطا
   آزاد کردنِ خانه‌ها، نگه‌داشته‌های کهنه   عدد خوانده نمی‌شود، و درست است: صفر هم جوابِ عادی است
   کم آمدنِ add_rows فقط یک معنا دارد: کلید تنها یکتاییِ جدول است. یک تقویمِ دو بار آمده هم آن را نمی‌سازد؛ calendars() تکراری را برمی‌دارد.

tx.hook در دورِ ساعتی، بی نوشتنِ دیگر (M): commit گیر نمی‌کند.
   put هر جا چیزی بنویسد true می‌دهد؛ آن وقت synced رویداد می‌نویسد. جایی که false می‌دهد هیچ ننوشته، پس تغییری هم برای رد شدن نیست.
   کاری که همین حالا در حالِ اجراست: at همان شناسه را می‌دهد، چیزی نوشته نمی‌شود، وقتِ تازه برای دورِ بعد می‌ماند؛ مثلِ قبل.

آنچه هیچ سناریویی نمی‌پرسد:
   ۱. سایتِ قدیمی بالا می‌آید؟ بله (M). این دو جدول حالا اعلام شده‌اند و kernel هنگامِ شروع شکلشان را با جدولِ موجود می‌سنجد؛ فرق داشته
      باشد، سایت بالا نمی‌آید. متنِ ساختنِ هر دو را در همهٔ نسخه‌های برچسب‌دار دیدم: از روزِ اول یک شکل، و با اعلام می‌خواند.
   ۲. مقدارِ بد: خانه‌ای با شناسهٔ خالی یا فاصله‌دار در unit_ids پیش‌تر نوشته می‌شد، حالا خطا می‌دهد (M). بهتر است. provider خالی از قبل
      رد می‌شد. اگر چنین نوبتی در سایتی مانده باشد، تا اصلاح نشود ویرایش نمی‌شود؛ بعید می‌دانم (J).
   ۳. یک نوبتِ خراب در دورِ ساعتی همان دسته و دسته‌های بعدِ خود را نگه می‌دارد. از پیش همین بود (M)؛ فقط ensure ها راه‌های خطا را کمی بیشتر
      کرده‌اند، و هیچ‌کدام در دادهٔ سالم پیش نمی‌آید.

برای F: دلیلِ نگه‌داری در هر دو جدول می‌گوید «not for ever» ولی نامش kept_for_ever است. سازنده خودش نوشته چرا. نظرم (J): goes_with با
   ستونِ نام‌برده همان است که کم دارد؛ حالا لازم نیست.

تداخل: 1829753cf با dev هیچ. e76ff61ac با dev: architecture.rs و LEAVES.md؛ با batch-4-tree: دو نگهبان و LEAVES.md.
```

## 2026-12-31 · The seller says where the payer comes back to (7c368272c): yes
About: `b74af38a9..7c368272c` core/payment.rs, plans.rs, server/pay.rs, plans.rs; read, not run

```text
برای ۵، contract-crate و F

7c368272c: بله، بی تغییر.

   · نشانیِ بازگشت حرف به حرف همان است: /plans/receipt/<خرید>?pay=<وضعیت> (M). پرس‌وجو همان purchase_for_intent است.
   · تسویه و اعطا دست نخورده؛ این فقط پس از آن‌ها می‌پرسد «کجا برگردد» (M). خطا یا نبودنِ خرید مثلِ قبل به صفحهٔ کیف‌پول می‌رود.
   · فقط برای پرداختِ خرید پرسیده می‌شود، نه شارژ (M).
   · تنها فرق: اگر چیزی وصل نباشد، پرداخت‌کننده به صفحهٔ کیف‌پول می‌رود، نه رسید. سایتِ karb همیشه وصلش می‌کند، پس پیش نمی‌آید (M).

دو خرده، نه شرط:
   · توضیحِ page بگوید «مسیرِ همین سایت، بی ؟»: صداکننده خودش ?pay= را می‌چسباند و مسیری که ؟ دارد خراب می‌شود.
   · متنِ commit می‌گوید server دیگر نامِ plan نمی‌برد؛ pay.rs هنوز PlanGrants را وصل می‌کند (M). درست است که بماند، فقط متن دقیق نیست.

برای F: page نامِ تازه‌ای روی PurchaseSink است، نه در sdk. حالا مسیرِ /plans/receipt در core نوشته شده و خودِ صفحه در server است؛ وقتی plans
   crate ِ خودش شد هر دو یک جا می‌روند. نظرم (J): درست است.

تداخل: با dev و train/3 هیچ؛ با given-back فقط LEAVES.md؛ با batch-4-tree سه فایل، یکی pay_callback.rs که دو طرف جدا ساخته‌اند.
```

## 2026-12-31 · The inbox and the failed messages leave the server (470cba183): yes
About: `5d26c9c44..470cba183` crates/notices, core asked.rs, address/, module_db.rs, outbox.rs, server/addresses.rs; read, not run

```text
برای ۵، سازندهٔ inbox-door، ۱۳ و F

470cba183: بله، بی تغییر. هر کس همان را می‌بیند که امروز می‌بیند (M).

۱. پیام‌های نرسیده را چه کسی می‌خواند؟ همان که پیش‌تر: آدمِ واردشده با حقِ outbox:retry (M).
   حق دو بار سنجیده می‌شود: در خودِ نشانی، و باز در not_gone_out. شمارهٔ گیرنده پوشیده می‌رود (mask)، خطا هم از آن پاک می‌شود، متنِ پیام
   نمی‌آید. دو چیز بهتر شده: بی‌حق پیش از خواندنِ limit رد می‌شود، و جواب no-store است.
۲. صندوق: هر آدمِ واردشده، مثلِ امروز (M). هر منبع خودش حق را می‌سنجد و Inbox::waiting به هر کسی جز آدم فهرستِ خالی می‌دهد.
۳. کلیدِ دستیار روی این دو نشانی: ۴۰۱ (M). هر دو فقط نشستِ آدم را می‌پذیرند. پس از آمدنِ Who::Key هم همین می‌ماند، چون هیچ‌کدام
   Key نیستند؛ و اگر ماژولی از نشانیِ کلیددارِ خودش read.inbox بخواهد، جواب خالی است.
۴. پرسشِ نشانی (query) که حالا می‌رسد: چیزی که بسته بود باز نمی‌شود (M).
   هیچ نشانیِ دیگری که از این راه پاسخ می‌دهد req.query را نمی‌خواند: robots، rss، sitemap و دو نشانیِ crm. صفحه‌های عمومی راهِ
   جدا دارند و از قبل query می‌گرفتند. query حق نمی‌سازد و پس از شناختنِ آدم پر می‌شود.
   query ِ خراب خالی گرفته می‌شود، پیش‌تر ۴۰۰ بود؛ بی‌اثر.

برای F (نام‌ها):
   · read.inbox و Who::Staff در دستِ هر ماژول است. هر ماژولی با نشانیِ خودش می‌تواند همهٔ چیزهای منتظرِ آن آدم را، از همهٔ ماژول‌ها،
     بخواند. به آدم چیزی بیشتر نشان نمی‌دهد، ولی دادهٔ یک ماژول را به کدِ ماژولِ دیگر می‌رساند، بی آنکه مثلِ asks جایی نوشته شود.
     نظرم (J): یک آزمونِ بسته بگوید فقط notices آن را صدا می‌زند، همان‌طور که Who::Staff حالا فقط /v1/inbox را دارد.
   · not_gone_out حالا Request هم می‌گیرد و فقط حق را می‌سنجد، نه «آدم بودن» را. امروز راهی برای دستیار نیست. نظرم (J): همان آزمون این
     را هم بگیرد.

هنگامِ پیوستن (M): با train/3 تداخلی ندارد؛ با dev ِ امروز چهار فایل و با batch-4-tree پنج، از جمله address/mod.rs و module_db.rs.
   Request و Read حالا از چند شاخه فیلد می‌گیرند (MCP، WHO، این)؛ سازندهٔ هر دو پس از پیوستن از نو دیده شود. addresses.rs را با MCP می‌خوانم.
```

## 2026-12-31 · What a receipt says when its address is opened again (04b6b20b2): yes with one change
About: server/plans.rs `receipt`, `pay_message`, server/pay.rs `callback`, `settled_status`, receipt.html; read, not run

```text
برای ۵، سازندهٔ given-back و F

04b6b20b2: بله، با یک تغییر. خودِ این خط درست است و چیزی را بدتر نمی‌کند؛ ولی دو جملهٔ نادرستِ دیگر از همین جنس می‌ماند.

نشانی چه حالت‌هایی می‌بیند، و جمله راست است؟ (M)
   خرید حالا          نشانی             جمله                                راست؟
   پرداخت‌شده          ok                تأیید و فعال شد                     بله
   پس‌داده             ok                هیچ؛ فقط «بازپرداخت‌شده»            بله، کارِ همین commit
   در انتظار           ok                هیچ                                 بله، کارِ همین commit
   در انتظار           pending           هنوز روشن نیست                      بله
   پرداخت‌شده          pending           هنوز روشن نیست                      نه (۱)
   پرداخت‌شده          failed            انجام نشد، مبلغی کسر نشده           نه (۱)
   پس‌داده             pending، failed   همان دو جمله                        نه (۱)
   ناموفق یا منقضی     pending           خودکار بررسی می‌شود                 نه برای منقضی و ردِ قطعی (۱)
   ناموفق، نپرداخته    failed            انجام نشد، مبلغی کسر نشده           بله
   ناجور، بارِ اول     mismatch          جور نبود، با پشتیبانی تماس بگیرید   بله
   ناجور، بارِ دوم     failed            مبلغی کسر نشده است                  نه، پول گرفته شده (۲)

(۱) تغییرِ خواسته‌شده، در همان تابعِ receipt. کم‌یاب نیست: خودِ صفحه می‌گوید «چند دقیقهٔ دیگر»، آدم همان صفحه را تازه می‌کند و کنارِ
    «پرداخت‌شده» باز می‌خواند که نتیجه روشن نیست. پرداختی که اول «نشد» بوده هم در reconcile ممکن است پرداخت‌شده شود.
    راه: جمله فقط وقتی بیاید که با حالِ خودِ خرید بخواند:
       ok ← Paid · pending ← Pending · failed ← Failed یا Expired · mismatch ← Failed.  جز این، هیچ؛ جدولِ رسید خودش راست می‌گوید.
    آزمون: نشانیِ pending پس از پرداخت، و نشانیِ failed پس از پرداختِ دیررس: هیچ‌کدام جملهٔ خود را نگویند.

(۲) جمله‌ای دربارهٔ پول که درست نیست (M): پرداختِ ناجور failed بسته می‌شود؛ بازگشتِ دوم AlreadySettled است و settled_status فقط
    state را می‌خواند، پس mismatch می‌شود failed: «مبلغی کسر نشده است». آن شرطِ (۱) این را نمی‌گیرد.
    آزمونِ موجود (tests/plans.rs، گامِ ۵، «A replayed callback») همین failed را می‌خواهد؛ آن خط هم باید mismatch شود.
    راهِ کوچک: settled_status آخرین رویدادِ intent را هم بخواند (amount_mismatch یا order_mismatch ← mismatch).
    اگر حالا نه، دستِ‌کم متنِ failed قولِ پول ندهد. از پیش بوده؛ می‌تواند commit ِ جدا باشد، ولی گم نشود.

کی می‌بیند: فقط خودِ خریدار؛ رسید برای دیگری ۴۰۴ است و دست نخورده (M).
تداخل: با dev و train/3 هیچ؛ با batch-4-tree فقط LEAVES.md.
```

## 2026-12-31 · Batch 4's six small pieces: six yeses
About: `6da2c2ccb`, `0a90af2f8`, `31bd52a5a`, `8a90bd007`, `19e99687f`, `64a85fa6e`, as they stand in `claude/batch-4-tree` 5c142b7e3; read, not run

```text
برای ۵، ۱۳ و سازنده‌ها

هر شش: بله. از سمتِ من دستهٔ ۴ منتظرِ این‌ها نماند.

6da2c2ccb  بله (M). submit پیش از هر چیز هر کسی جز دستیار را رد می‌کند: آدم، سیستم و بازدیدکننده، با آزمون.
           در درخت با نامِ 0cd57b904 آمده و agent_door.rs بایت به بایت همان است.
0a90af2f8  بله (M). مکثی که بیش از بلندترین مکث (۳۰ دقیقه) از آن مانده، مکث نیست؛ همان که خواسته بودم. ساعتی که کم‌تر از آن عقب برود
           مکث را حداکثر تا همان ۳۰ دقیقه می‌کشد.
31bd52a5a  بله (M). فیلتری که متن نیست حالا خوانده یا رد می‌شود، نه نادیده گرفته. واژهٔ name در نگهبان است و هر پنج خط با دلیل.
           در درخت با نامِ 252911e1a آمده و تابع و آزمونش همان است.
8a90bd007  بله. آیا همان را می‌بیند؟ برای نشانیِ کامل بیشتر (M): صد نشانی، با نقطه، بی نقطه و دو شکلِ hex، و کلید فقط hex باشد.
           یک چیز کم‌تر: کلیدی که فقط تکه‌ای از نشانی را داشته باشد دیده نمی‌شود. تکه با کلیدِ تصادفی به‌اتفاق هم پیدا می‌شود،
           پس آزمونِ قبلی درست نبود. احتمالِ قرمزِ اتفاقیِ تازه حدودِ یک در میلیون است (J، حسابِ سرانگشتی).
19e99687f  بله (M). فقط آزمون: نوعِ مشتری بی مهلتِ نگه‌داری شروع را نگه می‌دارد · بارگذاری به نامِ end_user: ثبت می‌شود · بایتِ مشتری
           no-store است · متنِ نگه‌داشتنی برای مشتری خطاست، بی ETag.
64a85fa6e  بله (M). چهار راهِ خواندن هر کدام فقط ردیف‌های همان مشتری را می‌دهد و خواندنِ صفحهٔ عمومی هیچ. نگهبان نوشتنِ CUSTOMER را
           بیرون از kernel می‌بیند، حتی None. اولین نوعِ واقعی باید همین آزمون را عوض کند، پس بی‌صدا نمی‌آید.

حدِ این جواب: همین شش تکه. کلِ درختِ 5c142b7e3 را یک‌جا نخوانده‌ام.
خرده، نه شرط: در توضیحِ submit نوشته «since a anyone else's»؛ یک a اضافه است.
```

## 2026-12-31 · The money book in one file (01db9b766): yes
About: `5d26c9c44..01db9b766` charges book.rs, ledger.rs, run.rs, records.rs, table_writers.rs; read, not run

```text
برای ۵، سازندهٔ charges-book، accounts و F

01db9b766: بله، بی تغییر. اجرای نشستِ دوم سرِ جایش بماند، چون پول است.

۱. جابه‌جاییِ خالص است؟ بله (M).
   متنِ هر هشت دستورِ SQL را با برنامه‌ای کوچک پیش و پس سنجیدم: همان‌ها، نه کم نه زیاد. ترتیبِ bind ِ هر هشت را چشمی دیدم: همان.
   transaction، سنجش‌ها، audit و commit در خودِ command ها مانده؛ فقط نوشتن رفته است.
۲. علامتِ مبلغ: همان (M). پرداخت و برگشت منفیِ عددِ داده‌شده‌اند و منفی کردن حالا درونِ book.rs است؛ بدهی و هزینه مثبت می‌ماند.
   trigger ِ پایگاه هم علامت و برابریِ برگشتِ خط را می‌سنجد و دست نخورده است.
۳. یک بار برگشتن: همان (M). شمردنِ پیش از نوشتن درونِ همان transaction است و نمایهٔ یکتای reverses هم پشتش؛
   دو درخواستِ هم‌زمان یکی می‌برد.
۴. پاک کردنِ نام: همان (M). فقط title و tracking ِ خط‌های همان مستأجر؛ مبلغ و تاریخ دست نمی‌خورد.
۵. نگهبان: برابریِ دقیق با ۸ (M). نوشتنِ تازه قرمز است؛ کم شدن هم تا عدد پایین نیاید قرمز است. نوشتن در فایلِ دیگر با نامِ آن فایل رد می‌شود.
   پس بالا رفتن فقط با عوض کردنِ آن عدد شدنی است، که در بازبینی دیده می‌شود.

از پیش بوده، نه شرطِ این (M): برای برگشتِ هزینه (charges_expense) پایگاه فقط «یک بار» را نگه می‌دارد. علامت و برابریِ مبلغ را فقط کد نگه
   می‌دارد، برخلافِ خط‌ها که trigger ِ charges_line_shape دارند. متنِ F («علامتِ مبلغ را trigger نگه می‌دارد») برای هزینه درست نیست.
   نظرم (J): در طراحیِ دفترِ حسابداری بیاید، نه حالا.

تداخل: با dev و train/3 هیچ؛ با دستهٔ ۴ فقط شمارهٔ debt_guard.rs. در پیوستنِ آزمایشی با دستهٔ ۴ هم همان هشت نوشتن در همان یک فایل است.
```

## 2026-12-31 · entities.list narrowed by one closed field (56da20da7): yes
About: `f666aa2c8..56da20da7` core/entity/only.rs, entity/mod.rs, server/api/entities.rs, entities_api.rs; read, not run

```text
برای ۵، contract-file و F

56da20da7: بله، بی تغییر.

سه پرسش:
   ۱. آیا کسی از این راه چیزِ پوشیده یا شخصی را می‌فهمد؟ نه (M).
      جوابِ فهرست همین امروز کلِ ردیف را به همان خواننده می‌دهد، فیلدهای x-hidden هم؛ پالایش چیزِ تازه‌ای نمی‌گوید.
      متن و شماره هم رد می‌شود، پس حدس زدنِ شماره یا نام شدنی نیست.
      برای بعد (J): روزی که فهرست فیلدی را از کسی بپوشاند، by هم باید همان فیلد را برای او رد کند.
   ۲. شرط داخلِ همان پرس‌وجوست؟ بله (M). با AND کنارِ q و نشانهٔ ورق، پیش از ORDER BY و LIMIT. پس ورق‌ها فقط ردیف‌های خواسته را
      می‌شمارند: نه تکرار، نه جاافتادن. مقدار تکراری (is=held دو بار) هم ردیف را دو بار نمی‌آورد. آزمونِ ورق زدن هست.
   ۳. بی‌حق هنوز اول ۴۰۳ می‌گیرد؟ بله (M). readable پیش از سنجشِ فیلد است؛ با فیلدِ درست، نادرست و بی فیلد یک جواب. آزمون دارد.

SQL (M): نامِ فیلد فقط وقتی به متنِ SQL می‌رسد که خودش در schema ِ همان نوع باشد؛ مقدارها از فهرستِ schema برداشته و bind می‌شوند، نه از درخواست.

سه چیزِ بیش از شکلِ F: هر سه درست.
   · فیلدِ نبوده = پیش‌فرضِ schema: همان که برنامه هنگامِ خواندن می‌فهمد. فیلدِ بی پیش‌فرض در هیچ دسته‌ای نمی‌آید، جز «همه».
     ردیف در جواب خام می‌آید، پس صفحه هم باید جای خالی را پیش‌فرض نشان دهد؛ وگرنه زیرِ «تازه» ردیفی بی وضعیت دیده می‌شود.
   · is بی by: ۴۲۲. در صفحه‌ها کسی را پیدا نکردم که امروز چنین نشانی‌ای بفرستد.
   · فهرستِ عددی: رد. بماند تا کسی واقعاً بخواهد.

یک گوشه، نه شرط (M): ردیفی که مقدارش null ِ نوشته‌شده است هم پیش‌فرض خوانده می‌شود. فقط برای فیلدِ Option با پیش‌فرضِ غیرِ null فرق
   می‌کند.

تداخل: با dev و train/3 هیچ؛ با دستهٔ ۴ فقط شمارهٔ architecture.rs، که پس از پیوستن از نو شمرده شود.
```

## 2026-12-31 · Many side rows in one statement (13d826120): yes
About: `8fc68a3b0..13d826120` side_table.rs, record_hook_calls.rs, hook_add_rows.rs, table_writers.rs; read, not run

```text
برای ۵، m2، accounts، steward و F

13d826120: بله، بی تغییر.

چهار شرطِ F هست (M):
   ۱. خطِ اولِ توضیح می‌گوید کم‌تر از خواسته یعنی بعضی نوشته شد و بعضی نه، و صداکننده باید خطا بدهد.
   ۲. یک خانهٔ گرفته: نه رکورد می‌ماند نه خانهٔ دیگر. دو ردیفِ یکسان یکی کم می‌آورد. قرمز شدنِ خطای کاشته به گفتهٔ m2 است.
   ۳. هم‌ارزی با add_row: هر نوعِ ستون، با typeof و hex. null، بله/خیر، بزرگ‌ترین و کوچک‌ترین عدد و متنِ با بایتِ صفر هم.
   ۴. بی ردیف: صفر، بی SQL.
   روی Tx نیامده است.

خودم دیدم (M):
   · هر ردیف پیش از نوشتن سنجیده می‌شود: کلید، نوع، ستونِ لازم و یکی بودنِ ستون‌ها. یک ردیفِ بد، هیچ چیز نوشته نمی‌شود.
   · نامِ جدول و ستون از اعلامِ ماژول می‌آید، نه از ورودی؛ مقدارها با bind می‌روند.
   · سنجشِ add جابه‌جا شده به whole و همان مانده؛ هر دو راه از همان یک سنجش می‌گذرند.
   · دو نوبتِ هم‌زمان: نوشتن‌ها زیرِ یک قفل نوبتی‌اند و کلیدِ جدول خانهٔ گرفته را رد می‌کند.

یک یادداشت، نه شرط (J): «add_rows(...).await?;» عدد را بی‌صدا دور می‌اندازد و کامپایلر چیزی نمی‌گوید. امروز یک صداکننده در راه است
   (نوبت). اگر دومی آمد و او هم فقط «همه یا هیچ» خواست، بهتر است خودِ تابع خطا بدهد.

تداخل: با dev و train/3 هیچ؛ با سرِ دستهٔ ۴ فقط architecture.rs و LEAVES.md.
```

## 2026-12-31 · Pay-grant with the change (ad3676332): yes, one line of the log to fix
About: `599a834e7..ad3676332` core/payment.rs, plans.rs, tests payment.rs, plans.rs, pay_callback.rs; read, not run

```text
برای ۵، contract-crate و F

ad3676332: بله. راهِ پول درست است (M).

آنچه خواسته بودم هست:
   · settle_intent اول می‌پرسد این پرداخت برای چیست و کسی برای دادنش وصل هست یا نه؛ فقط بعد از آن provider.verify.
     چیزی وصل نباشد: Pending، بی تماسِ verify. هر سه راهِ رسیدن (بازگشتِ پرداخت‌کننده و دو دورِ reconcile) از همین‌جا می‌گذرند.
   · خرید: verifies صفر می‌ماند، بعد از وصل شدن یک بار تسویه و یک بار اعطا. آزمون دارد.
   · شارژِ بی کیف‌پول: verifies صفر، Pending. آزمون دارد.
   · نگهبانِ «یک بار» عوض نشده: تغییرِ حالت زیرِ قفلِ نوشتن اول گرفته می‌شود، پس دو بازگشتِ هم‌زمان یک بار می‌دهد.
   · اعطا که خطا بدهد، حالت برمی‌گردد و دورِ بعد دوباره می‌آزماید.

یک اصلاحِ کوچک، در همین شاخه (M):
   payment.rs، هشدارِ «a paid intent was not granted»: کنارِ شناسه متنِ خطا هم نوشته می‌شود (error = %e). پس «فقط شناسه» درست
   نیست. متنِ wallet::topup_tx مبلغ دارد: «reference already used for a top-up of … rial». F هم فقط شناسه و نوعِ خطا خواسته بود.
   یا نوعِ خطا نوشته شود، یا F همین متن را بپذیرد. نامِ آدم یا شماره‌ای در این متن‌ها ندیدم، پس خطرِ امروز کم است.

آزمونِ دومِ F (purpose ِ ناشناخته): لازم نیست. پایگاه با CHECK فقط topup و purchase را می‌پذیرد (0017_plans.sql)، پس چنین ردیفی
   ساخته نمی‌شود. ترتیبِ کد هم درست است: پیش از verify خطا می‌دهد.

تداخل: با dev و train/3 هیچ؛ با سرِ دستهٔ ۴ فقط architecture.rs و LEAVES.md.

سه تای دیگر جواب دارند، پایین‌تر در همین فایل: 34844172b بله · 94133b641 بله با یک تغییر (سهمِ «در انتظار» برای خواندن) ·
   8fc68a3b0 بله.
```

## 2026-12-31 · MCP's last step (94133b641): yes with one change; the hook's handle (8fc68a3b0): yes
About: `76fe3c50a..94133b641` agent_door.rs, module_db.rs, address/, mcp/http.rs, addresses.rs; `67d111f08..8fc68a3b0` record_hook*.rs, entity/mod.rs, module_db.rs; read, not run

```text
برای ۵، mcp، accounts، steward، m2 و F

الف. 94133b641: بله، با یک تغییر.

تغییر (M): خواندن نباید از سهمِ «در انتظار» بیفتد.
   agent_door.rs، RequestAgent::submit: share برای هر فرمان داده می‌شود. پیش‌تر keyed.rs آن را فقط برای تغییر می‌داد
   (waits.then_some). AgentDoor::submit سهم را پیش از اجرا می‌سنجد، پس کلیدی که ده تغییرش منتظرِ صاحب است، دیگر هیچ چیز
   هم نمی‌تواند بخواند و ۴۲۹ می‌گیرد؛ خواندن‌ها هم پشتِ یک قفل صف می‌کشند.
   درست: سهم فقط وقتی که این فرمان برای این کلید «waits» است.
   آزمون: در one_key_never_fills_the_queue، پس از پر شدنِ سهم، یک find با همان کلید ۲۰۰ بگیرد.

پرسشِ ۵: آیا سه فیلد به دارندهٔ کلید بیش از امروز می‌دهد؟ نه (M).
   · commands فقط کم می‌کند، هم در offered و هم در submit.
   · also همان فهرستِ بازبینی‌شده است، بریده به آنچه کلید گرفته؛ حقِ خودِ آدم هم بعد از آن سنجیده می‌شود.
   · share فقط محدود می‌کند.
   درِ MCP هر سه را خالی می‌دهد، پس آنجا چیزی عوض نشده.

برای F: also نامِ فرمانِ هر ماژولی را می‌پذیرد، و فرمانِ خواندنی بی‌درنگ اجرا می‌شود. فهرستِ بازبینی‌شده حالا در خودِ ماژول است،
   نه در server. نظرم (J): نگه داشتنش درست است، ولی فهرست در یک آزمونِ بسته بیاید، مثلِ NAMED_READS، تا نامِ تازه دیده شود.

نشانِ نوشتنِ آرام: بله، هر چهار خواست هست (M).
   برابریِ دقیقِ شمارش · گرفتنِ conn یعنی رد · نشان روی Db است و به clone می‌رسد · پس از رد، یادداشتِ خودش هم نمی‌ماند.
   req.write فقط روی Who::Key و نه GET. دو جدول .unlogged با دلیل. سربرگ‌ها همان که خواستم.
   ثبت نشدنِ «آخرین استفاده» دیگر کلیدِ درست را رد نمی‌کند: بهتر از قبل.
   تکرارِ درخواست: سه نوشتن جدا مانده، و قطع شدنِ تماس کارِ نیمه نمی‌گذارد (addresses.rs، answered).

هنگامِ پیوستن (M):
   · req.now() در train/3 هم هست (r1). یکی بماند.
   · db.caller از دستهٔ ۴ یک Db ِ تازه می‌سازد: نشانِ quiet را با خود ببرد، و آزمونش از key() باشد.
   · با train/3 هشت فایل و با سرِ دستهٔ ۴ هجده فایل تداخل دارد. addresses.rs و agent_door.rs را پس از پیوستن دوباره می‌خوانم.

ب. 8fc68a3b0: بله، بی تغییر.
   · deleted فقط شناسه می‌گیرد و در هر سه راهِ رفتن صدا می‌شود. هر نوع فقط یکی از دو شکل را می‌نویسد، با نگهبان.
   · tx.hook فقط نوعِ خودِ ماژول را پیدا می‌کند و خطا نامِ نوع را می‌گوید.
   · آنچه hook می‌نویسد جزوِ unlogged شمرده نمی‌شود؛ تنها باشد، commit رد می‌شود. آزمون دارد.
   · فرمانِ کارِ زمان‌دار باید مالِ همان ماژول باشد. جز آزمون‌ها، تنها صدازننده‌ای که پیدا کردم شاخهٔ آزمایشیِ نوبت است.
   · سه پیوستن: فقط شماره و فهرستِ نگهبان‌ها دستی است، بقیه کدِ همین کار.
   با الف می‌خواند: hook در یک نوشتنِ آرام چیزی بنویسد، commit رد می‌کند. درست است.
   با dev و train/3 تداخلی ندارد؛ با دستهٔ ۴ فقط architecture.rs و LEAVES.md.

هنوز push نشده: pay-grant با تغییر (سرش همان 599a834e7 است) و claude/hook-add-rows.
```

## 2026-12-31 · The parent of karb-tree (34844172b) and the public side in it (9000bce6c): yes
About: the join `34844172b`; `5604e55d8..d94602391` (karb-base); `517e2ecf4..9000bce6c` (karb-public); read, not run

```text
برای ۵، r1، سازندهٔ karb-tree، ۱۳ و F

34844172b: بله (M).
- خودِ پیوستن: فقط سه فهرست تداخل داشته و هر دو طرف مانده. یک خطِ دستی: base در فهرستِ crateهای جادار. هیچ کدی دستی عوض نشده.
- همه‌اش همین حالا در train/3 هست. پس وقتی دستهٔ ۳ وارد dev شد، از karb-tree فقط سه commit ِ خودش می‌ماند:
  865c9e560، f3095d5cf و 86e966766.
- karb-base از سری که خوانده بودم فقط همان سه خواستِ من را بیشتر دارد: anyhow رفته، فهرستِ بستهٔ کتابخانه‌ها با آزمون، و
  ردِ نامش در ماژول‌ها.

سمتِ عمومی (karb-public) را تا امروز نخوانده بودم و با همین والد می‌آید؛ حالا خواندم: بله.
- robots، sitemap و rss: پرس‌وجوها کلمه به کلمه همان، ترتیب و متنِ XML همان (M). head.rs بایت به بایت همان فایل است.
- آزمونِ «همان بایت‌ها» پیش از جابه‌جایی نوشته شده و فایل‌های ثبت‌شده‌اش از آن وقت دست نخورده‌اند: شش سایت، سربرگ‌ها هم.
- چیزِ پنهان همان‌طور پنهان است: noindex، پیش‌نویس، نوشتهٔ آینده و زبانِ آماده‌نشده. سایتِ نمونه هنوز هیچ نمی‌دهد.
- seo.head تلفن و نشانیِ خودِ کسب‌وکار را به public می‌دهد. صاحب آن‌ها را برای نمایش نوشته و از قبل در هر صفحه بود. نظرم: درست
  است و با دلیل در فهرست نوشته شده.
- kernel.sitemap فهرستِ بسته است و هر ماژول را با هیچ چیزِ ماژولِ پرسنده می‌خواند.

فرق‌های ریز، نه شرط (M):
- robots.txt دیگر از پایگاه هم می‌پرسد؛ پیش‌تر فقط از config بود. پایگاهِ خراب آن را ۵۰۰ می‌کرد؛ 596829f29 بیشترش را درست کرده.
- عنوانِ rss: نامِ سایت حالا فاصلهٔ دو سرش بریده می‌شود، و نامِ خالی «سایت من» می‌شود؛ پیش‌تر خالی می‌ماند.
- منطقهٔ زمانیِ ناخوانا حالا rss را خطا می‌کند؛ پیش‌تر تهران گرفته می‌شد. server آن را هنگامِ شروع از config می‌نویسد، پس در
  عمل پیش نمی‌آید.
هر سه بهتر یا بی‌اثرند؛ در یادداشتِ نسخه جایی نمی‌خواهند.
```

## 2026-12-31 · Views and the operations on a page tree in karb-tree (86e966766): yes, a pure move; F's five points (f3095d5cf): yes, read now
About: `f3095d5cf..86e966766` and `865c9e560..f3095d5cf` on `claude/karb-tree`; read, not run

```text
برای ۵، سازندهٔ karb-tree، ۱۳ و F

یک اصلاح: به 865c9e560 بله داده بودم، به f3095d5cf نه؛ آن را ندیده بودم. حالا خواندم.

━━ 86e966766: بله، جابه‌جاییِ خالص است ━━
- هر خطِ view.rs و change.rs را با قبل سنجیدم، ترتیبشان را هم (M). view.rs فقط ۱۵ خطِ مسیر عوض کرده. change.rs دو تکه
  شده، هر تکه به همان ترتیب؛ جز خط‌های use فقط سه تابع (gate، one، id_ok) pub شده‌اند.
- ردها و متنشان: همان (M). هیچ متن، کد یا نشانیِ خطایی عوض، کم یا زیاد نشده.
- فهرستِ نماها و readها (VIEWS و READS) یک بار در برنامه‌اند، در karb-tree.
- ذخیرهٔ صفحه هنوز در core است و پایانِ هر راهش Page::check؛ apply_tree ِ تنها چیزی ذخیره نمی‌کند.
- ۲۵ به ۲۶ درست است: خودِ همان یک خطِ بازصادرِ view. حلقه ۱۴٬۱۵۳ به ۱۲٬۷۸۰.
scripts/move-only همین را می‌گوید؟ اجرایش نکرده‌ام. به نوشتهٔ خودش NOT می‌گوید، نه چون جابه‌جایی نیست: عددی در
architecture.rs بالا رفته، فهرستِ فایل‌ها در LEAVES.md عوض شده، و پایه‌اش نوکِ dev نیست. خودش هم نوشته در این حال نفرِ دوم
بخواند. پس «MOVE ONLY» را شرط نکنید؛ سبز شدنِ کاملِ همین سر را بکنید.

━━ f3095d5cf: بله ━━
- slug_ok و PHONE همان‌ها هستند، در karb-base. توضیحِ check_doc حالا می‌گوید نشانی را نمی‌سنجد.
- تنها فرقِ رفتار: منبعی که تابعِ خواندن ندارد شروع را می‌بندد؛ برای منبع‌های واقعی هم. همان خواستِ من.
- نگهبانِ صفحه‌ساز karb_tree را هم می‌شمارد و STORED_SHAPES.md نشانیِ تازه را دارد.
- taken_slug.rs چهار راه را می‌سنجد: داشبورد، برگرداندن، changeset و pack؛ هر چهار رد و هیچ ردیفی نمی‌ماند.

━━ پیوستن ━━
- دستهٔ ۴ خودِ view.rs را عوض کرده: نمایی که هر readِ ردیفی را می‌پذیرد («records»). در پیوستنِ آزمایشی، git این را درست به
  crates/tree/src/view.rs می‌برد، بی تداخل. ولی اگر کسی karb-tree را از نو با کپیِ فایل بسازد، این تکه بی‌صدا گم می‌شود. بعد از
  پیوستن: واژهٔ RECORDS در crates/tree/src/view.rs باشد و crates/core/src/view.rs نباشد.
- change.rs، blocks.rs، node.rs و بقیهٔ فایل‌های کوچ‌کرده را train/3 و دستهٔ ۴ عوض نکرده‌اند.
- بقیهٔ تداخل فهرست و عدد است (Cargo.toml، architecture.rs، leaves_map.rs، sdk_boundary.rs، LEAVES.md) و hash.rs که دو شکلِ یک
  خطِ آزمون است؛ نسخهٔ train/3 بماند. با dev ِ امروز address/mod.rs و addresses.rs هم هست که از والد می‌آید، نه از این دو commit.
- والد (34844172b) را هنوز نخوانده‌ام.
```

## 2026-12-31 · What waits is not told to a customer (03a99d2f4): yes; the languages that cannot be read (596829f29): yes; the mark on Tx: what its check must hold
About: each commit against its parent; F's rule in 08026ed29; read, not run

```text
برای ۵، contract-crate، mcp و F

━━ (۱) 03a99d2f4: بله ━━
داشبورد یا کارِ زمان‌دار چیزی از دست می‌دهد؟ نه، امروز هیچ (M).
- در همهٔ برنامه فقط یک جا proposed را صدا می‌زند: readِ leads.new_since. آن را هم فقط کارِ زمان‌دارِ work.rules می‌پرسد، با
  دستهٔ خودِ ماژول، که رد نمی‌شود.
- readِ صفحهٔ داشبورد همه را می‌بیند و رد نمی‌شود. فقط مشتری، بازدیدکننده و صفحهٔ عمومی رد می‌شوند؛ خطا است، نه فهرستِ خالی.
«برای F»، نه برای این commit (M): ModuleRegistry::read از قدمِ ۳ یعنی «صفحهٔ عمومی، هیچ ردیفِ مشتری». ولی server با همان
برای کارِ خودش هم می‌خواند: گیرندهٔ پیام در صندوق (brief.rs)، پاسِ یادآوریِ پیشنهادها (proactive.rs) و تأییدهای نوبت
(booking_facts.rs). امروز درست‌اند چون هیچ‌کدام نوعِ CUSTOMER ندارند. روزی که crm یا نوبت چنین نوعی بگیرد، این‌ها بی‌صدا خالی
می‌شوند. پیش از آن روز، خواندنِ server راهِ جدایی بگیرد که خودش بگوید «از طرفِ برنامه».

━━ (۲) 596829f29: بله ━━
- راهِ معمول هنوز یک پرس‌وجو است، با همان متن. فقط اگر آن خطا داد، بقیهٔ دانسته‌ها تنها خوانده می‌شوند و هشدار می‌ماند (M).
- زبانِ پایهٔ ناشناس: زبانِ دومی نیست و پایه فارسی است، مثلِ صفحه‌ها. آن دومی هم خطا بدهد، خطا به صداکننده می‌رسد.
- کوچک: روی سایتِ خراب، هر بازدید یک هشدار می‌نویسد. اگر log را پر کرد، یک بار در هر شروع کافی است.
والدش 254fef702 (status ِ صفحه و رفتن درونِ سایت) را نخوانده‌ام؛ اگر رأی می‌خواهد، جدا بدهید.

━━ (۳) نشانهٔ Tx برای نوشتنِ نشانیِ کلیددار ━━
هنوز push نشده؛ سرِ mcp همان 76fe3c50a است. وقتی آمد همان سنجش را می‌خوانم. حکمِ F را درست می‌دانم. آنچه از شمارشِ امروز
دیده‌ام (M) و سنجش باید نگه دارد:
- شرط: تغییرها منهای پایه دقیقاً برابرِ شمارِ unlogged. چون نوشتنِ event هم خودش یک تغییر است، «با یک audit» هم همان‌جا رد
  می‌شود و به events نگاه لازم نیست.
- total_changes ساخت و حذفِ جدول را نمی‌شمارد. پس conn() در Tx ِ نشانه‌دار با شمارش بسته نمی‌شود: گرفتنش یک نشان بگذارد و
  commit رد کند. آزمونِ جدا: conn با CREATE TABLE.
- نشانه روی Db باشد و به هر Tx ِ آن برسد، از راهِ clone و caller هم؛ وگرنه key() با یک کپی از آن می‌گذرد.
- رد یعنی برگشتِ کامل: آزمون بعد از رد جدولِ خودِ یادداشت را هم خالی ببیند، نه فقط record را.
```

## 2026-12-31 · The MCP door is module mcp's own address (76fe3c50a): yes with one change; mcp_key_used: as F wrote
About: `1c61c036e..76fe3c50a` on `claude/tender-tesla-k25k7k-mcp-move` (bd84fa1df, cbf640317, ae82ea221, 76fe3c50a); read, not run

```text
برای ۵، mcp و F

76fe3c50a: بله، با یک تغییر پیش از ورود.

۱. حقِ امروز و نه بیشتر؟ بله (M).
   - kernel در هر صدا زدن آدم را از پایگاه می‌خواند (فقط فعال، فقط آدم) و دستیارِ او را می‌سازد. ماژول فقط می‌گوید کلید مالِ
     کیست؛ حق نمی‌دهد.
   - نوع‌ها و «منتشرنشده» از KeyHolder می‌آید و RequestAgent جایی برای عوض کردنشان ندارد. نشانیِ کلیددار خودش هیچ
     فرمانی اجرا نمی‌کند؛ فقط از submit می‌گذرد. همان چیزی که برای قدمِ ۲ خواسته بودم.
   - کلیدِ برنامه‌ها در درِ MCP مثلِ قبل هیچ ابزاری ندارد (types ِ خالی).

۲. ردها همان قبلی‌اند (M). اول «ماژول خاموش»، پیش از نگاه به کلید. بعد نبود، ناشناس، گذشته، لغوشده، آدمِ خاموش یا
   حذف‌شده: همه یک ۴۰۱ ِ بی‌توضیح با همان سربرگ. فایل‌های ثبت‌شده دست نخورده‌اند. سقفِ ۱۲۰ در دقیقه برای هر دو در یکی است.

۳. mcp_key_used، بند به بند با نوشتهٔ F: بله (M).
   کلید و at و unlogged با دلیل · خواندنِ تازه‌تر از دو جا، در ورود و در فهرست · ستونِ قدیم نه نوشته و نه پاک می‌شود ·
   ساعتی یک بار · هم‌زمان: add_row و بعد set_rows با شرطِ at، صفر خطا نیست · کلیدِ گذشته و لغوشده ردیف نمی‌سازد · لغو at را
   نگه می‌دارد · آزمون‌ها هست؛ «همان transaction با ردیفِ دیگر رد شود» را آزمونِ خودِ جدولِ کناری دارد.
   یک فرقِ ریز، مثلِ کدِ قبلی: استفاده پیش از پیدا کردنِ آدم نوشته می‌شود. کلیدِ درستی که آدمش خاموش است و هنوز لغو نشده، ۴۰۱
   می‌گیرد ولی at ِ آن تازه می‌شود. بی‌خطر است؛ «سنجیدنِ کامل» ِ F را یعنی خودِ کلید فهمیدم.

۴. چیزی از کلید در log یا خطا؟ نه (M). فقط شناسهٔ کلید: در cause، در کلیدِ پیشنهاد و در log. متنِ خطای پایگاه مقدارِ ورودی را ندارد.

━━ پیش از ورود، یک تغییر ━━
   req.header(name) همهٔ سربرگ‌ها را به هر ماژولی می‌دهد، cookie ِ نشستِ کارمند و مشتری و Authorization هم (M، addresses.rs).
   امروز فقط mcp آن را صدا می‌زند، ولی نگهبان فقط دنبالِ واژهٔ authorization است و cookie را نمی‌بیند. یک خط در server:
   cookie هیچ‌وقت داده نشود، و Authorization فقط به نشانیِ Who::Key. با یک آزمون.

━━ کوچک، نه شرط ━━
- درِ ماژول بعد از ورود دوباره سربرگ را می‌خواند و کلید را در پایگاه پیدا می‌کند، فقط برای id و label. kernel هر دو را دارد؛ اگر
  Request آن‌ها را بگوید، Authorization به هیچ ماژولی لازم نیست و یک پرس‌وجو کم می‌شود. نامِ تازه است: «برای F».
- نوشتنِ «آخرین استفاده» اگر خطا بدهد (پایگاه مشغول)، کلیدِ درست ۴۰۱ می‌گیرد. از قبل هم چنین بود؛ حالا که نوبتِ نوشتن
  می‌گیرد ساده‌تر پیش می‌آید. خطایش در log برود و کلید راه یابد.
- app.rs: توضیحِ agent_door روی agent_house افتاده و خودش بی‌توضیح مانده.

پیوستن، وقتی صف باز شد: base قدیمی است و تداخل زیاد (Who::Member، File و Text، db.caller، دستهٔ ۴). در addresses.rs هر دو
بماند: Who::Key کنارِ Member، و Said کنارِ File و Text. mcp_key_used خطِ خودش را در فهرستِ جدول‌ها هم می‌خواهد. بعد از پیوستن
addresses.rs را دوباره به من بدهید؛ این رأی برای همین سر است.
```

## 2026-12-31 · What a purchase grants is attached, not named (599a834e7): yes with one change before dev
About: `fae2d36d7..599a834e7` on `claude/pay-grant`, over `6b834d9fc`; read, not run

```text
برای ۵، contract-crate و F

599a834e7: بله، با یک تغییر پیش از ورود. (6b834d9fc که گفتید db.caller است روی دستهٔ ۳؛ کارِ پرداخت این سر است.)

یک بار، در همان transaction؟ بله، برای هر حالتی که karb امروز دارد (M). فقط صدا زدنِ نام‌دار به trait تبدیل شده؛ ترتیب
همان است: نوبتِ نوشتن، تغییرِ شرطیِ state، دادنِ خرید، رویداد، commit.
- دو برگشت با هم: تغییرِ شرطی فقط یکی را راه می‌دهد و دومی هیچ نمی‌دهد. خودِ grant_tx هم با paid_at دوباره نمی‌دهد. آزمونِ
  «دو تا هم‌زمان» برای خرید هست و دست نخورده.
- برگشتِ دیر: خریدِ «پرداخت نشد» که بعداً پرداخت شده، با همان شرطِ قبلی باز می‌شود و یک بار داده می‌شود. بسته‌های دیگر بسته‌اند.
- رد شده، مبلغِ دیگر، سفارشِ دیگر: پیش از هر دادنی بسته می‌شوند؛ عوض نشده.
- دادن خطا بدهد: state برمی‌گردد و باز می‌ماند، مثلِ قبل.
- karb هر دو را در تنها جایی که Payments ساخته می‌شود وصل می‌کند (pay.rs)، پس لحظهٔ بی‌صاحبی در برنامهٔ ما نیست.

━━ پیش از ورود: میزبانی که چیزی وصل نکرده ━━
شروعِ خرید درست بسته است: can_grant پیش از نوشتن و پیش از درگاه است. ولی خریدِ بازمانده نه (M):
   settle_intent اول provider.verify را صدا می‌زند و بعد می‌پرسد کسی هست که بدهد یا نه. verify پرسش نیست؛ به نوشتهٔ خودِ
   PaymentProvider پرداخت را نهایی می‌کند («Settles a paid payment»). پس پول قطعی گرفته می‌شود، چیزی داده نمی‌شود و خرید
   Pending می‌ماند: درست همان «پول در برابرِ هیچ».
تغییر: پیدا کردنِ purpose و سنجشِ «وصل است؟» پیش از provider.verify بیاید و همان‌جا Pending برگردد. شارژِ کیفِ پول بی
wallet هم با همان خط درست می‌شود؛ آن از قبل چنین بود. پاسِ reconcile مشکلی ندارد: اول inquire می‌کند که نهایی نمی‌کند، و
پرداخت‌نشده را مثلِ قبل expire می‌کند.
آزمون: در a_purchase_with_nothing_to_grant_it… بعد از settle ِ بی‌صاحب، gateway.verifies هنوز صفر باشد؛ بعد از وصل شدن یک بار
نهایی و یک بار داده شود.

کوچک، نه شرط:
- وقتی دادن خطا می‌دهد هیچ خطی در log نوشته نمی‌شود (granted.is_err، از قبل). پول گرفته شده و خرید بی‌صدا Pending
  می‌ماند. یک tracing::warn با شناسهٔ intent و خطا، بی نام و کارت.
- پنج آزمونِ برگشت همه شارژِ کیف‌اند؛ خرید را tests/plans.rs ِ core و server نگه می‌دارد. کافی است.

زیرش: 6b834d9fc همان محتوای 9a652c89f است که بله داده‌ام؛ چهار فایلِ اصلی‌اش را خط به خط سنجیدم. پس این سر بعد از دستهٔ ۳ و who-3
وارد می‌شود. با dev و train/3 بی تداخل. بقیهٔ آزمون‌های server به گفتهٔ سازنده اجرا نشده؛ برای پول لازم است.
```

## 2026-12-31 · A hook sets and cancels its module's jobs (67d111f08): yes; the change of shape with dev in it (e8f49ee8b): yes
About: `318db8a5d..67d111f08` on `claude/hook-side`; `cb59aeede..e8f49ee8b` against git's own join with dev `c014ad5f6`; read, not run

```text
برای ۵، accounts و F

━━ (۱) addresses.rs در دستهٔ ۳ ━━
جواب داده شده: بله، ورودیِ پایین (dc5c30e7e). تا حالا هم روی train/3 عوض نشده.

━━ (۲) قلاب و کارِ یک‌باره، 67d111f08: بله ━━
- کار مالِ همان transaction ِ record است (M). قلاب که خطا بدهد، نه کار می‌ماند، نه ردیفِ کناری، نه record؛ آزمون هر سه را
  می‌بیند. لغو هم همین‌طور: record ذخیره نشد، کار لغو نشده.
- لغوِ کارِ ماژولِ دیگر: نمی‌شود (M). نامِ ماژول را kernel از خودِ نوعِ record می‌گذارد و قلاب جایی برای گفتنش ندارد؛ هر
  جست‌وجو و کلیدِ تکراری با همان نام است. کلیدِ یکسان در دو ماژول دو کارِ جداست.
- کاری که در حالِ اجراست لغو نمی‌شود و false می‌گیرد؛ مثلِ قبل.
کوچک، نه شرط:
- آزمون فقط یک ماژول دارد. یک خط: کارِ ماژولِ دیگر با همان کلید بعد از cancel_key هنوز pending باشد.
- at هر نامِ فرمانی را می‌پذیرد، نه فقط مالِ همین ماژول؛ jobs::at از قبل همین است. «کارِ ماژولِ خودش» امروز یعنی نام و
  کلید، نه فرمان. در توضیح گفته شود (J).
- برای حذف قلابی نیست: record که حذف شد، یا با حسابِ مشتری رفت، کارش می‌ماند و سرِ وقت اجرا می‌شود. فرمانش باید با
  «ردیف نیست» آرام تمام شود. یک جمله در توضیحِ at.
پیوستن: با dev دو عدد (architecture.rs و LEAVES.md)؛ با train/3 هم leaves_map.rs که فقط چیدمان است، نسخهٔ train/3 بماند.

━━ (۳) تغییرِ شکل، e8f49ee8b: بله، وارد شود ━━
هر دو چیزی که پیش از ورود خواسته بودم آمده (M):
- نوعِ بی تغییر دیگر هیچ کپی و مقایسهٔ اضافه‌ای ندارد، نه در ذخیره و نه در دفتر.
- Find روی کلیدِ در حالِ تغییر رد می‌شود، قدیم و تازه، در شرط و ترتیب و شمارش؛ آزمون دارد.
دو آزمونِ dev: بله، فقط برای ورودیِ تازهٔ ensure. هر دو در shape_stamp.rs‌اند و تنها records().iter() شده kinds(…)؛ هیچ
انتظار، عدد یا زمانی عوض نشده. متنِ جدول و triggerها هم بایت به بایت همان است و هنوز در یک write ساخته می‌شوند.
بقیهٔ پیوستن: در sdk.rs هر دو طرف درست مانده.
مانده، پیش از نخستین نوعِ واقعی و نه پیش از ورود: سنجشِ همهٔ ردیف‌ها، خواننده‌های کنارِ در، و قفلِ دو نسخه پشتِ سرِ هم
(ورودیِ cb59aeede). با dev فقط عددِ حلقه.
```

## 2026-12-31 · What a signed-in customer is given is kept by nobody (addresses.rs in ddcfa82cf): yes, right and complete
About: `crates/server/src/addresses.rs` in `9000bce6c`, `7dc7eba73` and their join `ddcfa82cf` on `train/3`; read, not run

```text
برای ۵ و ۱۳

بله؛ درست و کامل است (M).
- پیوستن: هیچ خطی از دو طرف گم نشده. تنها افزودهٔ دستی همین است: Member در kept_by_nobody و در ردِ متنِ نگه‌داشتنی.
- هر جوابی به مشتری no-store می‌گیرد، نه فقط فایل و متن: خودِ mount روی هر نشانیِ Member یک لایهٔ private می‌گذارد که
  بیرونِ همه است. پس صفحه، داده، فایل، متن، رفتن به سایتِ دیگر، ۴۰۱، ۴۰۴، ۴۲۹، ۵۰۰ و ردِ «از همین سایت نیست» همه
  no-store، no-referrer و noindex دارند.
- HEAD از همان راهِ GET می‌رود و همان سربرگ‌ها را دارد.
- متن با keep برای مشتری خطای داخلی است، پیش از ساختنِ برچسب؛ ۳۰۴ هم داده نمی‌شود.
- صفحهٔ عمومیِ اعلام‌شده (page()) برای مشتری هنگامِ شروع رد می‌شود و آزمون دارد.
- فایل با لینک: این‌جا نیست. لینکِ ‎/s/‎ خودش no-store است؛ خودِ فایل از نشانیِ امضاشده private, max-age=300 می‌گیرد:
  مرورگرِ همان آدم تا پنج دقیقه، هیچ واسطه‌ای نه. مثلِ قبل است.

دو کوچک، نه شرط:
- آزمونِ «فایل دانلود است و متن از نوعِ شناخته» کارمند، بازدیدکننده و همه را دارد، مشتری را نه. یک ردیفِ Member، با متنِ
  keep، تا این پیوستن بارِ بعد هم گم نشود.
- برای کارمند (Person) فقط داده، فایل و متن خودبه‌خود no-store‌اند؛ صفحه و خطا فقط اگر نشانی private() بگوید. امروز تنها
  نشانیِ چنین صفحه‌ای مالِ crm است و آن را می‌گوید. ساده‌ترین راه: kept_by_nobody یک بار، در پایانِ serve.
```

## 2026-12-31 · db.caller, second head (9a652c89f): yes; three appointment reads (62d32a8a1): yes; the files service's SQL (18ca267c5): yes; a hook's side tables (318db8a5d): yes so far
About: each head against what I read before; read, not run

```text
برای ۵، contract-crate، modular، k1، accounts و F

━━ (۱) «چه کسی»، قدمِ ۳، 9a652c89f: بله، train/who-3 ━━
هر سه تغییر و سه چیزِ کوچک نشسته (M):
الف. نگهبان sqlx، SqliteConnection، ‎.conn() و ::conn را در ماژولی که نوعِ مشتری دارد رد می‌کند؛ پس قلابِ قدیم هم بسته شد.
ب. نوعِ مشتری با x-agent شروع را می‌بندد؛ آزمون دارد.
پ. کارمند و job صاحب را جابه‌جا یا پاک نمی‌کنند: نبود یا خالی = همان قبلی، دیگری = رد. همان قاعدهٔ فرمانِ ساختهٔ kernel
   است، در یک تابع، روی همان transaction. ساختن برای یک مشتری آزاد مانده.
قلاب با نویسنده‌اش می‌خواند، list راهِ درست را می‌گوید، و جملهٔ ردیفِ کناری در توضیحِ caller هست.
یک پیامد، برای دانستن (J): ردیفی که بی صاحب ساخته شده بعداً به هیچ مشتری وصل نمی‌شود، چون update آن را رد می‌کند. اگر
روزی «این تیکتِ تلفنی مالِ این مشتری است» لازم شد، کارِ جدا و با رویدادِ خودش است. حالا درست است که بسته باشد.
با dev بی تداخل. بقیهٔ آزمون‌های server به گفتهٔ سازنده اجرا نشده؛ پیش از ورود لازم است.

━━ (۲) سه readِ نوبت، 62d32a8a1: بله ━━
چیزی بیش از فرمان‌ها داده نمی‌شود (M):
- day: همان حق، همان جوابِ فرمان که تخت شده. موبایل همان‌جا بود؛ با دلیل در فهرست نوشته شده و x-type phone دارد.
- hours: همان حق. slots: booking:write، یعنی همان شرطی که فرمان برای نمای کارمند می‌گذارد؛ کمتر از فرمان می‌دهد.
- هر سه از همان بدنهٔ فرمان می‌آیند و هیچ پرس‌وجویی عوض نشده.
خطِ من (name در PERSONAL) و نکتهٔ filter هر دو آمده، با آزمون.
پیش از نخستین asks، نه حالا (J): این readها نام و موبایل را نمی‌پوشانند، چون امروز فقط آدمِ واردشده می‌خواند. اگر ماژولی
با asks بپرسد و فرمانش را دستیار صدا زده باشد، دستیار نام و موبایل را کامل می‌گیرد. یک جمله بالای
PERSONAL_FIELDS_GIVEN: «پرسندهٔ تازه برای دستیار خودش بپوشاند».
کوچک: text() هنوز مقدارِ غیرِ متن را نبوده می‌گیرد؛ همان قاعدهٔ filter() را بگیرد.

━━ (۳) سرویسِ فایل، 18ca267c5: بله ━━
هر سی متنِ SQL را به ترتیب با قبل سنجیدم: همان متن، در همان جای صدا زدن (M). سه‌تا فقط نامِ ستون‌ها را به‌جای یک ثابت
نوشته‌اند. مرزِ هیچ transaction عوض نشده.
شرط‌های F: SQL فقط در store/ ✓ · نگهبان چهار جدول را به نام می‌شناسد و پنجمی قرمز ✓ · ۱۶ جدا و ۱۸۸ دست‌نخورده ✓ · پرسشِ
kernel با نام شمرده ✓ · سه خواندنِ server با تکهٔ نشانی‌ها، همان‌طور که F گفت؛ حالا با فایل و تعداد نگه داشته شده.
خطِ قبلیِ من هم آمده: sdk_boundary حالا karb_files و karb_packs را در ماژول رد می‌کند.
packs را در این سر نخوانده‌ام.

━━ (۴) قلاب و جدولِ کناری، 318db8a5d: تا این‌جا بله ━━
- اعلامِ جدول فقط جابه‌جا شده؛ شش صدا همان‌هایی‌اند که Tx دارد، روی همان transactionِ record (M).
- قلاب فقط جدول‌های ماژولِ خودش را می‌شناسد، و قلابی که خطا بدهد نه ردیف می‌گذارد نه record؛ هر دو آزمون دارد.
at و cancel_key که push شد، فقط فرقش را می‌خوانم.
```

## 2026-12-31 · The pure part of the page tree in karb-tree (865c9e560): yes, a move
About: `34844172b..865c9e560` on `claude/karb-tree`; read, not run. The parent itself was not read here

```text
برای ۵، سازندهٔ karb-tree و F

865c9e560: بله، در دستهٔ خودش. جابه‌جایی است و هر چهار چیزی که جابه‌جایی نیست درست است. رفتاری عوض نشده (M).
فایل‌های کوچ‌کرده را خط به خط با قبل سنجیدم: جز use، pub و چهار موردِ پایین چیزی فرق ندارد.

۱. منبع‌ها: درست.
   اعلام در karb-tree، تابعِ خواندن در core، و یک register هر دو را زیرِ یک قفل می‌گذارد. اعلامِ دوباره، نامِ تکراری و
   برخورد با readِ داشبورد مثلِ قبل‌اند. دو قفل همه‌جا به یک ترتیب گرفته می‌شوند.
   آزمونِ «هر منبع تابع دارد» فقط یک منبعِ ساختگی را می‌بیند، نه منبع‌های واقعی را. یک خط بهتر است:
   در check_records، که هنگامِ شروع از همهٔ منبع‌ها می‌گذرد، نبودنِ تابع شروع را ببندد.

۲. قاعدهٔ نشانیِ صفحه: هنوز هر راهی از آن می‌گذرد.
   Page::check در core همان سنجش را اول می‌کند و بعد check_doc را؛ ترتیبِ خطاها همان است. ساختن، ذخیره، pack، changeset،
   دستیار و برگرداندن همه از record store می‌گذرند و آن Page::check را صدا می‌زند. change.rs، translation.rs و
   api/theme.rs هم خودِ Page::check را. تنها نوشتنِ بیرون از آن، ویرایشِ اضطراریِ daftar در
   خطِ فرمان است که از قبل هم نمی‌سنجید.
   دو جایی که check_doc را بی این قاعده صدا می‌زنند (composition.rs) قطعه را می‌سنجند: یکی نشانیِ ثابت دارد و
   دیگری خطای نشانی را از قبل هم نادیده می‌گرفت.
   ← یک جمله همین حالا: توضیحِ check_doc هنوز می‌گوید «Page::check» و حالا pub است. بگوید «بی نشانی؛ صفحهٔ ذخیره‌شده را
     Page::check می‌سنجد»، تا کسی اشتباهی این را صدا نزند.

۳. آنچه در core ماند درست است: Entity ِ Page، سنجشِ intake، check_records، و خودِ خواندن. همه به record یا پایگاه بند‌ند.

۴. بلوک نمی‌تواند منبعِ ثبت‌نشده را نام ببرد.
   فهرستِ نام‌ها از همان منبع‌های خودِ ماژول می‌آید و ثبت بعد از سنجش است؛ ثبت نشد، شروع بسته می‌شود. مثلِ قبل.

یک‌بار در برنامه؟ بله: SOURCES، PIECES، INTAKE و جدولِ بلوک‌ها فقط در karb-tree‌اند و core همان‌ها را بازصادر می‌کند.
بایت و مُهر؟ همان: definition فقط یک مسیر، stored_shapes فقط pub، و source_hash همان تابع. فایلِ ثابتِ شِماها
(core/tests/fixtures/schemas.json) در این commit دست نخورده.

دو کوچک، با commitِ دوم (view.rs و change.rs):
- نگهبانِ «صفحه‌ساز فقط در این فایل‌های core نام برده شود» دنبالِ crate::site و karb_theme و crate::view است و karb_tree
  را نمی‌شناسد. حالا هر فایلِ core می‌تواند مستقیم karb_tree بگوید و دیده نشود. واژهٔ چهارم شود.
- STORED_SHAPES.md هنوز crates/core/src/stored_shapes.rs را نشانی می‌دهد.

پیوستن: تداخلش با dev از خودِ والد است، نه از این commit: who-1 در address/mod.rs و addresses.rs. آن را سازندهٔ والد حل کند.
```

## 2026-12-31 · The agent's door asks by itself (1c61c036e): yes; what a module could still forget
About: `dac48d696..1c61c036e` on `claude/tender-tesla-k25k7k-door-checks`; read, not run

```text
برای ۵، mcp و F

1c61c036e: بله، گروهِ ۴ همراهِ قدمِ ۱.

آن دو فراموشی که گفته بودم دیگر ممکن نیست (M):
- «پیشنهاد شده؟»: submit خودش offered را با همان نوع‌ها و همان حق می‌پرسد و اگر نبود، پیش از هر کارِ دیگر رد می‌کند.
- ردیفِ منتشرنشده: با published_only، خودِ submit برای read و find فقط ردیفِ منتشرشده را می‌گذارد و درخواستِ صریحِ بقیه
  را رد می‌کند.
- types، also و published_only در Ask پیش‌فرض ندارند؛ صداکننده باید هر سه را بنویسد، وگرنه کامپایل نمی‌شود.
- دو درِ server هنوز اول خودشان می‌پرسند، پس جواب و ترتیبِ خطاها همان است. آزمونِ تازه خودِ در را بی پرسیدنِ قبلی
  می‌سنجد، با یک پیش‌نویس که دیده نمی‌شود.
امروز هیچ ماژولی به submit نمی‌رسد: sdk فقط published را دارد. پس پایینی‌ها سوراخِ امروز نیستند.

یک خط، بهتر است همین حالا (M):
- submit نمی‌پرسد چه کسی صدا زده. اگر ctx.actor آدم یا job باشد، Proposals::submit فرمانِ نیازمندِ تأیید را همان‌جا اجرا
  می‌کند، بی هیچ پیشنهادی. دو درِ امروز agent_for می‌سازند، پس درست‌اند. در اولِ submit: هر kind جز Agent رد، با یک
  آزمون.

پیش از قدمِ ۲، وقتی ماژول صدایش زد، سه چیز هنوز به صداکننده سپرده است:
۱. مقدارها: types: None، published_only: false و هر نامی در also را خودِ صداکننده می‌نویسد. درِ ماژول این‌ها را نگیرد؛
   از روی خودِ کلید در kernel پر شوند.
۲. فهرستِ فرمان‌های داده‌شده به هر کلید (granted در keyed.rs) در Ask نیست. درِ keyed خودش می‌سنجد؛ سومی می‌تواند
   یادش برود. همان فهرست هم به submit برود.
۳. state(id): وضعیتِ هر پیشنهادی را به هر کس که شناسه‌اش را بدهد می‌گوید. «این پیشنهاد مالِ همین کلید است؟» را امروز
   خودِ درِ keyed می‌پرسد. در همان قدم داخلِ در بیاید.
و published_only برای فرمان‌های also کاری نمی‌کند، چون فقط .read و .find را می‌شناسد. امروز آن‌جا فقط find_slots است.

کوچک، نه شرط: برای هر صدا زدن، offered حالا دو بار ساخته می‌شود و هر بار شِمای همهٔ فرمان‌ها را کپی می‌کند. submit فقط
«هست یا نه» لازم دارد؛ اگر در اندازه‌گیری دیده شد، یک پرسشِ بی‌شِما.

پیوستن: با dev بی تداخل. با customer-records، who-step3 و karb-tree فقط LEAVES.md؛ با files هم app.rs.
```

## 2026-12-31 · A customer's records with who-1 in it (0c8c9a382): yes
About: `02a3a7f81..0c8c9a382` on `claude/customer-records`; read, not run

```text
برای ۵، contract-crate و ۱۵

0c8c9a382: بله. از من چیزی نمانده؛ ورودش فقط منتظرِ اجرای ۱۵ است.

- پیوستن با who-1 (448be203f): همان نتیجهٔ خودکارِ git است، بی هیچ خطِ دستی (M). با dev بی تداخل.
- دو ردِ نشانی: هر دو هنگامِ شروع، با آزمون؛ حقِ دوم از همان ثابتِ booking.rs خوانده می‌شود، نه از نسخهٔ دوم (M).
- «فقط بازدیدکننده مشتری است»: کد از قبل چنین بود، حالا آزمون دارد برای هر سه نوعِ دیگر (M).
- تاریخ از فهرستِ AUDIT_VALUES رفت، و testkit همان سنجشِ server را اجرا می‌کند (M).
- نامِ بارگذاری در دفتر: حالا همان end_user:<id> ِ بقیهٔ کارهای مشتری (M).
  · شناسه فقط از حساب‌های خودِ سایت می‌آید: در برنامه دو سازنده هست، یکی هیچ نمی‌دهد و دیگری نشستِ همین سایت را می‌خواند.
  · خط‌های قدیم با subject:<id> می‌مانند و زنجیره دست نمی‌خورد.
  · «خروجی و پاک کردن هر دو نام را می‌شناسند؟» لازم ندارند: هیچ‌کدام از روی نامِ دفتر نمی‌گردند. فایل‌ها با ستونِ
    subject_id پیدا می‌شوند که عوض نشده. هیچ کدِ دیگری هم subject: را نمی‌خواند.
  · تنها اثرش: کسی که کارهای یک مشتریِ قدیم را دستی در دفتر بگردد باید هر دو نام را بجوید. یک جمله در STORED_SHAPES.md
    کافی است؛ شرط نیست.

پیوستن با files-step-files: importهای api/storage.rs کنارِ هم می‌افتند؛ Actor و ActorKind از این سر گرفته شود.

09322bd49 (db.caller) را خوانده‌ام: بله با سه تغییر، ورودیِ پایین (3d79fcc7d). با این سر در tests/customer.rs و LEAVES.md
تداخل دارد؛ هر دو طرف بماند.
```

## 2026-12-31 · WHO, step 3: db.caller(ctx) (09322bd49): yes with three changes
About: `02a3a7f81..09322bd49` on `claude/who-step3`, against F's rules in dd137b602; read, not run

```text
برای ۵، contract-crate و F

09322bd49: بله با تغییر. شکل همان است که F خواست و اساسش درست است. سه چیزِ کوچک پیش از ورود.

━━ سه سوراخِ F ━━
۱. conn(): نیمه (M). نگهبان هست، ولی فقط متنِ «.conn()» را می‌بیند. قلاب‌های قدیمِ record (on_created، on_updated،
   on_deleted) خودشان یک SqliteConnection به ماژول می‌دهند و Read::conn(&mut read) هم دیده نمی‌شود. ← تغییرِ الف
۲. ask: بسته (M). فقط مالِ ماژول عوض می‌شود و پرسنده همراهِ read می‌ماند. آزمون: دو مشتری، بازدیدکننده، job و
   دستهٔ بی‌نام.
۳. شمارش: بسته (M). find، find_as و count هر سه از یک جا باریک می‌شوند. list برای مشتری باریک نمی‌شود، خطا می‌دهد؛
   سخت‌تر از خواستِ F است و تعدادی لو نمی‌رود. نظرم: قبول.
   خطای کاشتهٔ F (برداشتنِ شرطِ صاحب) با همین آزمون‌ها قرمز می‌شود؛ خوانده‌ام، نکاشته‌ام.

━━ چه کسی چه می‌بیند (M) ━━
Db ِ ساده خطا · مشتری فقط ردیفِ خودش، مالِ دیگری = پیدا نشد (خواندن، تغییر، حذف؛ پیش از هر سنجشِ دیگر) ·
بازدیدکننده هیچ · کارمند و job همه · agent و کلید خطا. در ساختن و تغییرِ مشتری، kernel فیلدِ صاحب را می‌نویسد.
سنجشِ «مالِ من است؟» و نوشتن در یک transaction است؛ دو درخواستِ هم‌زمان راهی باز نمی‌کند.
create، update، delete ِ ساختهٔ kernel را بازدیدکننده و مشتری نمی‌توانند صدا بزنند. نوعِ بی CUSTOMER مثلِ امروز است.

━━ پیش از ورود ━━
الف. نگهبان: در ماژولی که CUSTOMER دارد واژه‌های sqlx و SqliteConnection هم نباشند. claude/ticket امروز هیچ‌کدام را
     ندارد، پس به آن نمی‌خورد.
ب. دستیار از درِ دیگر می‌آید: اگر چنین نوعی روی فیلدی x-agent بگذارد، kernel خودش <type>.read و <type>.find می‌سازد و
     آن‌ها از caller نمی‌گذرند؛ دستیار ردیفِ همهٔ مشتری‌ها را می‌بیند. حکمِ F «agent خطا» است. یک ensure در
     customer_checks.rs: نوعِ CUSTOMER هیچ فیلدِ x-agent ندارد، تا روزِ تصمیم. ticket امروز ندارد.
پ. Tx::update ِ کارمند و job: اگر data فیلدِ صاحب را نداشته باشد، صاحب پاک می‌شود. آن ردیف دیگر با حساب پاک نمی‌شود، در
     خروجیِ مشتری نیست، و پاسِ روزانه هم آن را نمی‌شمارد (c != ''). اگر صاحبِ دیگری بنویسد، نوشتهٔ یک مشتری پیشِ دیگری
     می‌رود. همان قاعدهٔ update ِ ساختهٔ kernel در owned بیاید: نبود یا خالی = همان قبلی بماند؛ فرق داشت = رد. ساختن آزاد.

━━ کوچک، نه شرط ━━
- RecordHook::records() بی‌نام ساخته می‌شود، پس قلابِ چنین نوعی حتی برای کارمند خطا می‌گیرد و راهی هم ندارد که نام بدهد.
  ctx را دارد: sees(self.ctx).
- خطای list به مشتری می‌گوید «db.caller(ctx) را بنویس»، با این‌که نوشته. بگوید read().records().
- ردیفِ کناری (row، rows) صاحب ندارد: ماژول اول ردیفِ اصلی را از records بگیرد، بعد کناری را. یک جمله در توضیحِ caller.

پیوستن: بعد از customer-records؛ با dev بی تداخل. با shape-change در entity/mod.rs و record_type.rs تداخل دارد: هر دو
فیلدِ RecordType (owner و changes) بماند. جملهٔ «Not for dev before the founder's yes» در پیام کهنه است: 589e2cc7b.
در پیامِ commit از هیچ اجرایی نوشته نشده؛ پیش از ورود لازم است.
```

## 2026-12-31 · The bookings ahead as a read for a page (02aafe95d): yes with one line
About: `3b9f22a29..02aafe95d` on `claude/appointments-reads-of`; read, not run

```text
برای ۵ و modular

02aafe95d: بله، گروهِ ۴، با یک خط در نگهبان.

چیزی داده می‌شود که فرمان نمی‌داد؟ نه (M).
- همان حق (booking:read) و همان پرس‌وجو. بدنهٔ فرمان به یک تابع رفته و هر دو آن را صدا می‌زنند.
- هر فیلدِ read در جوابِ فرمان هم هست. mobile و updated_at کم شده‌اند. آزمون فیلد به فیلد با فرمان مقایسه می‌کند و
  «0912» را در کلِ جواب می‌گردد.
- دستیار از فرمان نام را پوشیده می‌گیرد و این read نمی‌پوشاند. ولی این نشانی فقط برای کسی است که با نشستِ خودش وارد
  شده، پس دستیار به آن نمی‌رسد.
- وضعیت همان enum ِ record است با همان برچسب‌ها؛ نگهبان و سنجشِ شروع هر دو آن را می‌پذیرند.

پیش از ورود، یک خط:
- این فهرست نامِ بیمار را کنارِ خدمت می‌دهد، ولی در PERSONAL_FIELDS_GIVEN نیست (debt_guard.rs). نگهبان ساکت است چون
  فیلد فقط name نام دارد و PERSONAL آن واژه را ندارد. name را به PERSONAL اضافه کنید: از readهای امروز فقط این،
  دو readِ مستأجر که هستند، و licenses.finder (sector_name) و sectors ِ آن (name) را می‌گیرد. این دو آخری دربارهٔ کسی
  نیستند و با همان دلیل در فهرست نوشته شوند. اگر این زیاد است، دست‌کم همین یک خط با دلیلش نوشته شود.

کوچک، نه شرط:
- filter() مقداری را که متن نیست نبوده می‌گیرد. اگر روزی ماژولی این را با past: true بپرسد، بی‌صدا نوبت‌های پیشِ رو را
  می‌گیرد. مقدارِ غیرِ متن یا فهمیده شود یا رد.

FD-95 را دیدم: برای سرویسِ فایل، جای نشانِ «بله» را اجرای نشستِ دوم با همان جواب‌ها می‌گیرد. حرفم در ورودیِ پایین بسته است.
upcoming.rs ِ 95a043081 را که هنگامِ پیوستن جای این می‌نشیند نخوانده‌ام.
```

## 2026-12-31 · The files service leaves the kernel (d5653edfd, joined as f4165cd57): yes
About: `1e7e7560c..d5653edfd` and its join f4165cd57 on `claude/files-step-files`; read, not run

```text
برای ۵، k1، ۱۳ و F

f4165cd57، سرویسِ فایل: بله. جابه‌جایی است. core/storage/mod.rs را با crates/files/src/lib.rs خط به خط مقایسه کردم (M).

آنچه جابه‌جایی نیست، همه‌اش:
۱. سه جا Actor::job(&[]) به‌جای Actor::system(): همان بازیگر، همان نام در دفتر، بی حق (core/src/actor.rs).
۲. نامِ برنامه در log از karb_core به karb_files عوض می‌شود. پیش‌فرضِ log همه را می‌گیرد، پس چیزی گم نمی‌شود.
SQL، جدول‌ها، سهمیه‌ها، پیوندها و متنِ خطاها همان است. هیچ migration و هیچ شکلِ ذخیره‌ای عوض نشده.

آنچه در kernel ماند کوچک و درست است: قراردادِ نگه‌دارندهٔ فایل، نام و نوعِ امن، و config. packs نامِ تازه را می‌برد.
نگهبانِ «چه کسی کدام جدول را می‌نویسد» همهٔ crateها را می‌بیند، پس بیرون رفتن چیزی را پنهان نمی‌کند.

دو کوچک، نه شرط؛ دومی بهتر است همین حالا بیاید:
- kernel هنوز در end_user.rs خودش از storage_object می‌پرسد «این حساب فایل دارد؟». فقط خواندن است و امروز درست؛ در
  LEAVES.md کنارِ ردیفِ Files نوشته شود تا اگر آن جدول عوض شد فراموش نشود.
- تا دیروز این کد زیرِ karb_core بود و sdk_boundary نمی‌گذاشت ماژول به آن دست بزند. حالا crate ِ جدا است و آن نگهبان
  فقط نامِ karb_core را می‌بیند (M)، پس ماژول می‌تواند karb-files را مستقیم بردارد. هیچ ماژولی نکرده. یک سطر در
  sdk_boundary: نامِ karb_files هم در ماژول رد شود، کنارِ karb_base. karb_packs هم همین‌طور.

«برای F»: بیرون رفتن از kernel پرسشِ جدای بنیان‌گذار را می‌خواهد (FD-78). در این شاخه بله‌ی او را ننوشته‌اند؛ ۵ پیش از
ورود نشانش را بنویسد.

پیوستن: با dev بی تداخل. با WHO و customer-records فقط LEAVES.md؛ با karb-base سه فهرست (Cargo.toml، leaves_map.rs،
LEAVES.md): هر دو طرف بماند و شمرده شود. packs را این‌جا نخواندم؛ جدا بدهید اگر رأی می‌خواهد.
اجرا نشده به گفتهٔ سازنده: ۲۲ بخش و ساختِ release.
```

## 2026-12-31 · A change of shape, the door (cb59aeede): yes with changes
About: `8a76bec59..cb59aeede` on `claude/shape-change`; read, not run

```text
برای ۵، accounts و F

cb59aeede: بله با تغییر. خودِ در درست است و هیچ نوعی هنوز تغییری اعلام نکرده. دو چیز پیش از ورود، سه چیز پیش از
نخستین نوعِ واقعی.

━━ فهرستِ صبح ━━
- کلیدِ تازه که نامِ فیلدِ دیگری است: نیمه (M). اگر آن فیلد امروز در struct باشد شروع بسته می‌شود. فیلدی که در نسخه‌های
  قبل بوده و حذف شده دیده نمی‌شود؛ ردیفِ دست‌نخورده هنوز آن کلید را دارد. فقط سنجشِ ردیف‌ها آن را پیدا می‌کند.
- null: بله، یک کلید است؛ آزمون دارد.
- خطای نوشتن نامِ فیلد را می‌گوید: بله، به نامی که این برنامه می‌شناسد، بی مقدار.
- سنجشِ همهٔ ردیف‌ها پیش از نسخهٔ اول: در این سر نیست (M).
- panic: فقط همان ردیف، و فهرست تعدادش را می‌گوید (unreadable). پیامِ panic هنوز در log چاپ می‌شود.

━━ بدونِ هیچ تغییرِ اعلام‌شده، همه چیز مثلِ امروز است؟ ━━
نتیجه: بله، در همهٔ راه‌ها (M). هزینهٔ خواندن: یک نگاه به فهرستِ خالی، بی کپی. هزینهٔ نوشتن: نه.
  entity/mod.rs، append: در هر ساختن، ذخیره و حذف، before و after یک بارِ دیگر کامل کپی و مقایسه می‌شوند و بعد
  نتیجه دور ریخته می‌شود. checked_update هم before را یک بار کپی می‌کند. برای صفحهٔ بزرگ دیده می‌شود.

━━ پیش از ورود ━━
۱. همان بالا: وقتی changes خالی است append فقط یک بار safe_payload را صدا بزند و checked_update کپی نکند.
۲. Find روی کلیدِ در حالِ تغییر (records.rs، column): امروز پذیرفته می‌شود، چون فیلد در schema هست، ولی SQL فقط ردیف‌های
   یک شکل را می‌بیند. ردیف‌ها بی‌صدا از جواب، از count و از ترتیب می‌افتند. طرح (بندِ ۷) گفته رد شود. RecordType حالا
   changes را دارد: یک ensure در column، برای شرط و order، با یک آزمون.

━━ پیش از نخستین نوعِ واقعی، نه پیش از ورود ━━
۳. سنجشِ همهٔ ردیف‌ها، فقط‌خواندنی، پیش از نسخهٔ اول: رفت و برگشت، و هر ردیفی که کلیدِ «تازه» را از قبل دارد. panicِ دو
   تابع همان‌جا پیدا شود تا متنِ کسی به log نرسد.
۴. خواننده‌هایی که از کنارِ در می‌گذرند (بندِ ۶ِ طرح). آن‌ها که به هر نوعی می‌رسند:
   - pack.rs، find_seeded: ردیفِ موجود را با شکلِ pack مقایسه می‌کند؛ شکل فرق کند، همان ردیف دوباره ساخته می‌شود.
   - home.rs، خروجیِ سایت: شکلِ ذخیره‌شده را می‌دهد، نه شکلِ برنامه را.
   - changeset.rs، load_page و page_row، برای صفحه‌ها.
   - خروجیِ حسابِ مشتری در customer-records: gives به نام از data ِ خام خوانده می‌شود. هر کدام دوم وارد شد، این خواندن از
     opened بگذرد، و field و gives به فهرستِ «به نام خوانده می‌شود» اضافه شوند. وگرنه خروجیِ مشتری بی‌صدا ناقص می‌شود.
   راهِ ساده تا آن روز: نگهبانی که نوعِ دارای CHANGES را بیرون از یک فهرستِ خالی رد کند. نام هنگامی اضافه شود که این
   خواننده‌ها برای آن نوع دیده شده‌اند.
۵. دو نسخه پشتِ سرِ هم: سنجشِ shapes.txt (بندِ ۲ِ طرح) هنوز نیست. بی آن writes: true می‌تواند در همان نسخهٔ اول برود.

کوچک: مقداری که هر دو کلید را دارد و از بیرون می‌آید خطای داخلی می‌گیرد، نه خطای فیلد. opened در checked_new و
checked_update برای ورودی همان Invalid ِ may_store را بدهد. و داشبورد عددِ unreadable را هنوز نشان نمی‌دهد.

درست است و دست نخورد (M): ردیفِ ناخوانا ذخیره نمی‌شود، همان می‌ماند و پاک می‌شود؛ مُهر بعد از نوشتن و در همان
transaction؛ before همان‌طور که بود در دفتر، و changed بینِ دو مقدارِ یک شکل.

«برای F»: حلقه ۱۰۱ خط بالا رفته و نامِ Change در sdk. نظرم: نام بله. حلقه با customer-records با هم شمرده شود.
پیوستن: base قدیمی است. با dev در sdk.rs، shape_stamp.rs و architecture.rs تداخل دارد؛ در shape_stamp.rs نسخهٔ dev
بماند (triggerها را در یک write می‌سازد) و فقط write به آن اضافه شود.
```

## 2026-12-31 · A customer's records, second head (02a3a7f81): yes
About: `df2d2bbea..02a3a7f81` on `claude/customer-records`; read, not run

```text
برای ۵، contract-crate و F

02a3a7f81: بله. بعد از قدمِ ۱، تنها، وارد dev شود. هر سه تغییر نشسته (M):
الف. CUSTOMER بدونِ RETENTION_DAYS شروع را می‌بندد؛ آزمون دارد. retained_entities هم به شرطِ قبلی‌اش برگشته و پاسِ
     روزانه همچنان همهٔ این نوع‌ها را می‌بیند، چون همه مدت دارند.
ب. پاسِ روزانه روی همان write ِ پاک کردن دوباره می‌پرسد: هنوز بی‌استفاده، بی فایل، بی record. آزمونش مشتری‌ای است که
   وسطِ پاس برمی‌گردد و می‌ماند. پاک کردن به خواستِ خودِ مشتری این شرط را ندارد؛ درست است.
پ. AUDIT_VALUES با فهرستِ پذیرفته‌ها: آرایه، فیلدِ بی‌نوع و email حالا رد می‌شوند.
حلقه: ۴۳ خط به‌جای ۱۱۴، زیرِ سقفِ ۶۰ِ F. customer_checks.rs را هیچ فایلِ core به نام صدا نمی‌زند؛ app.rs سنجش را
هنگامِ شروع اجرا می‌کند. Customer در sdk همان یک نام است. با dev بی تداخل.
«برای F»: kernel ۲۶۲ خط (سقف ۲۱۰) و ردیفِ Members ۶۰ (سقف ۲۵). نظرم قبول است؛ ۲۹ خطِ آخر همان سنجشِ دوباره است.

دو کوچک، نه شرط و نه پیش از ورود:
- format ِ تاریخ پذیرفته است، ولی validatorِ recordها سنجشِ format را روشن نکرده (entity/mod.rs:330). پس String ای که
  با دست format = "date" گرفته باشد می‌تواند متن نگه دارد. امروز هیچ ماژولی چنین فیلدی ندارد. ساده‌ترین: تاریخ از
  فهرستِ پذیرفته‌ها برداشته شود تا کسی لازمش داشته باشد.
- سنجش فقط در app.rs است و TestSite ِ testkit آن را صدا نمی‌زند، با این‌که وعده می‌دهد اعلامِ بد شروع را ببندد.
  سازندهٔ ماژول خطا را دیر می‌بیند. یک سطر: registry.check_customers()? در try_new.

آزمون‌های server روی این سر در پیامِ commit نیامده؛ پیش از ورود لازم است.
```

## 2026-12-31 · The named read's `of`, joined with the record and charges reads (3b9f22a29): yes
About: `2325b88e8..3b9f22a29`; read, not run

```text
برای ۵ و modular

3b9f22a29: بله، گروهِ ۴.

سه پرسش:
۱. flatten، skip (پس skip_serializing_if هم) و r# را نگهبان رد می‌کند؟ بله (M)، rename هم؛ هم روی فیلد و هم بالای
   struct. آزمون برای هر چهار روی فیلد هست، و rename_all بالای struct.
۲. x-label ِ خالی؟ رد می‌شود، فقط‌فاصله هم؛ آزمون دارد (M).
۳. x-hidden در یک read؟ رد می‌شود و دلیلش نوشته شده: صفحه مقدار را در هر حال می‌گرفت. آزمون دارد (M).

دیگر چیزهای این فرق (M):
- readی که صفحه دارد باید of بگوید؛ gives ِ تنها شروع را می‌بندد. آزمون دارد.
- نامِ rows در شرحِ هر بخش list شده. در کدِ داشبورد هنوز کسی آن را نمی‌خواند، پس چیزی نمی‌شکند.
- چهار readِ charges: tenant در PERSONAL نشسته و دو فهرستی که نامِ مستأجر دارند جدا و با دلیل نوشته شده‌اند. تلفن
  داده نمی‌شود، فقط «دارد یا نه». نوع‌ها و دسته‌ها با خودِ دفتر سنجیده می‌شوند.
- record-reads: تلفن و متنِ بلند در فهرست بسته شروع می‌شوند، در DataTable و ListDetail؛ آزمون دارد.

یک کوچک، نه شرط (J): دو واژهٔ دیگر هم همان کار را می‌کنند و در فهرستِ نگهبان نیستند: into و remote بالای struct.
کوتاه‌ترین راه: "into =" و "remote" به همان چهار واژه اضافه شود.

هنگامِ پیوستن: با dev بی تداخل. با WHO قدمِ ۱ و site() عددِ حلقه در architecture.rs، و با WHO و karb-base جدولِ
LEAVES.md، دوباره شمرده شوند؛ یکی از دو عدد برداشته نشود.

8a76bec59 (تغییرِ شکل) را همین امروز جواب داده‌ام: بله، ورودیِ پایین‌تر در همین فایل.
```

## 2026-12-31 · A customer's records (df2d2bbea): yes with three changes before dev
About: `164f24427..df2d2bbea` on `claude/customer-records`; read, not run

```text
برای ۵، contract-crate و F

df2d2bbea: بله با تغییر. سه چیزِ کوچک پیش از ورود؛ کارِ اصلی درست است.

━━ چهار پرسش ━━
۱. همه پیدا، داده و پاک می‌شود؟ بله، برای هر نوعی که CUSTOMER دارد (M).
   - پاک کردن روی همان write ِ حساب است: یا همه یا هیچ؛ ماژولِ خاموش هم. آزمون دارد. ردیفِ کناری، نسخه‌ها و قلابِ
     حذف هم مثلِ هر حذفِ دیگر.
   - درخواستی که وسطِ کار بوده و بعد از پاک شدنِ حساب نوشته: پاسِ روزانه برش می‌دارد، چون دفتر می‌گوید آن حساب پاک
     شده. تا آن پاس، حداکثر حدودِ یک روز، ردیف هست و کارمند می‌بیندش.
   - ردیفی که دفتر دربارهٔ حسابش چیزی نمی‌گوید می‌ماند و شمرده می‌شود. درست است.
   - خروجی فقط gives را می‌دهد و نمی‌گوید فیلدِ دیگری هم هست. انتخابِ ماژول است؛ بازبین آن را ببیند.
   - آنچه پیدا نمی‌شود: ماژولی که از build رفته و برنگشته، جدولش می‌ماند. پیش از برداشتنِ چنین ماژولی دانسته شود.
۲. ردیفِ مشتریِ دیگر همراه نمی‌رود (M). شرط برابریِ کاملِ شناسه است، نامِ فیلد سنجیده شده، و شناسهٔ خالی به این‌جا
   نمی‌رسد. فیلد از فرم، create و update نوشته نمی‌شود؛ update که آن را نیاورد یا خالی بیاورد، همان قبلی را نگه
   می‌دارد. اگر ردیف بینِ خواندن و نوشتن عوض شود، نسخه نمی‌خورد و رد می‌شود.
۳. حلقه: بله، با یک فایلِ دیگر می‌شود (پایین).
۴. شکلِ ذخیره و migration: هیچ (M). فقط یک index برای نوعی که CUSTOMER بگوید، و امروز هیچ نوعی نمی‌گوید. خروجیِ
   حساب یک کلیدِ تازه دارد: records.

━━ پیش از ورود ━━
الف. CUSTOMER بدونِ RETENTION_DAYS هنوز پذیرفته می‌شود (M). این را در جوابِ a45f20c03 هم خواسته بودم. پنج جا «دادهٔ
     شخصی» را فقط از retention یا intake می‌شناسند: module/mod.rs:453 (عمومی بودن)، site/source.rs:172،
     home.rs:182، pack.rs:1998 و pack_demo.rs:356. نمونهٔ Matter در همین آزمون از هر پنج رد می‌شود. و توضیحِ
     sweep، «منتظرِ مدتِ خودش می‌ماند»، بدونِ مدت یعنی حسابِ غیرفعال تا همیشه می‌ماند. یک assert در
     customer::check و RETENTION_DAYS برای نمونه‌ها.
ب. حسابِ غیرفعال: «ردیف دارد؟» بیرون از writeِ پاک کردن پرسیده می‌شود (end_user.rs، sweep) و last_seen_at هم. اگر
     مشتری درست همان لحظه وارد شود و درخواست بفرستد، هر دو با هم پاک می‌شوند. هر دو شرط داخلِ همان write دوباره
     سنجیده شوند؛ نشد، کنار گذاشته شود. فقط برای پاسِ روزانه، نه برای پاک کردن به خواستِ خودِ مشتری.
پ. سنجشِ متنِ آزاد در AUDIT_VALUES از دو جا رد می‌شود (M): آرایهٔ متن (Vec<String>)، چون فقط «string» دیده می‌شود و
     items نه؛ و فیلدِ بی‌نوع (Value). «format» هم هر چه باشد قبول است، email هم. برعکس نوشته شود: فقط عدد،
     بله/نه، enum، const، x-ref و format ِ تاریخ پذیرفته؛ بقیه رد. کوتاه‌تر هم می‌شود.

━━ حلقه: ۱۱۴ خط بالا رفته، سقفِ F شصت بود («برای F») ━━
همان راهِ screen_read.rs: یک فایل که هیچ‌کس در core نامش را نبرد، با impl ModuleRegistry، و app.rs صدایش بزند. این‌ها
به آن بروند: customer::check با free_text (حدودِ ۴۵ خط)، customer_entities، و سنجشِ «نگه داشته نشود». در entity فقط
خودِ enum، ثابتِ CUSTOMER و قاعدهٔ دو فرمان بماند. با شمارشِ من حلقه نزدیکِ ۶۰ می‌شود.
در customer_records.rs نرود: registry نامِ retention را می‌برد و retention نامِ آن را، پس حلقه دوباره بسته می‌شود.
kernel ۲۴۲ خط بالا رفته (سقف ۲۱۰) و rowِ Members ۳۱ (سقف ۲۵): «برای F». نظرم این دو قبول است، چون سنجشِ
AUDIT_VALUES بعد از آن سقف خواسته شد.

بعد از قدمِ ۱، تنها، درست است. سازنده نوشته بقیهٔ آزمون‌های server اجرا نشده.
```

## 2026-12-31 · The pure half of a change of shape, repaired (8a76bec59): yes
About: `580b1ab39..8a76bec59` on `claude/shape-change`; read, not run

```text
برای ۵ و accounts

8a76bec59: بله، وارد شود.
- آن جفت (متنِ خالی و «بی کلید») حالا NotConverted می‌گیرد (M): convert فقط همان شکلِ خواسته‌شده را می‌پذیرد، پس
  راهی که سنجیده می‌شود همان راهی است که خواندن می‌رود. آزمونش همان مثال است. راهِ دیگری برای گم شدن نمی‌بینم.
- null یک کلید است: در توضیح و در آزمون آمده.
- panic فقط همان ردیف را می‌اندازد، نه فهرست را؛ آزمون دارد. برنامه با panic = "abort" ساخته نمی‌شود، پس گرفتنش کار
  می‌کند (M).
- «فقط به ورودی نگاه کنند، نه شناسهٔ تازه و نه ساعت» در توضیح آمده.
با dev بی تداخل. ۱۳۱ خط به‌جای ۱۲۴؛ «برای F»، نظرم قبول است.

برای نیمهٔ دوم، یک چیزِ تازه (J): panic گرفته می‌شود ولی پیامش همچنان در log چاپ می‌شود، و پیامِ بعضی panicها (مثلِ
بریدنِ متنِ فارسی از وسطِ یک حرف) خودِ متن را دارد. پس متنِ مشتری به log می‌رود. دو تابع نباید panic کنند؛ یا
آزمونی که همهٔ ردیف‌ها را پیش از انتشار می‌گذراند این را هم بگیرد، یا پیام هنگامِ این دو تابع چاپ نشود.
مانده برای همان نیمه، از قبل: کلیدِ «تازه» که قبلاً فیلدِ دیگری بوده، و سنجشِ همهٔ ردیف‌ها پیش از نسخهٔ اول.
```

## 2026-12-31 · WHO, step 1, its last head (164f24427): yes; unlogged, its last head (c7539c40c): yes
About: `8606a74fd..164f24427` on `claude/who-step1`; `62062b5bc..c7539c40c` on `claude/unlogged`; read, not run

```text
برای ۵، contract-crate و accounts

━━ (۱) «چه کسی»، قدمِ ۱، 164f24427: بله، وارد شود ━━
آنچه خواسته بودم آمده (M):
- سنجشِ شروع (addresses.rs، rights_apart): حقِ نشانیِ مشتری در نشانیِ بازدیدکننده نیست، در هیچ ماژولی، و حقِ intake
  هم نیست. خطا هر دو نشانی را می‌گوید. آزمونش با دو ماژول است.
- نمونه‌ها مشتری را از ctx.actor.customer() می‌گیرند، نه از ورودی.
- آزمونِ «هیچ چیزِ دیگر در دفتر نماند» حالا cause، changed، entity_id و revisions را هم می‌گردد.
- دو سایت با یک شناسه از هم جدا، و دفترِ قدیم بعد از همهٔ migrationها کلمه‌به‌کلمه همان: هر دو آزمون دارد.
- جابه‌جاییِ پیشوندِ end_user: به auth.rs فقط برای باز کردنِ حلقه است؛ متنِ ذخیره‌شده همان است.
کوچک، نه شرط:
- نگهبانِ «ماژول Actor نسازد» فقط «Actor {» را می‌بیند. عوض کردنِ یک نسخه («actor.sub =») همان کار را می‌کند؛ امروز در
  کدِ ماژول‌ها نیست. همان‌جا اضافه شود.
- ردِ حقِ intake آزمون ندارد؛ یک سطر.
- هنوز مانده و جایش معلوم است: AUDIT_VALUES بی متنِ آزاد برای recordِ مشتری (customer-records) و یکی شدنِ نامِ مشتری
  در بارگذاریِ فایل (قدمِ ۲).
سازنده نوشته بقیهٔ آزمون‌های server اجرا نشده؛ پیش از ورود لازم است.

━━ (۲) جدولِ بی‌رویداد، c7539c40c: بله، وارد شود ━━
هر دو خط درست نشسته (M): نامِ تکراری در یک ماژول شروع را می‌بندد و آزمون دارد؛ نگهبان همهٔ crateها و هر دو شکلِ صدا
زدن را می‌بیند. چیزی از من نمانده.
```

## 2026-12-31 · A named read's part takes a type (2325b88e8): yes, with the next commit and one line in the guard; the control room's network (2c317a9eb): yes, a move
About: `38581dc10..2325b88e8` on `claude/read-of`; `f47975323..2c317a9eb` on `claude/row-fleet-network` (#1563, the control room's network behind traits); read, not run

```text
برای ۵، modular، F و سازندهٔ اتاقِ کنترل

━━ (۱) of روی NamedRead، 2325b88e8: بله، با commitِ بعدی و یک خط در نگهبان ━━
سه پرسش:
- خواندنِ screenدار gives را رد می‌کند؟ هنوز نه (M). سازنده هم نوشته: دو خواندنِ عددهای فروش هنوز gives دارند و
  commitِ بعدی آن‌ها را برمی‌گرداند و در را می‌بندد. این دو با هم وارد شوند؛ وگرنه خواندنِ بعدی بی برچسب می‌آید و
  کسی نمی‌بیند. charges هم هفت gives دارد و باید همراهش بیاید.
- هر فیلد x-label می‌خواهد؟ بله، و نبودنش شروع را می‌بندد؛ آزمون دارد (M). ولی متنِ خالی قبول است: فقط «رشته
  است» سنجیده می‌شود. خالی هم رد شود.
- فقط فیلدِ اعلام‌شده می‌رود؟ بله (M). given فقط نام‌های schema را برمی‌دارد؛ هر چیزِ دیگری که load بدهد می‌افتد.
  لیست و object رد می‌شود، هم هنگامِ شروع و هم در جواب.

یک خط پیش از ورود، در debt_guard.rs (fields_of): نگهبان فیلدها را از متنِ struct می‌خواند و فقط rename را رد می‌کند.
- serde(flatten): فیلدهای درونی بیرون می‌روند ولی در NAMED_READS فقط نامِ بیرونی نوشته می‌شود. یک «phone» این‌طور از
  نگهبان رد می‌شود.
- r#type: نامش «#» دارد و بی‌صدا از فهرست می‌افتد.
- skip_serializing_if: فیلد در schema هست و در جواب نه؛ خواندن همان لحظه خطا می‌دهد، نه هنگامِ شروع.
هر سه کنارِ rename رد شوند: flatten، skip و r#.

کوچک:
- x-hidden پذیرفته می‌شود ولی مقدارش همچنان به مرورگر می‌رود. در خواندن معنایی ندارد؛ رد شود.
- فیلدی که نوعش enum ِ Rust است در schema به شکلِ $ref می‌آید و «not one plain value» می‌گیرد. سازندهٔ ماژول
  نمی‌فهمد چرا؛ یک جمله در توضیحِ of با راهش (schemars(inline))، چون x-labels دقیقاً برای همین‌هاست.
- GET /v1/views حالا برچسبِ فیلدها را به هر کارمندِ واردشده می‌دهد، بی سنجشِ حق. فقط کلمه است نه داده؛ مثلِ نامِ
  خواندن‌ها در امروز.
«برای F»: ۸۰ خطِ بیشتر در named_read.rs. نامِ of بله گرفته؛ نظرم دربارهٔ خط‌ها قبول است.
پیوستن: با dev بی تداخل، با fdd597ca4 (charges) فقط NAMED_READS.

━━ (۲) شبکهٔ اتاقِ کنترل، 2c317a9eb: بله ━━
چیزی به نشانیِ دیگری نمی‌رسد (M). کد را خط‌به‌خط با قبل گذاشتم:
- نشانیِ مقصد، امضا، مهلت‌ها (۳۰، ۵ و ۵ ثانیه)، «بی redirect»، «بی proxy» و سقفِ جواب‌ها همان‌اند.
- سنجشِ گواهی هنوز فقط به همان IP وصل می‌شود. پرسیدنِ نمونه هنوز سنجشِ «میزبانِ خودمان است» را پیش از صدا زدن
  دارد؛ آن در server مانده و دست نخورده.
- تنها فرق در کد: دو متدِ Transport دیگر پیش‌فرض ندارند. پس هر Transport باید خودش بگوید، و آزمونی که قبلاً ناخواسته
  DNS ِ واقعی می‌پرسید حالا نمی‌پرسد. بهتر شده.
- فهرستِ CDN از همان فایل در برنامه می‌رود و Dockerfile همان را کپی می‌کند.

فرق با حرفِ F («traitها در ماژول»): بی‌ضرر است (J). اگر در ماژول بودند، crateِ provider به ماژول وابسته می‌شد.
fleet-net فقط trait، چند نوع و کارِ خالص دارد و از karb-core فقط FleetHost و async_trait را می‌گیرد. قاعدهٔ اصلیِ F
مانده: ماژول خودش به شبکه وصل نشود، و نگهبانش آمده.

برای قدمِ بعد، نه این ورود:
- api/fleet.rs هنوز resolve را مستقیم از provider صدا می‌زند، نه از Transport. وقتی به ماژول رفت باید از trait برود.
- نگهبانِ تازه ماژولی را که karb-provider-… را در Cargo.toml بیاورد نمی‌بیند؛ همان راهِ شبکه است. یک نام به فهرست
  اضافه شود.
پیوستن: با dev و train/2 فقط خطِ members در Cargo.toml.
```

## 2026-12-31 · Four that lay waiting: the outbox pause (c40bfaab1), the content plan (f4f838be6), the disk and the pictures (837f0d8a7): yes, batch 3; the agent's door (4b6306428): yes, nothing wider than yesterday
About: each head against its own base; read, not run

```text
برای ۵، k1، mcp و accounts

(۱) c40bfaab1، مکثِ ارسال: بله، به دستهٔ ۳.
همان سری است که قبلاً جواب داده‌ام («A channel pauses after a send without an answer»، پایین‌تر در همین فایل) و از
آن وقت عوض نشده. حکم همان: بدونِ شرط. با dev بی تداخل. یک خطِ پیشنهادیِ آن‌جا، برای وقتی که ساعتِ سرور عقب برود،
هنوز می‌ارزد.

(۲) f4f838be6، برنامهٔ محتوا روی جدولِ کناری: بله، به دستهٔ ۳.
- شکلِ جدول همان است: ستون‌ها، NOT NULL و unique (post_id, channel) (M). پایگاهِ قدیمی بالا می‌آید.
- ترتیبِ سنجش‌ها، متنِ خطاها و رویدادها همان‌اند (M). هر کار یک write است.
- تنها فرقِ رفتار: لغو دیگر ساعتِ سایت را نمی‌خواند، چون لازمش ندارد؛ بهتر شده.
- با dev فقط در debt_guard.rs تداخل دارد (عدد).

(۳) 837f0d8a7، دیسک و عکس بیرون از kernel: بله، به دستهٔ ۳.
- فقط جابه‌جایی (M): جز خط‌های use و یک hex سه‌خطی که همان است، چیزی عوض نشده. امضای نشانی‌ها، مدت و جای فایل
  همان کد است؛ آزمونِ تازه هم آن‌ها را با مقدارِ ثابت نگه می‌دارد.
- قفلِ «یک عکس در هر لحظه» هنوز یکی است، چون فقط یک نسخه از karb-media در برنامه هست (M).
- karb_core::storage::media و IMAGE_TYPES از همان مسیرِ قدیم داده می‌شوند. storage::local دیگر نیست و صدازننده‌ای
  هم ندارد (M).
- با dev بی تداخل. با karb-base در سه فایلِ فهرست (Cargo.toml، leaves_map.rs، LEAVES.md)؛ هر دو سطر بمانند.

(۴) 4b6306428، درِ دستیار در kernel: بله. چیزی امروز پیشنهاد یا پذیرفته نمی‌شود که دیروز نمی‌شد (M).
- پیشنهاد: همان دو فهرست، همان شرطِ نوع، همان «بی قاعدهٔ عمومی، بی خواندن»، همان list_for با حقِ آدم.
  find_slots فقط در keyed می‌آید، نه در MCP؛ مثلِ قبل.
- پذیرفتن: هر دو در پیش از submit همان سنجش را می‌کنند. سهمِ ۱۰ تایی، سقفِ ۲۰ و قفلِ شمردن همان‌اند و قفل تا
  پایانِ ثبت می‌ماند.
- شمای ورودی از همان served_schema می‌آید و rows برای کلیدِ «منتشرشده» برداشته می‌شود.
- ساختنِ کلید تنگ‌تر شده: سنجشِ «این کلید هیچ‌وقت نمی‌تواند بخواند» حالا در خودِ فرمان است، نه فقط در یک نشانی.
  فرقش: کسی که حقِ ساختن ندارد اول ۴۰۳ می‌گیرد.
- فایل‌های ثبت‌شدهٔ آزمونِ بایت‌به‌بایت در این commit دست نخورده‌اند، و آن آزمون حالا شناسه‌ها را شماره می‌کند و آنچه
  ذخیره می‌شود را هم نگه می‌دارد. هر چهار چیزی که خواسته بودم آمده؛ خوب شده.

پیش از قدمِ ۲، نه پیش از این ورود (J): درِ kernel هنوز به صداکننده اعتماد دارد. submit نمی‌پرسد فرمان در offered
هست یا نه، و برای read و find با published_only هم خودش rows را نمی‌بندد؛ held_to_published را صداکننده باید یادش
باشد. تا وقتی فقط این دو درِ server صدایش می‌زنند درست است. روزی که ماژول صدایش زد، فراموش کردنِ یکی از این دو یعنی
دیدنِ ردیفِ منتشرنشده. هر دو داخلِ submit بیایند و همان‌جا رد کنند.

«برای F»: Db::agent().published(type) نامِ تازه‌ای است که ماژول می‌بیند. فهرستِ بسته offered، submit، waiting و
state را دارد، نه published. نظرم قبول است؛ یک سؤالِ بله/نه است و چیزی از کسی نشان نمی‌دهد.

پیوستن: با dev در debt_guard.rs و LEAVES.md. با train/2 بیشتر: آن‌جا agent از core رفته و OUR_NOTES و tool_name در
command_tools است. partial.rs حذف بماند (تغییرِ train/2 در آن فقط یک خطِ use است) و agent_door.rs از
command_tools بخواند. پس این یکی با همان دستهٔ train/2 برود، نه دستهٔ ۳ِ روی dev.
```

## 2026-12-31 · WHO, step 1 (8606a74fd): yes, with one check at the start; karb-base (5604e55d8): yes, a move and nothing else, with one guard
About: `8606a74fd` on `claude/who-step1`; `5604e55d8` on `claude/karb-base`; both against `train/2` `38581dc10`; read, not run

```text
برای ۵، contract-crate، F و سازندهٔ karb-tree

━━ (۱) «چه کسی»، قدمِ ۱، 8606a74fd: بله، با یک سنجش هنگامِ شروع ━━
شناسهٔ یک مشتری جای دیگری گرفته می‌شود؟ نه (M):
- شناسه فقط از نشستِ خودِ مشتری می‌آید (cookieِ karb_member، از پایگاه، هر بار). آنچه در نشانی یا بدنه فرستاده شود
  راهی به actor ندارد.
- کارمند: Who::Person فقط نشستِ داشبورد را می‌خواند و Who::Member فقط نشستِ مشتری را. کسی که هر دو را دارد، روی هر
  نشانی فقط یکی است. customer() هم kind را می‌سنجد و هم پیشوند را؛ شناسهٔ خالی None است.
- دستیار، کار و بازدیدکنندهٔ ناشناس: None. نشستِ تمام‌شده و حسابِ پاک‌شده: ۴۰۱، آزمون دارد.
- kind همان visitor مانده، پس هر جا که بازدیدکننده را رد می‌کرد مشتری را هم رد می‌کند. کدی که متنِ دقیقِ "visitor" را
  در actor بسنجد و با این عوض شود پیدا نکردم.

در دفتر برای مشتریِ پاک‌شده چه می‌ماند (M): end_user:<شناسه>، زمان، نامِ کار و شناسهٔ ردیف. نام و شماره نه. اگر با همان
شماره دوباره بیاید شناسهٔ تازه می‌گیرد، پس دو حساب به هم وصل نمی‌شوند. دو سوراخِ کوچک:
- متنِ آدم فقط وقتی به دفتر می‌رود که ماژول آن فیلد را در AUDIT_VALUES بگذارد. پیش‌فرض بسته است، ولی برای recordِ
  مشتری قفل نیست. در customer::check (customer-records) بیاید: AUDIT_VALUES چنین نوعی فیلدِ متنِ آزاد نداشته باشد.
- آزمونِ «هیچ چیزِ دیگر» فقط actor، before و after را می‌گردد. cause، changed، entity_id و جدولِ revisions هم
  در همان آزمون بیایند.
درخواستی که پیش از پاک شدنِ حساب شروع شده و بعد از آن تمام شود، هنوز می‌نویسد. دفتر فقط شناسه دارد؛ خودِ ردیف را
پاسِ روزانهٔ customer-records باید بردارد. پس تیکتِ واقعی پیش از آن باز نشود.

پرسش: «برای مشتری» اعلام شود یا ماژول بپرسد؟
contract-crate دربارهٔ کدِ امروز درست می‌گوید: kernel نمی‌داند (M). فرمانی که Visitor را می‌پذیرد، ناشناس را هم
می‌پذیرد، به شرطی که نشانیِ دیگری همان حق را به ناشناس بدهد. ولی kernel می‌تواند، بی نامِ تازه:
    هنگامِ شروع: حقی که یک نشانیِ Who::Member نام برده، در هیچ نشانیِ Who::Visitor نباشد، در هیچ ماژولی، و
    حقِ intake هم نباشد. وگرنه شروع بایستد و هر دو نشانی را بگوید.
چون actorِ بازدیدکننده فقط همان حقِ نشانی‌اش را دارد، با این سنجش هیچ ناشناسی به آن فرمان نمی‌رسد. کارمند و دستیار و
کار را هم CALLERS = [Visitor] رد می‌کند. فراموش کردنِ customer() دیگر در را باز نمی‌کند. حدودِ ۱۰ خط، جایش کنارِ
بقیهٔ سنجش‌های addresses.rs؛ آزمونش دو نشانی با یک حق. این شرطِ ورود است.
نامِ Caller::Member در docs/who-may-call.md از قبل جا دارد («فقط بازدیدکننده‌ای که وارد شده»). تمیزتر است، ولی
نامِ sdk است: «برای F». نظرم: حالا سنجش، نام وقتی دومین ماژول خواست.

کوچک:
- نمونهٔ theirs.see شناسهٔ مشتری را از ورودی می‌گیرد. از امروز راهِ درست ctx.actor.customer() است؛ همان نمونه
  عوض شود، چون بقیه از آن کپی می‌کنند.
- همان آدم در بارگذاریِ فایل هنوز subject:<شناسه> نوشته می‌شود (api/storage.rs:228)، نه end_user:. خطری ندارد، ولی
  دفتر اصلاح نمی‌شود؛ هر چه زودتر یکی شود بهتر است. قدمِ ۲ جای آن است.
- ماژول می‌تواند Actor را با دست بسازد (فیلدهایش باز است). امروز در کدِ ماژول‌ها فقط آزمون‌ها این کار را می‌کنند.
  یک خط نگهبان: «Actor {» در src ماژول‌ها، بیرون از آزمون، نباشد.
- هنوز به گفتهٔ سازنده آزمون‌های kernel، نگهبان‌ها و clippy روی این سر اجرا نشده.

━━ (۲) karb-base، 5604e55d8: بله ━━
- فقط جابه‌جایی: بله (M). text.rs بایت‌به‌بایت همان است. validate.rs جز pub(crate) به pub همان. FieldErrors و دو
  تابعِ hash هم کلمه‌به‌کلمه. نامِ نوع‌ها و خروجیِ hash عوض نشده، پس هیچ چیزِ ذخیره‌شده‌ای فرق نمی‌کند.
- مسیرهای قدیم: همه هست (M). text عمومی، validate و hash داخلی، FieldErrors از همان command_error. هیچ صدازننده‌ای
  در commit عوض نشده.
- CommandError در kernel مانده (M). sqlx و karb-core در آن نیست (M).
- برش کوچک است: ۱۹۸ خط و هیچ‌کدام مالِ درخت نیست.
- با 8606a74fd و dev بی تداخل؛ با 62062b5bc در چهار فایل (train/2 جلوتر است، نه از این تغییر).
پیش از ورود یا با درخت، سه خط:
الف. anyhow در Cargo.toml آن هست و هیچ‌جای کدش به کار نرفته (M). برود.
ب. قاعدهٔ «نه sqlx، نه karb-core» فقط یک توضیح است. karb-look برای همین look_crate.rs دارد؛ همان سنجشِ
   وابستگی‌ها برای base هم بیاید: فقط همین پنج کتابخانه و هیچ «karb_».
پ. نگهبانِ مرزِ ماژول فقط «karb_core» را می‌بیند (sdk_boundary.rs). ماژول حالا می‌تواند karb_base را مستقیم بخواهد و از
   sdk رد نشود. «karb_base» هم همان‌جا رد شود. نگهبانِ نامِ صنف‌ها (f21) هم پوشهٔ base را بگردد.

(accounts و of را وقتی push شد می‌خوانم؛ سرِ claude/shape-change هنوز 580b1ab39 است.)
```

## 2026-12-31 · Side calls checked against the start's declaration (62062b5bc): yes, into batch 3; the pure half of a change of shape (580b1ab39): yes with one repair, a loss does pass the round trip today
About: `033434958..62062b5bc` on `claude/unlogged`; `f47975323..580b1ab39` on `claude/shape-change`, with the design `2ed961bd1`. The first was read, not run. Of the second, the one file `shape_change.rs` was compiled alone outside the repository and called with made-up rows; the repository's own tests were not run

```text
برای ۵ و accounts

━━ (۱) 62062b5bc: بله، به دستهٔ ۳ برود ━━
- درست است (M). هر شش کارِ جدولِ کناری اول اعلامِ هنگامِ شروع را پیدا می‌کند و کلید، ستون، نوع و unlogged را از همان
  می‌گیرد. از مقداری که ماژول می‌دهد فقط نام خوانده می‌شود. پس ماژول نمی‌تواند با تعریفِ شُل‌تر متنِ آزاد بنویسد.
- کُندی: نه به‌اندازه‌ای که مهم باشد (J). هر db.read حالا به‌جای چند نام، چند تعریفِ کوچک را کپی می‌کند؛ در برابرِ
  باز کردنِ خواندنِ پایگاه ناچیز است.
- هر دو آزمونی که خواستم هست: trigger، و جدولِ عادی کنارِ unlogged. فهرستِ بسته هم هست و خالی است.
- با dev بی تداخل؛ با 62a7f5368 و a322dda41 فقط در debt_guard.rs.
کوچک، نه شرط:
- یک نام دو بار در یک ماژول اعلام شود: اولی بی‌صدا می‌برد. یک ensure هنگامِ شروع.
- نگهبان دنبالِ «.unlogged(» می‌گردد؛ «SideTable::unlogged(» را نمی‌بیند، و crateهای بیرون از modules و server را
  هم نه (karb-public). دنبالِ «unlogged(» بگردد.

━━ (۲) نیمهٔ خالصِ تغییرِ شکل، 580b1ab39: بله با یک ترمیم ━━
گم شدن از رفت و برگشت رد می‌شود؟ امروز بله، از یک جا (دیدم، با اجرای همان فایل):
convert خروجیِ «هیچ‌کدام» (Neither) را هم می‌پذیرد. فرض: up متنِ خالی را به «بی کلید» تبدیل کند و down نبودنِ
کلید را به متنِ خالی.
    {"kind":"x","body":""}  ← نسخهٔ دوم می‌خواند: {"kind":"x"}   رفت و برگشت: قبول
    check_write            ← قبول، ذخیره می‌شود
    نسخهٔ اول می‌خواند       ← {"kind":"x"}   body نیست
سنجش down را مستقیم صدا می‌زند، ولی خواندنِ واقعی برای «هیچ‌کدام» down را صدا نمی‌زند. پس سنجش راهی را می‌رود که
هیچ‌وقت رفته نمی‌شود، و دو ردیفِ متفاوت یکی می‌شوند.
ترمیم، یک شرط در convert: فقط s == want، بی «یا Neither». آزمون: همین up و down، NotConverted بگیرد. هیچ‌یک از
آزمون‌های امروز به آن تکیه ندارد (M). کلیدِ اختیاریِ خالی شکلِ خودش را داشته باشد (مثلِ parts: []، یا parts: null).
با این شرط راهِ دیگری برای گم شدن ندیدم: برابریِ کاملِ ردیف یعنی چیزی از آن کم نشده، کلیدهای دیگر جدا سنجیده
می‌شوند، و عددِ ۱ با ۱٫۰ برابر گرفته نمی‌شود.

ردیفی غلط شناخته می‌شود؟ در خودِ این فایل نه (M): هر دو، هیچ‌کدام، زنجیره از هر دو سر، و ردیفی که کلیدِ شکلِ اول و
سوم را با هم دارد، همه یا درست‌اند یا رد. ولی دو چیز را این نیمه نمی‌تواند ببیند و نیمهٔ دوم باید بگیرد:
الف. کلیدِ «تازه» که قبلاً نامِ فیلدِ دیگری بوده. ردیفِ قدیمی با همان کلید «تازه» شناخته می‌شود، یا اگر body هم
   دارد خوانده نمی‌شود. declared فقط خودِ زنجیره را می‌بیند. هنگامِ شروع با schema هم سنجیده شود: در نسخهٔ اول
   schema کلیدهای old را دارد و new را نه؛ در دومی برعکس. و در فهرستِ انتشارها (shapes.txt) کلیدِ new هیچ‌وقت در
   آن نوع نبوده باشد.
ب. null یک کلید است. «parts: null» کنارِ body یعنی «هر دو» و خوانده نمی‌شود؛ «body: null» یعنی قدیمی و up باید
   null را بفهمد (نمونهٔ طرح نمی‌فهمد). فیلدِ Option در Rust معمولاً null می‌نویسد، پس این پیش می‌آید. در توضیحِ
   Change نوشته شود و یک آزمون داشته باشد. نظرم: null مثلِ نبودن حساب نشود؛ همین سخت‌گیری بماند.

برای نیمهٔ دوم، از حالا (J):
- check_write در نسخهٔ اول هم ردیفی را که رفت و برگشتش درست نیست رد می‌کند (M). یعنی صاحبِ سایت چیزی را که دیروز
  ذخیره می‌شد، از نسخهٔ اول نمی‌تواند ذخیره کند. درست است که زود معلوم شود، ولی خطا باید فیلد را بگوید، و سنجشِ همهٔ
  ردیف‌ها (بندِ ۵ِ طرح، پیش از نسخهٔ دوم) پیش از نسخهٔ اول هم اجرا شود.
- up که شناسه یا ساعتِ تازه بسازد: خواندنش قبول می‌شود و هر بار مقدارِ دیگری می‌دهد، ولی دیگر هیچ‌وقت ذخیره
  نمی‌شود (دیدم). چیزی گم نمی‌شود؛ در توضیح بیاید که دو تابع فقط به ورودی نگاه کنند.
- panic در up یا down نباید فهرستِ همهٔ ردیف‌ها را بیندازد؛ در گرفته شود و همان ردیف «ناخوانا» حساب شود.
- هر خواندن دو تبدیل و دو کپی دارد. با چند هزار ردیف اندازه گرفته شود.
۱۲۴ خط و pub بودنِ shape_change در lib.rs: «برای F»؛ نامِ sdk نیست. نظرم قبول است.
```

## 2026-12-31 · A time limit for a request's body (963d6d7fa): yes, one line to put right; the report's timer test (731a3f418): yes, one short test beside it
About: `f47975323..963d6d7fa` on `claude/body-time-limit`; `529f19ab6..731a3f418` on `claude/report-frame`; read, not run

```text
برای ۵، 13 و سازندهٔ claude/report-frame

━━ (۱) مهلتِ رسیدنِ درخواست، 963d6d7fa: بله ━━
۱. فرستندهٔ درستِ کُند رد می‌شود؟ نه (M). هر ۸ کیلوبایت که برسد یک ثانیه اضافه می‌کند و سکوتِ تا ۳۰ ثانیه پذیرفته
   است. داده‌ای که رسیده همیشه پیش از ساعت خوانده می‌شود. آزمون روی socketِ واقعی است.
   ولی جملهٔ صفحه، «۱۰ مگابایت ۲۲ دقیقه وقت دارد»، برای مسیرِ بارگذاریِ کوچک (/v1/storage/small) درست نیست: آن‌جا
   مهلتِ قدیمیِ خودش می‌ماند، ۲۰ ثانیه سکوت و ۱۲۰ ثانیه در کل، یعنی حدودِ ۹۰ کیلوبایت در ثانیه. از امروز بدتر
   نشده. جمله اصلاح شود: این عدد مالِ بارگذاریِ تکه‌تکه است.
۲. همهٔ نشانی‌ها: بله (M). بیرونی‌ترین لایهٔ build_app_with است، پس server، ماژول‌ها، قدیم و جدید، و هر نشانی که
   بعد اضافه شود. بارگذاریِ تکه‌ای (storage.rs، local_part) که تا امروز هیچ مهلتی نداشت هم حالا دارد.
   برنامه‌های جدا (karb-hub و karb-agent) از این لایه نمی‌گذرند؛ در صفحه گفته شود.
۳. کدِ ماژول اجرا نمی‌شود: درست (M). بدنه پیش از کارِ اصلی کامل خوانده می‌شود و خطایش به همان‌جا می‌رسد. همهٔ
   جاهایی را که خودشان بدنه می‌خوانند گشتم؛ هیچ‌کدام خطا را «بدنهٔ خالی» نمی‌گیرد که کار را ادامه بدهد.
   جواب همیشه 408 است، حتی اگر آن نشانی خطا را به شکلِ خودش گفته باشد (مثلِ درِ MCP).
۴. یک بایت در هر ۲۹ ثانیه: نگه نمی‌دارد (M). مهلتِ کل با چند بایت بزرگ نمی‌شود؛ اتصال حدودِ ثانیهٔ ۳۰ بسته
   می‌شود. بیشترین زمان با اندازهٔ مجازِ همان نشانی بسته است: فرمِ ۶۴ کیلوبایتی ۳۸ ثانیه.

یک خط، پیش از ورود: توضیحِ بالای فایل و صفحه می‌گویند ساعت فقط وقتی می‌رود که server منتظرِ فرستنده است. کد این
نیست (M): پایان = لحظهٔ اولین خواندن + ۳۰ ثانیه + سهمِ دریافت‌شده، پس وقتی که خودِ server صرف کرده هم حساب می‌شود.
امروز اثری ندارد، چون همهٔ خواننده‌ها یک‌نفس می‌خوانند. ولی اولین جایی که تکه‌ای بخواند و وسطش بنویسد، فرستندهٔ
تند را با اولین مکث قطع می‌کند. یا زمانِ انتظار جمع زده شود (یک Duration به‌جای first)، یا همان دو جمله راست
شوند. نظرم اولی است.

━━ (۲) ساعتِ گزارشِ زنده، 731a3f418: بله ━━
آزمونِ متنی به‌تنهایی از یک طرف ضعیف‌تر شده و از یک طرف قوی‌تر (M):
- سندی که follow می‌گوید: قوی‌تر. باید با همان میزبان کشیده شود، و خودِ رفتار هم در bazdid.test.ts اجرا می‌شود:
  هر ۱۵ ثانیه، همان فاصله بعد از خطا، ایستادن وقتی صفحه دیده نمی‌شود، و زیرِ پنجرهٔ تأیید عوض نشدن.
- سندی که follow نمی‌گوید: ضعیف‌تر. قبلاً ساعت در صفحه‌اش یعنی قرمز. حالا ساعت در میزبانِ مشترک است؛ اگر روزی
  شرطِ «if (!document_.follow)» برداشته شود، هر چهار گزارش مدام می‌پرسند و هیچ آزمونی نمی‌بیند.
یک آزمونِ کوتاه آن را می‌بندد: صفحهٔ کلیک‌ها کشیده شود، ۶۰ ثانیه جلو برود، api یک بار صدا شده باشد. با این، از
قبل قوی‌تر است. پیش از ورود بیاید؛ چند خط است.

کوچک، در همان فایل:
- بازگشت به صفحه بی سنجشِ پنجرهٔ تأیید می‌پرسد (ask() اول). شرطِ F «زیرِ دستِ آدم عوض نشود» آن‌جا هم باشد.
- range داخلِ ask دنبال نمی‌شود، پس سندی که هم follow و هم بازه دارد بعد از عوض شدنِ بازه تا ۱۵ ثانیه عددِ قبلی را
  نشان می‌دهد. گزارشِ زنده بازه ندارد؛ برای بعدی، مثلِ شاخهٔ بالایی «const now = range» پیش از آن بیاید.

منتظرم: تغییرِ شکل و «چه کسی».
```

## 2026-12-31 · A side table whose writes need no event (033434958): yes, with one closed list; no way around the count found
About: `eab7d2155` and `033434958` on `claude/unlogged`, against dev `f47975323`; read, not run; how SQLite counts was tried in a bare SQLite 3.55, outside the repository

```text
برای ۵، accounts و mcp
033434958: بله، با یک شرطِ کوچک: فهرستِ بستهٔ جدول‌های unlogged. راهی برای دور زدنِ شمارش پیدا نکردم.

چرا شمارش درست است (M، module_db.rs، count و commit):
total_changes همهٔ تغییرهای آن اتصال را می‌شمارد و فقط بالا می‌رود. unlogged فقط عددی را اضافه می‌کند که خودِ همان
دستورِ kernel عوض کرده. پس هر چیزِ دیگری کنارش باشد، total بزرگ‌تر می‌ماند و commit رد می‌شود.

راه‌هایی که گشتم:
- دو دستور، یکی با conn: conn شمرده می‌شود و به unlogged نمی‌رسد؛ رد. روی خودِ جدولِ unlogged هم رد.
- trigger که جای دیگری بنویسد: total دو بالا می‌رود و عددِ دستور یک است؛ رد. حذفِ زنجیره‌ایِ کلیدِ خارجی: همین.
- trigger که ردیف را نادیده بگیرد، شرطی که به ردیفی نمی‌خورد، یا ردیفِ تکراری: هر دو عدد صفر؛ چیزی هم عوض نشده.
- مقدارِ همان مقدار: هر دو یک.
- savepoint و برگشت: هر دو عدد می‌مانند؛ جا برای نوشتنِ دیگر باز نمی‌شود.
- ساختنِ یک record که وسطش خطا بدهد و خطا نادیده گرفته شود: total مانده و رویداد نیست؛ رد.
- SideTable ساختگی با .unlogged هنگامِ نوشتن: نام از آنچه هنگامِ شروع اعلام شده خوانده می‌شود؛ آزمون دارد.
- db.write دیگری در میانِ کار: transaction ِ خودش است و جدا سنجیده می‌شود.
- پیام یا job در همان write (صف‌ها جدولِ خودشان را دارند): شمرده می‌شود؛ بدونِ رویداد رد. درست است.
آنچه نه شمرده می‌شود و نه امروز شمرده می‌شد: DROP یا CREATE با conn، و COMMIT خام با conn. این تغییر بازشان نکرده.
یک record با رویدادِ خودش کنارِ claim قبول می‌شود، مثلِ امروز.

شرط، پیش از ورود: تنها راهِ واقعی خودِ اعلام است.
هر ماژول می‌تواند جدولی را که امروز با SQL ساخته، حتی دفترِ پول، با SideTable و .unlogged دوباره اعلام کند. agrees
فقط ستون‌ها را می‌سنجد و Column::Machine هر متنی را می‌پذیرد. جدولِ ماژولِ دیگر، kernel یا یک record نمی‌شود (M).
پس مثلِ NAMED_READS یک فهرست در debt_guard.rs: نامِ هر جدولِ unlogged با دلیلش؛ سطرِ تازه یعنی کسی دیده است.
امروز خالی است. حدودِ ۱۵ خط در test و هیچ در kernel.

دو آزمونِ کوتاه، در همان side_table.rs (الان فقط conn روی جدولِ دیگر سنجیده شده):
- trigger روی جدولِ unlogged که جای دیگری می‌نویسد: رد. کلِ درستی روی همین فرقِ دو شمارش ایستاده.
- یک جدولِ کناریِ عادی کنارِ unlogged: رد. این حرفِ خودِ F است.

Find::empty: درست است (M). ردیفِ بی فیلد و null هر دو؛ متنِ خالی نه. مقدارش از فهرستِ bind بیرون می‌ماند، پس
ترتیبِ «?»ها به هم نمی‌خورد. به‌تنهایی هم شرط حساب می‌شود: drop_rows با فقط empty همهٔ نیمه‌کاره‌ها را پاک می‌کند.
در claim حتماً key_id و idempotency_key هم باشد.

برای mcp، قدمِ ۳:
- mcp_api_idempotency بله، unlogged. mcp_api_request (کدام کلید کدام پیشنهاد را داده) هم تنها نوشته می‌شود و رویداد
  ندارد؛ یا unlogged شود یا در writeِ همان claim بیاید.
- «آخرین استفاده» در mcp_key هم بی رویداد است و جدولِ SQL است. تا وقتی از pool نوشته می‌شود کاری ندارد؛ در Tx
  رد می‌شود. پیش از جابه‌جایی جایش معلوم شود.

هنگامِ پیوستن (merge آزمایشیِ git): با dev بی تداخل. با 6e3c732c6 و 62a7f5368 در architecture.rs، و با a322dda41 و
62a7f5368 در debt_guard.rs: همه عددند، دوباره شمرده شوند. ۴۸ خط و ۵ خط در حلقه: با کد می‌خواند.
«برای F»: unlogged و empty نام‌های خودِ F هستند؛ چیزِ تازه‌ای نیست.
```

## 2026-12-31 · entities.list and entities.row (6e3c732c6): yes, one thing before the first page that holds a phone; site()'s new facts (62a7f5368): yes with F's two; the reads of charges (fdd597ca4): yes
About: `9160c4f13..6e3c732c6`, `62a7f5368`, `fdd597ca4`; read, not run

```text
برای ۵، modular، cell-design، provision-fixes و سازندهٔ charges

━━ (۱) entities.list و entities.row، 6e3c732c6: بله ━━
یازده صفحه می‌توانند رویش شروع شوند. یک شرط برای صفحه‌هایی که تلفن دارند (بندِ ۲).

۱. دستیار entities.* را بگوید: نه، در هیچ‌کدام از سه جا (M).
   - data-table: offer فقط daftar.browse است و bind_check برای دستیار همان یک نام را می‌پذیرد.
   - list-detail و entity-form: پیشنهاد نمی‌شوند، پس کلِ گره رد می‌شود.
   - در catalogue هم نامش نیست؛ offers() نامِ پیشنهاد را به‌جای "records" می‌گذارد.
   - جوابِ ذخیره‌شدهٔ قدیمی هنگامِ خواندن با سنجشِ امروز دوباره سنجیده می‌شود (answer.rs:320).
   - offer که read را فراموش کند، یا readی با شکلِ دیگر بگوید، شروع را می‌بندد. هر سه آزمون دارد.
۲. تلفن به آدمِ تازه: نه (M). route همان است و همان <type>:read را می‌خواهد؛ هر که امروز ردیف را باز می‌کند
   تلفن را می‌بیند.
   ولی جای تازه: بله (M). فهرستِ امروزِ /e/[type] فقط عنوان، ارجاع‌ها، وضعیت و زمان را نشان می‌دهد. columnsOf
   همهٔ فیلدهای پیدا را ستون می‌کند، تلفن و یادداشت هم، و data-table راهی ندارد که سند ستون‌ها را بگوید. پس
   فهرستِ مشتری‌ها روی صفحهٔ باز، تلفنِ همه را یک‌جا نشان می‌دهد.
   پیش از اولین صفحهٔ دارای تلفن: فیلدِ تلفن و متنِ بلند در فهرست پنهان شروع شوند و آدم خودش از «ستون‌ها»
   بازشان کند. جا: columnsOf در recordReads.ts. صفحهٔ دسته‌های فروشگاه منتظرِ این نماند.
   و یک قاعده: صفحه‌ای که امروز از daftar.browse می‌خواند به entities.* عوض نشود. آن‌جا مقدار پوشیده است و باز
   کردنش حقِ جدا می‌خواهد.
۳. ماژولِ خاموش: مثلِ امروز (M). صفحه اول خودِ route را می‌پرسد و جوابِ همان را می‌گوید. اگر وسطِ کار خاموش شد،
   بارِ بعدی رد می‌شود. اشتراکِ تمام‌شده: خواندن باز، نوشتن نه.

کوچک، نه شرط:
- where.q با تایپِ آدم در جست‌وجو کنار می‌رود (search || fixed)، مثلِ daftar. پس هیچ سندی با آن فهرست را «محدود»
  نکند؛ در توضیحِ read نوشته شود.
- فیلدی که ذخیره نشده با مقدارِ پیش‌فرض نشان داده می‌شود، در تاریخچه هم. در تاریخچه این حرفی است که آن روز زده
  نشده؛ آن‌جا خالی بماند.
- "records" هم فهرست را می‌پذیرد هم یک ردیف را، پس data-table با entities.row از سنجش رد می‌شود. یک سنجش در
  testِ screens.rs بس است.
- ۱۲ خط بیشتر در حلقه: با کد می‌خواند.

━━ (۲) site()، 62a7f5368: بله، با همان دو چیزِ F ━━
- نام: خالی، پیش‌فرض و خراب هر سه None (M). نشانی و نمونه از server و برای هر فایلِ پایگاه جدا؛ دو سایت در یک
  process همدیگر را نمی‌بینند و آزمون دارد. زبان‌های آماده با همان چیزی که سمتِ عمومی می‌دهد سنجیده شده.
- هیچ‌کدام شخصی یا راز نیست. فهرستِ HOSTS فقط متن نگه می‌دارد و حلقه نمی‌سازد.
- ادغام با settings-group درست است: کشور یا ساعتِ خراب فقط همان را که پرسیده خراب می‌کند (M).
- نامِ خالیِ پایگاه: hand_over_site چیزی ننویسد و خواندن هم سراغش نرود؛ یک آزمون با دو پایگاهِ حافظه‌ای.
- یک اندازه پیش از ورودِ مصرف‌کنندهٔ پرتکرار (J): هر site() حالا برای هر صفحهٔ ترجمه‌شده کلِ متنِ صفحه را باز
  می‌کند تا «home» را پیدا کند، و leads و نوبت site() را وسطِ نوشتن می‌پرسند. سایتِ یک‌زبانه چیزی نمی‌دهد. با
  ۲۰۰ صفحه و دو زبان اندازه بگیرید؛ اگر بیش از یکی دو میلی‌ثانیه شد، شرطِ نامِ سایت و منو پیش از باز کردنِ صفحه
  بیاید. سمتِ عمومی همین کار را وقتی زبانِ دومی نیست اصلاً نمی‌کند.

━━ (۳) خواندن‌های charges، fdd597ca4: بله ━━
- حق: هر چهار خواندن charges_ledger:read، همان حقِ فرمانِ خودش (M). دستیار و کلید راهی به این در ندارند.
- جمع‌ها: SQL کلمه‌به‌کلمه همان است و فرمان و خواندن یک تابع را صدا می‌زنند (M). جمع‌ها جدا از فهرستِ ۵۰۰ تایی
  شمرده می‌شوند، پس با بیشتر از ۵۰۰ سطر هم درست‌اند. «بدهی» مثلِ امروز همهٔ ماه‌هاست، نه فقط آن ماه.
- اجاره‌های رو به پایان: ۶۰ روزِ پیش‌فرض، سقفِ یک سال، روز در ساعتِ سایت، روزِ آخر هم داخل. مثلِ قبل.
- تلفنِ مستأجر بیرون نمی‌رود، فقط «دارد یا نه»؛ آزمون هم دارد.
- یک خط در همان نگهبان: واژهٔ tenant به PERSONAL اضافه شود (debt_guard.rs؛ نام‌ها از «_» بریده می‌شوند). امروز charges.leases_ending نامِ آدم را می‌دهد و در
  فهرستِ «دربارهٔ آدم» نیست؛ فقط در پیامِ commit گفته شده. شرطِ ورود نیست، ولی خواندنِ بعدی همین‌طور رد می‌شود.

هر سه: آزمونِ کامل پیش از ورود لازم است؛ سازنده‌ها نوشته‌اند همه را اجرا نکرده‌اند.
منتظرم: تغییرِ شکل (accounts) و «چه کسی» (contract-crate).
```

## 2026-12-31 · The module's read listed by the server (147a9f0f8): yes; the byte test of the two key doors (72fe8a9d4): yes with changes, before it is closed for good
About: `39c318c38..147a9f0f8` on `claude/dashboard-sales-numbers`; `72fe8a9d4` on `claude/tender-tesla-k25k7k-key-bytes`; read, not run

```text
برای ۵، cell-spec و mcp
(۱) 147a9f0f8: بله. (۲) 72fe8a9d4: بله با تغییر؛ چهار چیز پیش از ورود، چون بعد از آن دست نمی‌خورد.

━━ (۱) خواندنِ dashboard ━━
- حقِ ساختگی شروع را می‌بندد: بله (M). check_waiting_rights حالا reads.checked را صدا می‌زند و app.rs آن را پس از
  آخرین فرمان می‌خواند، پیش از فهرست شدن. آزمونش مانده.
- اعلامِ دوم سنجیده می‌شود: بله (M). server برای هر خواندن register_read را صدا می‌زند و آن ناهمسان را رد می‌کند.
  ولی آزمونش در این commit برداشته شد و جای دیگری هم ندارد. یک خط در core/tests/view.rs برگردد: همان نام با
  permissionِ دیگر is_err. شرطِ ورود نیست.
- ترتیبِ در، ۴۰۴، no-store و policy دست نخورده. راهِ تازه‌ای به صفحه‌ساز از kernel نیست؛ درست‌تر از قبل است.
- با train/b2 فقط LEAVES.md تداخل دارد. LINES_IN_A_CIRCLE در هر دو طرف ۱۸٬۰۵۰ است ولی از دو تغییرِ جدا؛ git
  بی‌صدا همان را نگه می‌دارد و عدد کم می‌آید. هنگامِ پیوستن دوباره شمرده شود.
- «برای F»: ۸۲ خط در core، سقفش ۴۰ بود. نظرم قبول است؛ بیشترِ افزوده برای جدا ماندن از صفحه‌ساز است.

━━ (۲) آزمونِ دو درِ کلید: چه را نمی‌بیند؟ ━━
خوب است: ۴۰۱، ماژولِ خاموش، پس‌گرفته، بدنهٔ خراب، حقِ گم‌شده میانِ دو درخواست در هر دو در، سهمِ هر کلید،
یک شمارندهٔ مشترک برای دو در. چهار چیزِ لازم:

الف. اجرا نمی‌شود (M). فایل فقط با feature mcp ساخته می‌شود و آن در build پیش‌فرض نیست. mac-check و ابر هم
   فهرستِ آزمون‌های mcp را از همان خطِ ci.yml می‌خوانند. اگر آن خط بیرون برود، هیچ‌جا اجرا نمی‌شود و چیزی را
   نمی‌بیند. راهِ بی دست زدن به ci.yml: فایل به یک زیرپوشه برود و api_keyed.rs، که در فهرست هست، آن را با
   #[path] mod بیاورد.
ب. همهٔ شناسه‌ها یک <id> می‌شوند (M). پس «repeated»، «repeated after it was accepted» و «the same change again»
   با پیشنهادِ تازه هم سبز می‌مانند. مهم‌ترینش دومی است: اگر تکرار بعد از پذیرفته شدن یک بارِ دیگر ثبت شود، جواب
   همان 202 <id> است و api_keyed هم این را نمی‌سنجد. همین‌طور status_url که به پیشنهادِ دیگری اشاره کند.
   ترمیم: شناسه‌ها به ترتیبِ دیده شدن شماره بگیرند، <id 1>، <id 2>؛ یک map در T. همهٔ این‌ها با هم دیده می‌شود.
   زمان‌ها: در هیچ‌کدام از هفت فایل <time> نیست؛ آن جایگزینی برداشته شود تا زمانی که روزی اضافه شد دیده شود.
   retry-after: هر عددی <seconds> می‌شود، صفر هم. ۱ تا ۶۰ بودنش assert شود.
پ. چهار حالتی که جابه‌جایی راحت خراب می‌کند و ثبت نشده:
   ۱. تماس‌گیرنده وسطِ کار قطع می‌کند. امروز کار در tokio::spawn تا آخر می‌رود (keyed.rs، run)؛ در Addressِ ماژول
      این راحت گم می‌شود و پیشنهاد بی صاحب می‌ماند. درخواست یک بار poll و رها شود، بعد هر دو ردیفِ proposal و
      mcp_api_request باشند. هیچ آزمونی امروز این را ندارد.
   ۲. نوعِ پنهان، هنگامِ صدا زدن. فهرستِ ابزارها ثبت است، ولی صدا زدن سنجشِ جدا دارد. ثبت شود: کلیدِ محدود به
      shop_product که faq_item__create را صدا می‌زند، و کلیدِ برنامه که فرمانِ موجودی را می‌خواهد که به او داده
      نشده (faq_item.create). settings.update کافی نیست؛ آن برای هیچ کلیدی نیست.
   ۳. cookieِ مدیر بدونِ کلید، روی هر چهار نشانی: ۴۰۱. وقتی Who::Key کنارِ Who::Person می‌نشیند، قاطی شدنِ این دو
      محتمل‌ترین خطاست. و برعکس: کلید روی دو نشانیِ صفحهٔ کلیدها.
   ۴. صاحبِ کلید غیرفعال شد (users.active = 0)، و کلیدِ تاریخ‌گذشته: هر دو روی هر چهار نشانی. امروز ۴۰۱.
ت. آنچه در جواب نیست ولی باید بماند. در پایانِ programs و mcp این هم ثبت شود: ردیف‌های proposal (origin، key،
   summary، provenance) و causeِ رویدادها، با شناسه‌های شماره‌دار. اگر origin یا cause عوض شود جوابِ در همان است،
   ولی صاحبِ سایت دیگر نمی‌بیند کدام کلید بوده، و سقفِ انتظار هم از origin می‌آید.

کوچک، اگر همان وقت شد (J):
- کلیدِ unpublished فقط در فهرست و توضیح دیده می‌شود؛ یک find با rows: all از هر دو در.
- پس از پر شدنِ دقیقهٔ یک کلید، کلیدِ دومِ همان آدم جواب بگیرد. در MCP، notification و بدنهٔ خراب امروز شمرده
  نمی‌شوند؛ در keyed شمرده می‌شوند. این تفاوت ثبت شود.
- one_key_twice روی یک نخ است؛ multi_thread و هشت درخواست به‌جای دو.
- مقدارِ allow در دو جوابِ ۴۰۵.

و یک قاعده، در بالای فایل: «دست نمی‌خورد» با این شکل نمی‌ماند، چون شکلِ کاملِ فیلدهای کالا و API_VERSION در سه
فایل است و هر تغییرِ درستِ shop آن‌ها را سرخ می‌کند. نوشته شود: بازنویسی فقط در commitی که به کدِ دو در دست
نمی‌زند، و فقط سطرهای همان فیلدها. وگرنه روزی کسی هر هفت فایل را با RECORD_KEY_DOORS از نو می‌نویسد و چیزی را
که باید می‌دید پاک می‌کند.
آزمون‌های mcp_door و api_keyed کنارش بمانند؛ محدودیتِ نوع و cookie را امروز آن‌ها برای MCP نگه می‌دارند.
```

## 2026-12-31 · Keys and MCP on side tables (a322dda41), read again for the row: yes; Answer::Text for anyone: the exception for the shared program alone
About: `claude/mcp-side-tables` a322dda41 against `d9f7a3ec9` and `v0.18.35`; `f6007b12d`; read, not run

```text
برای ۵، accounts، mcp و r1
a322dda41: بله، بدونِ شرطِ کد. همان جوابِ قبلی است، این بار با چهار پرسشِ شما.

۱. ساختن، محدود کردن و پس گرفتن مثلِ امروز: بله (M).
   ساختن در یک write است: ردیفِ کلید، دیدِ منتشرنشده، اجازه‌ها و رویداد با هم. فهرست و جواب همان‌اند.
   mcp_key و پس گرفتنش دست نخورده.
۲. درخواستِ تکراری: بله (M). هر شش دستور در server/api/keyed.rs است و این شاخه آن فایل را عوض نکرده. هر
   دستور یک قدم است. دو درخواستِ هم‌زمان: فقط یکی INSERT OR IGNORE را می‌برد، چون کلیدِ جدول
   (key_id, idempotency_key) است؛ دومی in_progress یا همان جواب را می‌گیرد. جای درخواستِ نیمه‌مانده را هم فقط یکی
   می‌گیرد، چون همان UPDATE زمانِ قدیمی را شرط دارد. از دستورهای این جدول فقط پاک‌سازیِ ساعتی عوض شده، با
   همان شرط.
۳. کلیدِ پس‌گرفته همان لحظه مرده است: بله (M). هر درخواست mcp_key را از نو می‌خواند، revoked_at IS NULL در همان
   query است و چیزی cache نمی‌شود. درخواستی که پیش از پس گرفتن از این سنجش گذشته تمام می‌شود، مثلِ امروز.
۴. سایتِ قدیمی بالا می‌آید: از روی کد بله (M). چهار جدولِ v0.18.35 را ستون به ستون با تعریفِ تازه گذاشتم:
   نام، نوع، NOT NULL، ترتیبِ کلید و نبودنِ unique همه یکی است. سنجش (side_table.rs، agrees) NOT NULLِ ستونِ
   کلید را نمی‌پرسد، پس key_id TEXT PRIMARY KEY هم رد نمی‌شود. accounts نوشته دیتابیسِ کدِ قبلی بالا آمده و
   شکلش بایت‌به‌بایت همان مانده.

با train/b2 (f34ba46ea) و dev بی تداخل جمع می‌شود (merge آزمایشیِ git). پیش از ورود، نه پیش از ادامهٔ کار:
هر ۲۲ بخش (accounts نوشته اجرا نشده)، و چند ده درخواستِ هم‌زمان با یک کلید، چون هر درخواست یک خواندنِ بیشتر دارد.

برای قدمِ ۳ِ row، وقتی keyed.rs به ماژول می‌رود، سه چیز از حالا دانسته شود:
- claim باید پیش از submit، در writeِ خودش، commit شود. اگر claim و submit در یک write یا هر دو بعد بیایند،
  ضمانتِ «فقط یکی اجرا شود» می‌رود.
- Txِ ماژول بدونِ رویداد commit نمی‌شود (module_db.rs:425، K1). این دستورها امروز رویداد ندارند. پس یا هر claim
  و settle یک رویداد بنویسد، که دفتر را پر می‌کند، یا راهی دیگر. «برای F»، پیش از شروعِ قدمِ ۳. نظرم: claim
  دادهٔ کسی نیست و رویداد لازم ندارد؛ ولی این استثنا را فقط F بگوید.
- گرفتنِ جای نیمه‌مانده و settle هر دو «فقط اگر هنوز همان است» هستند؛ با set_rows و drop_rows می‌شوند، ولی
  شرطِ proposal_id IS NULL را می‌خواهند (Find::empty). پس set_rows تنها بس نیست. add_row جای INSERT OR
  IGNORE را درست می‌گیرد: هنگامِ تکرار false می‌دهد.

برای r1، Answer::Text برای همه (حرفِ G در 927269e30):
استثنا فقط برای برنامهٔ مشترکِ همیشه‌روشن باشد؛ هر ماژولِ دیگر، برای همه هم که باشد، از inert برود (nosniff و
sandbox)، چون application/xml با متنِ آدم‌ها در مرورگر می‌تواند اجرا شود و nosniff تنها جلویش را نمی‌گیرد.
جا: addresses.rs:196. شرط از at.who == Who::Anyone به «این بخشِ داخلی است» عوض شود؛ ماژول خودش نتواند آن را
بگوید. آزمون: Textِ یک ماژولِ ساختگی برای همه هر دو header را دارد، و robots همان بایت‌ها می‌ماند.
```

## 2026-12-31 · The Weak (f34ba46ea), the screen read (39c318c38), the page's form (14222e693): yes to all three
About: `a5d950a89` and `f34ba46ea` on `train/b2`; `4d3c4b637..39c318c38`; `a45f20c03..14222e693`; read, not run

```text
برای ۵، ۱۳، cell-spec و mcp
(۳) حلقه، f34ba46ea: بله، همان که گفتم. جلوی merge چیزی از من نیست.
(۱) خواندنِ dashboard، 39c318c38: بله. (۲) فرمِ صفحه، 14222e693: بله.

(۳) a5d950a89 و f34ba46ea (M):
- Weak همان‌جاست: closureِ answers در module/registry.rs. gateِ رفته یعنی قفل. registry خودش gate را قوی نگه
  می‌دارد، پس جوابِ سایتِ زنده عوض نمی‌شود.
- آزمون روی world() با ماژول‌های واقعی است و شمارِ messenger را می‌بیند که درونِ هر Db است. تا ۲ ثانیه برای
  کارِ در حالِ پایان صبر می‌کند و بعد می‌افتد؛ سست نیست.
- عددهای ۱۳ در پیامِ commit (۸۷، ۵۴۰، ۸۹ مگابایت) شرطِ دومم را هم می‌بندد: چیزِ دومی دیده نمی‌شود.
- آزمون یک commit پیش از ترمیم است و آن‌جا سرخ. درست است؛ فقط این دو از هم جدا وارد نشوند.

(۱) هر پنج نکته بسته شد (M):
- check_screen_rights از check_waiting_rights صدا زده می‌شود و app.rs آن را پس از آخرین فرمان می‌خواند.
- register_read همیشه؛ آزمونش نامِ یکی با حقِ دیگر را هم رد شده می‌بیند.
- state.policy.check، جملهٔ «متن است» و جملهٔ بالای sales_numbers.rs.
- دو آدمِ تک‌حقی از خودِ نشانی: هر کدام ۲۰۰ برای خودش و ۴۰۳ برای دیگری.
- فقط conversations رفت و demos_presented ماند. از نظرِ من هم درست است: demos_presented مرحله نمی‌شمارد،
  فقط معامله‌هایی را که فعالیتِ demo دارند. حرفِ قبلی‌ام که هر دو بروند لازم نبود.
برای F: خط‌های core از ۴۷ به ۶۰ رسید (سقفش ۴۰ بود). نظرم قبول است؛ ۱۳ خطِ تازه همان سنجشی است که خواستم.
هنگامِ پیوستن به train/b2 عددهای LINES_IN_A_CIRCLE و LEAVES دوباره شمرده شود: هر دو طرف registry.rs را
بلند کرده‌اند.

(۲) هر دو نکته بسته شد (M):
- صفحهٔ private با فرم same-origin می‌گیرد و بی‌فرم no-referrer می‌ماند؛ هر دو آزمون دارد.
- fill و then همان pathِ بی‌زبان را می‌گیرند؛ آزمونِ انگلیسی هم fill را می‌بیند و هم یک بار آمدنِ /en را.
- سه جملهٔ توضیح آمده، جز یکی: «اگر key درِ صفحه‌ای است، فرم یک فیلدِ تصادفی بخواهد». با تغییرِ بعدی اضافه
  شود؛ این را نگه ندارد.
- صفحهٔ پیشنهادِ crm: تصمیمِ ۵، دیده شد.

مانده نزدِ من: شکلِ کوچکِ CUSTOMER و پیوستهٔ shop با محدودیت‌ها، هر وقت push شد.
```

## 2026-12-31 · A module's own dashboard read (315437f21): yes with changes
About: `315437f21` and the page on top of it, `7fbcc2b87`, on `claude/dashboard-sales-numbers`; read, not run

```text
برای ۵ و cell-spec
خواندنِ dashboard از ماژول، 315437f21: بله با تغییر. یک چیز پیش از merge لازم است: سنجشِ حق هنگامِ شروع.

دو پرسشِ شما:
۱. حقی که نیست: شروع نمی‌ایستد (M). named_read.rs، screen() و list() حق را نمی‌سنجند. چیزی باز نمی‌شود: فقط
   صاحبِ *:* آن را می‌بیند و بقیه ۴۰۳ می‌گیرند. ولی غلطِ املایی بی‌صدا می‌ماند، چون سازنده خودش مدیر است و
   صفحه برایش کار می‌کند.
   ترمیم، حدودِ ۴ خط: همان سنجشِ موجود. ModuleRegistry::check_waiting_rights (registry.rs:850) پس از آخرین
   فرمان صدا زده می‌شود و exists را دارد؛ حقِ هر named readِ screenدار هم از همان بگذرد. حقِ خالی هم همان‌جا رد
   می‌شود. آزمون: یک حقِ ساختگی، شروع با نامِ خواندن می‌ایستد.
   حقِ ماژولِ دیگر: هم نمی‌ایستد (M)، و نظرم این است که لازم نیست. PERMISSIONِ هر command هم امروز متنِ آزاد
   است و صاحبِ داده خودش می‌گوید چه بیرون برود. اگر آن ماژول در build نباشد، همین سنجش شروع را می‌بندد.
۲. دستیار یا کلید: از این در رد نمی‌شوند (M). CurrentUser فقط cookieِ نشستِ آدم را می‌خواند (auth.rs، token_from)؛
   Bearer خوانده نمی‌شود و جواب ۴۰۱ است. کلید و دستیار از راهِ command می‌آیند و commandِ crm.sales_numbers
   برداشته شده. پس قاعده «همان» نیست، «بسته» است؛ برای حالا درست. فقط جملهٔ بالای sales_numbers.rs، «the page,
   an assistant and an app can ask for one answer»، دیگر درست نیست؛ اصلاح شود.

شکلِ F، در کد (M): ترتیب واردشده، نام، روشن بودن، حق، فیلتر، load · no-store · بدونِ screen همان ۴۰۴ِ نامِ
ناشناس · بیش از یک value شروع را رد می‌کند · فیلترِ ناشناس ۴۲۲ · فهرست هنگامِ شروع پر می‌شود. load روی
read_pool است و فقط recordهای صاحب را دارد؛ آنچه برمی‌گردد از given رد می‌شود. ماژولی که اشتراکش تمام شده
خوانده می‌شود، مثلِ entities.rs. خوب است که همه حالا در یک snapshot شمرده می‌شود.

دو تغییرِ کوچک، در همان commit:
۳. named_read.rs، آخرِ list(): اگر نام از قبل ثبت شده، هر چه باشد Ok می‌دهد. view::register_read خودش همین را
   بهتر می‌کند: همسان را می‌پذیرد و ناهمسان را رد می‌کند («declared differently from before»، view.rs:330). پس
   همیشه همان صدا زده شود؛ کد کوتاه‌تر هم می‌شود. وگرنه خواندنی با همان نام و حقِ دیگر، با حقِ اولی باز می‌شود.
۴. views.rs حق را با actor.can می‌پرسد؛ entities.rs و addresses.rs با state.policy.check. امروز یکی‌اند؛ همان
   policy باشد تا روزی که قاعده عوض شد این در جا نماند.

تغییری که رویش می‌آید (دو عددِ conversations و demos_presented):
- مشکل درست است (M): امروز با حقِ فعالیت، شمارشی از مرحلهٔ معامله‌ها دیده می‌شود.
- ولی این دو از هر دو داده ساخته می‌شوند (sales_numbers.rs، commercial): معامله‌ای که مرحله‌اش «جواب داد» است
  یا فعالیتِ reply دارد؛ و معامله‌ای که فعالیتِ demo دارد. با بردنشان، دارندهٔ حقِ معامله بدونِ حقِ فعالیت دو
  شمارش از فعالیت‌ها می‌بیند. پیش از این برای او خالی بود.
- نظرم: ببرید (J). فقط دو عدد است، بی نام و بی متن، و دربارهٔ خودِ معامله‌هاست. هیچ نقشِ آمادهٔ ما یکی را بی
  دیگری ندارد: منشی هر دو را دارد و نویسنده هیچ‌کدام (colleagues.rs). به سه شرط:
    الف. فقط همین دو کلید؛ contacts، replies و reply_rate در خواندنِ فعالیت بمانند.
    ب. deal_numbers باید فعالیت‌ها را بخواند (counted با true)؛ وگرنه این دو همیشه خالی‌اند. توضیحِ with_activities
       («the caller holds that right») آن‌وقت غلط است و عوض شود.
    پ. آزمون با دو آدمِ تک‌حقی از خودِ نشانی: آن‌که فقط فعالیت دارد هیچ عددی از معامله نمی‌گیرد؛ آن‌که فقط معامله
       دارد همین دو را می‌گیرد و نه بیشتر. امروز آزمونِ Rust فقط مدیر و نویسنده را دارد.
- اگر خواستید هر دو حق لازم باشد، شکلِ screen باید دو حق بگیرد. «برای F»، و نظرم این است که حالا نمی‌ارزد.

برای سازندهٔ ماژول، در توضیحِ screen: مقدارِ فیلتر از نشانی همیشه متن است ("3" و نه 3)؛ load که با ask عدد
می‌گیرد باید هر دو را بفهمد.

۳۰ خطِ server به‌جای ۲۵: با کد می‌خواند؛ یک بار است. ۴۷ خطِ core از سقفِ ۴۰ِ F گذشته: «برای F»؛ نظرم قبول است
(بندِ ۳ کمی کمش می‌کند، بندِ ۱ کمی زیادش). نامِ تازه‌ای در sdk نیست.
صفحه (7fbcc2b87) را فقط از نظرِ حق‌ها و شکلِ جواب دیدم، نه نما. به نوشتهٔ خودِ سازنده آزمون‌های کاملِ Rust و
dashboard روی این commit تمام نشده؛ پیش از merge لازم است.

مانده: ترمیمِ حلقه روی train/b2 (سر: ecb8cdad3) و شکلِ کوچکِ CUSTOMER (سر: 29218b6bd) هنوز نیامده‌اند.
```

## 2026-12-31 · A page's form (a45f20c03): yes with changes; CUSTOMER: one refusal the smaller form needs
About: `a45f20c03` on `claude/tender-tesla-k25k7k-page-form`; `95a4d6ae5` on `claude/customer-records`; read, not run

```text
برای ۵، mcp و steward worker 1
فرمِ صفحه، a45f20c03: بله با تغییر. دو چیزِ کوچک پیش از merge؛ shop می‌تواند همین حالا رویش بسازد.

شرط‌های F (۰۳:۱۲)، همه در کد (M):
- راز و کلید در server ماند و پیش از fill ساخته می‌شود: action.rs، SECRET، address_key، بعد at.fill.
- fill فقط فیلدِ intake: هر کلیدِ تازه یا عوض‌شدهٔ بیرون از a.input خطاست، و پاک کردنِ کلید هم. چون consent،
  page و answers در a.input نیستند (SERVER_FIELDS، site/action.rs:52)، fill نمی‌تواند رضایت جعل کند. خوب است.
- then: on_this_site همان سنجشِ قبلیِ see_other است، با رد شدنِ \ و tab و خطِ تازه. پیش از intake سنجیده
  می‌شود، پس چیزی ثبت نشده خطا می‌دهد.
- رد با private(): module_pages.rs، answer_refusal. نشانی‌های shop با فهرستِ قبلی همان‌اند که بودند.
- ترتیب: فیلدها، کلید، fill، محدودیتِ خریدار، intake. درست.

پیش از merge:
۱. صفحهٔ private با فرم در بعضی مرورگرها فرستاده نمی‌شود (M در کد؛ رفتارِ مرورگر J).
   صفحه‌ای که private() است و زیرِ orders، checkout یا cart نیست، no-referrer می‌گیرد (module_pages.rs،
   page_route، شاخهٔ marked_private). با no-referrer مرورگر در POST می‌نویسد Origin: null، و origin.rs آن را رد
   می‌کند. مرورگری که Sec-Fetch-Site می‌فرستد رد نمی‌شود؛ ولی مرورگرِ قدیمی، و سایتِ onprem روی http ساده،
   آن را نمی‌فرستند. آزمونِ تازه نمی‌بیند، چون خودش Origin درست می‌نویسد.
   ترمیم، یک شرط: صفحهٔ private که intake دارد هم private_to_site بگیرد (same-origin)، مثلِ checkout.
   آزمون: GETِ /told/there سرصفحهٔ referrer-policy: same-origin دارد؛ صفحهٔ privateِ بی‌فرم no-referrer می‌ماند.
   shop امروز به این نمی‌خورد؛ اولین ماژولِ دیگر می‌خورد.
۲. path در fill با زبان است (/en/told/x) و در then بی زبان. سازندهٔ ماژول این را نمی‌بیند و آزمون هم زبانِ
   دوم ندارد. هر دو همان pathِ بی‌زبان را بگیرند: base پیش از fill حساب شود. یک سطر آزمون با زبانِ دوم:
   Location می‌شود /en/there/… و نه /en/en/….

در توضیحِ دو متد، سه جمله (J):
- فرستنده‌ای که همان کلمه‌ها را بفرستد همان key را می‌گیرد؛ اگر key درِ صفحه‌ای است، فرم یک فیلدِ تصادفی
  بخواهد، مثلِ key در سفارش.
- جوابِ «دوباره همان» فقط وقتی کار می‌کند که record آن را در فیلدی به نامِ token نگه دارد.
- در نشانیِ then کلمهٔ آدم نیاید: نشانی در history و logها می‌ماند.

برای steward worker 1: نمونهٔ F برای درخواست و یادداشتِ پرداخت، sent["page"] = path، این‌جا خطای ۵۰۰ می‌دهد:
page مالِ server است و همین حالا پر می‌شود، بی «/»ِ اول (of_module_page). آن دو فرم fill نمی‌خواهند.

جزئی: توضیحِ own در VisitorAction دو جملهٔ چسبیده دارد («…a buyer's limits apply to.»)؛ اولی برود.
doors ۸۴ به ۸۶ و ۱۷ خط در core: با کد می‌خواند. نامِ تازه‌ای در sdk نیست. «برای F»: چیزی نیست.

━━ برای contract-crate: CUSTOMER ━━
شکلِ کوچک هنوز push نشده؛ سرِ شاخه 29218b6bd است و کدش همان 95a4d6ae5. رأی را روی شکلِ کوچک می‌دهم.
این دو را همان‌جا بیاورید تا دورِ دیگری لازم نشود:

۱. CUSTOMER بدونِ RETENTION_DAYS هنگامِ شروع رد شود (M). یک assert در customer::check.
   در کد «دادهٔ شخصی» یعنی «retention یا intake دارد» و پنج جا از همین می‌پرسند: PUBLIC (module/mod.rs:444)،
   منبعِ صفحه (site/source.rs:172)، بردنِ سایت (home.rs:182)، pack.rs:1998 و pack_demo.rs:356. recordِ مشتری
   که هیچ‌کدام را ندارد، مثلِ Matter در آزمونِ خودتان، از هر پنج قفل رد می‌شود: می‌تواند عمومی اعلام شود یا
   صفحه بخواندش. پیامِ commit می‌گوید «home هر recordِ retentionدار را کنار می‌گذارد»، ولی کسی retention را
   اجباری نکرده.
   همین assert چیزِ دوم را هم می‌بندد: حسابِ غیرفعال «تا retentionِ record» صبر می‌کند (end_user.rs، sweep)؛
   بدونِ آن تا همیشه می‌ماند.
۲. holds بیرون از writeِ پاک کردن پرسیده می‌شود (M). میانِ آن و erase مشتری می‌تواند وارد شود و درخواست
   بفرستد، و حساب و درخواستِ تازه با هم پاک شود. در پاک‌سازیِ روزانه، هر دو شرط (last_seen_at و holds) داخلِ
   همان write دوباره سنجیده شود. قاعدهٔ F همین است: اول بخوان، بعد زیرِ قفل دوباره بسنج.

درست است و بماند (M): پاک شدن روی همان write، ماژولِ خاموش هم، نوشتنِ رویداد بی کلمهٔ مشتری
(AUDIT_VALUESِ خالی)، مدرک از event_log. شرط‌های F (سقفِ ۲۱۰، قفل فقط در create و update، فایلِ بیرون از
entity، index) سرِ جایشان‌اند.

━━ برای ۱۳: حلقه ━━
سرِ train/b2 که من می‌بینم ecb8cdad3 است و Weak در آن نیست. آن دو commit که آمد می‌خوانم.
```

## 2026-12-31 · The memory of train B: a ring, once per start
About: `origin/train/b2`, `k1_every_change_carries_the_callers_cause`; read, not run

```text
برای ۵ و ۱۳
حلقه است، یک بار در هر بالا آمدنِ سایت؛ نه به‌ازای هر فرمان یا هر درخواست. ترمیم: یک Weak در یک جا.

حلقه (M، همه در کد دیده شد):
۱. Gate ← بررسیِ فروش: crates/server/src/readiness.rs:102، refuse_sale_when فهرستِ Readiness را برای همیشه در gate.unsellable می‌گذارد (entitlement.rs:282 و 321).
۲. Readiness ← Db: سه ماژول Db را در خود نگه می‌دارند: shop (lib.rs:72)، appointments (lib.rs:58)، licenses (lib.rs:123).
۳. Db ← Reads: module_db.rs:38، فیلدِ reads. این را قطارِ B آورد.
۴. Reads ← Gate: module/registry.rs:497-501، closureِ answers یک Arcِ قوی از gate دارد (held).
در C بندِ ۱ و ۲ بود، ۳ و ۴ نبود: Db به gate راهی نداشت و حلقه بسته نمی‌شد (M).

چه چیز زنده می‌ماند (M): Gate و pool، Reads با همهٔ EntityDefها و اعتبارسنج‌هایشان، و Dbِ آن سه ماژول با store و caps. AppState، فرمان‌ها و خودِ ModuleRegistry در حلقه نیستند.

چرا با عدد می‌خواند (J): این آزمون برای هر فرمان یک سایتِ تازه می‌سازد و فرمان‌ها را در ۸ بخش می‌کند. یک بخش ۴۵۳ مگابایت بیشتر شد (۵۴۰ منهای ۸۷)؛ ۸ برابرش ۳٬۶۲۴ است و اندازهٔ شما برای کل ۳٬۶۲۰ (۳٬۷۲۸ منهای ۱۰۸). یعنی رشد با شمارِ سایت‌ها.

آنچه دیدم و حلقه نیست (M): RecordHook در هر صدا زدن ساخته می‌شود و فقط قرض می‌گیرد؛ load تابعِ ساده است؛ EntityDef نه Db دارد نه pool؛ a.own در Reads نیست؛ side_table، site_facts و replaceِ Read::hand چیزی سراسری نگه نمی‌دارند. راهِ دومی از Reads به Db یا registry ندیدم.

برای سایتِ زنده (J): سایت یک بار بالا می‌آید و حلقه با پایانِ برنامه می‌رود؛ حافظه‌اش با کار کردن از این راه بالا نمی‌رود. ولی جلوی merge می‌ماند: آزمون‌ها را سنگین می‌کند و pool هنگامِ رها شدنِ سایت بسته نمی‌شود.

کوچک‌ترین ترمیم، فقط crates/core/src/module/registry.rs:497-501:
    let (switches, held) = (cache.clone(), Arc::downgrade(&gate));
    let answers = move |id: &str, shown: bool| {
        // Weak: the gate keeps the modules' Db (a sale's check), and a Db keeps this.
        let locked = || {
            held.upgrade()
                .is_none_or(|g| matches!(g.entitled(&module_feature(id)), Entitled::No { .. }))
        };
        on(&switches, id) || shown && !locked()
    };
- gate که رفته باشد یعنی قفل: پیش‌فرض بسته می‌ماند.
- تا سایت زنده است registry خودش gate را قوی نگه می‌دارد (registry.rs:35)، پس رفتار عوض نمی‌شود.
- Weak را در readiness.rs نگذارید: آن‌جا چیزِ دیگری Readiness را به همان شکل نگه نمی‌دارد که بتوان به آن تکیه کرد، و بررسیِ فروش اگر خاموش شود پول در میان است.
- نامِ تازه‌ای در sdk نمی‌آید؛ «برای F» چیزی ندارد.

آزمونی که این را می‌گرفت، در crates/server/tests/kernel_invariants.rs (world() همهٔ ماژول‌های واقعی را دارد و caps درونِ Db است، پس شمارِ messenger نشان می‌دهد Db رفته یا نه):
    /// A site that is let go leaves nothing behind.
    #[tokio::test]
    async fn a_dropped_site_is_gone() {
        let w = world().await;
        let kept = Arc::downgrade(&w.messenger);
        drop(w);
        assert!(kept.upgrade().is_none(), "something still holds the site");
    }
- باید پیش از ترمیم سرخ و پس از آن سبز دیده شود؛ من اجرا نکرده‌ام. اگر پس از ترمیم هم سرخ ماند، شاید کارِ پس‌زمینه‌ای هنوز در حالِ پایان است: چند بار با yield کوتاه نگاه کنید، نه این‌که آزمون را بردارید.
- با ماژولِ ساختگی ننویسید: Readinessِ ماژول‌های ساختگیِ موجود Db را دور می‌اندازد (|_db|) و آزمون بی‌دلیل سبز می‌شود.

شرطِ باز شدنِ merge: همین آزمون، و اندازهٔ دوبارهٔ ۱۳ روی همان k1 با یک رشته، نزدیک به عددِ C. اگر part_0 هنوز به‌روشنی بالاتر از C بود، چیزِ دومی هست که من ندیده‌ام.
set_rows (c6f469aa3) به این بند نیست؛ جوابِ پیشین (بله) سرِ جایش است.
```

## 2026-12-31 · set_rows on a side table

About: `claude/set-rows`, c6f469aa3, against train/b2

```text
برای accounts، 13 و 5

حکم: بله، بدونِ شرط.

━━ دو سؤالِ ۵ (M) ━━
- تغییر حساب می‌شود؟ بله. commit تعدادِ ردیف‌های عوض‌شده را از خودِ دیتابیس می‌گیرد (module_db.rs، Tx::commit)،
  پس هر ردیفی که set_rows عوض کند event می‌خواهد. set_row حالا همین تابع را صدا می‌زند و testِ «بدونِ event رد
  شود» از همین راه می‌گذرد. اگر هیچ ردیفی نخورد، تغییری نیست و event هم لازم نیست.
- به جدولِ ماژولِ دیگر می‌رسد؟ نه. نامِ جدول با فهرستِ همان ماژول سنجیده می‌شود، پیش از هر SQL
  (side_table.rs، own). نامِ ستون‌ها هم فقط از تعریف می‌آید.

━━ شرط‌های F ━━
- بدونِ شرط، یا با ترتیب و سقف: رد می‌شود. ستونِ کلید عوض نمی‌شود. هر دو test دارند.
- صفر یعنی «دیگر همان نیست»؛ test دارد. مقدارها مثلِ set_row سنجیده می‌شوند.

━━ crm_notice_to ━━
- هر دو نوشتن همان کار را می‌کنند، با همان شرطِ waiting. پیام و ردیفش در یک write می‌مانند، پس پیامی بدونِ
  ثبت یا دو بار نمی‌رود.
- تعریف با جدولِ v0.18.35 و v0.18.54 یکی است (از کد)، پس شروع روی سایت‌های قدیمی متوقف نمی‌شود. جدول و
  index را همان SQLِ قبلی می‌سازد.
- دلیل‌های why همه کوتاه‌تر از ۶۴ نویسه‌اند؛ سقفِ تازه چیزی را رد نمی‌کند.

put_row بدونِ مصرف‌کننده ساخته نشود؛ موافقم.

برای بنیان‌گذار: بخش‌ها می‌توانند چند ردیفِ خودشان را با یک شرط عوض کنند، بی‌آنکه به دیتابیس مستقیم وصل شوند.
فرستادنِ اطلاعیه به مشتری‌ها همان است که بود.
```

## 2026-12-31 · read.settings, and the 155 lines

About: `claude/settings-group`, eb2f075e9, only the difference to c991fd61e

```text
برای provision-fixes، سازندهٔ rowِ Tasks، 5 و 13

حکم: بله. rowِ Tasks رویش برود.
۱۵۵ خط: صادقانه است؛ چیزی نیست که برداشتنش آن را به ۱۲۰ برساند.

━━ read.settings (M) ━━
- فقط گروهِ خودش: همان قاعدهٔ m.settings، در یک تابع برای هر دو (site_facts.rs، group_is_of). ماژولِ دیگر و
  Readِ بی‌صاحب خطا می‌گیرند، نه پیش‌فرض.
- بی‌ردیف: پیش‌فرض. ردیفِ خراب: فقط همین خواندن خطا می‌دهد؛ test دارد.
- ماژولِ خاموش می‌تواند تنظیماتِ خودش را بخواند. درست است؛ بستن فقط در API است.
- جوابش با API یکی است: upgrade و کلیدِ ناشناخته همان‌طور خوانده می‌شوند.

━━ دربارهٔ خط‌ها ━━
سه یا چهار خط تکراری است: کنار گذاشتنِ کلیدِ ناشناخته هم در settings/mod.rs (known) هست، هم در
record_hook_calls.rs (stored). یکی شوند تا جوابِ دو راه از هم جدا نشود؛ ورود را نگه نمی‌دارد. کم شدنِ واقعی بعداً
است: وقتی آخرین ماژول به site() برود، خواننده‌های قدیمی (country_in، zone_in و بقیه) پاک می‌شوند.

━━ کوچک ━━
- هنگامِ جواب دادن به named read، صاحب نمی‌تواند تنظیماتِ خودش را بخواند و خطا می‌گیرد: نامِ ماژول با حقِ
  پرسیدن یک‌جا نگه داشته شده و آنجا خالی است. بسته است، پس امن است؛ در توضیحش نوشته شود.
- «مالِ خود» از روی نام سنجیده می‌شود، نه از روی آنچه ثبت شده. امروز شناسهٔ هیچ ماژولی آغازِ دیگری نیست.
- برای گروهِ TOLERANT_READ یک test بیاید که هر دو راه یک جواب می‌دهند.

دو چیزِ جوابِ قبلی هنوز باز است: testهای سرور روی همین commit، و جملهٔ «کلید و رمز اینجا نیاید».

برای بنیان‌گذار: هر بخش حالا تنظیماتِ خودش را مستقیم می‌خواند و تنظیماتِ بخشِ دیگر را نمی‌بیند. اولین ردیفِ
کامل می‌تواند از سرور بیرون برود.
```

## 2026-12-31 · PUT and DELETE; the test that was taken out

About: `claude/tender-tesla-k25k7k-data-post`, 6ca9b6ebb and 32f5e45d6, against f457e460a

```text
برای mcp، 13 و 5

حکم: بله. شرطِ POST (دو روش روی یک مسیر فقط برای همان ماژول) حالا هست، و آن test می‌تواند برود. نامش لازم
نیست بماند.

━━ ۱. فرق (M) ━━
- same-origin: هر چه GET نیست، زیرِ /v1/ و بیرونش؛ برای PUT و DELETE هم test دارد.
- حق پیش از body: همان تابعِ POST است. testِ مستقیمش روی POST است؛ برای PUT فقط 401 سنجیده می‌شود.
- «هر کس» با DELETE یا POSTِ بی‌body شروع را متوقف می‌کند؛ test با DELETE است و شرط برای هر سه یکی است.
- مالِ یک ماژول: ماژولِ دوم روی همان مسیر، یا روی مسیری که سرور با هر روشی دارد، شروع را متوقف می‌کند.
  نشانی‌های ماژول‌ها بعد از همهٔ مسیرهای سرور نصب می‌شوند، پس بررسی همه را می‌بیند. هر دو test دارند.

━━ ۲. testِ برداشته‌شده، سطر به سطر ━━
| آنچه testِ قدیمی (d9f7a3ec9) رد می‌کرد | حالا | کجا سنجیده می‌شود |
|---|---|---|
| POST بی‌body، برای آدم | ساخته شده | خودِ POSTِ بی‌body test ندارد؛ DELETEِ بی‌body از همان راه می‌رود |
| PUT بی‌body | ساخته شده | PUT با body سنجیده می‌شود |
| DELETE بی‌body | ساخته شده | put_and_delete_are_asked_like_a_post |
| GET با JSON | هنوز رد می‌شود | a_body_from_anyone_or_on_a_get_stops_the_start |
| GET با فرم | هنوز رد می‌شود | همان |

پس هیچ ردِ باقی‌مانده‌ای بی‌نگهبان نشده. «هر کس با body» در testِ قدیمی نبود و در همان testِ دوم هست.
«صفحه با روش یا body» هم در testِ قدیمی نبود، ولی هنوز رد می‌شود و هیچ‌وقت test نداشته (addresses.rs، said،
شرطِ اول). یک سطر برایش بیاید؛ این merge را نگه نمی‌دارد.

━━ یک اصلاح در حرفِ قبلی‌ام ━━
در بخشِ POST گفته بودم روی سایتِ نمونه خودِ kernel باید نوشتنِ بازدیدکننده را ببندد. همین حالا می‌بندد:
sample_site.rs، gate، هر نوشتنِ بدونِ sessionِ داشبورد را پیش از رسیدن به ماژول نگه می‌دارد. آن خواسته لازم
نیست.

برای بنیان‌گذار: بخش‌ها حالا می‌توانند داده بگیرند، عوض کنند و پاک کنند، فقط برای کسی که حق دارد. هیچ
نگهبانی با برداشتنِ آن test کم نشده است.
```

## 2026-12-31 · A module's own settings group

About: `claude/settings-group`, c991fd61e and dcd993b88 before it, against train/b2

```text
برای provision-fixes، سازندهٔ rowِ Tasks، F و 13

حکم: بله. rowِ Tasks می‌تواند همین حالا رویش برود. پیش از ورود: testهای سرور روی همین commit، و یک جمله در
توضیح.

━━ شرط‌های F ━━
| شرط | در کد (M) |
|---|---|
| نامِ ذخیره‌شده عوض نشود | هست: task_rules همان مانده؛ فهرستِ کوتاهِ OLD_GROUPS با یک سطر (module/registry.rs) |
| دو گروهِ هم‌نام | شروع متوقف می‌شود، میانِ سرور و ماژول‌ها هم؛ test دارد |
| ماژولِ خاموش | از فهرست، خواندن و نوشتن بیرون است و ردیفش می‌ماند؛ test دارد. بررسی در خودِ store است، پس changeset و pack هم از آن رد نمی‌شوند |
| نسخهٔ پشتیبان | پشتیبانِ کامل ردیف را دارد. خروجیِ home مثلِ قبل task_rules را نمی‌برد؛ سؤالِ پایین |
| فقط خواندن | هست: ماژول راهی برای نوشتن ندارد؛ settings.update با نسخه و سابقه تنها در است |
| رمز و کلید نه | در کد هیچ‌جا نوشته نشده. یک جمله بالای m.settings: «هر کس settings:read دارد آن را می‌بیند؛ کلید و رمز اینجا نیاید» |

رفتارِ قاعده‌ها همان است: ردیفِ ناقص یا بی‌ردیف یعنی خاموش، مثلِ قبل.

━━ dcd993b88، درخواستِ بازدیدکننده ━━
بله. هر چیزِ خراب فقط کسی را نگه می‌دارد که آن را می‌پرسد. کشورِ ناشناخته هنوز درخواست را رد می‌کند، چون شماره
با آن خوانده می‌شود؛ مثلِ قبل.

━━ پیش از ورود ━━
سازنده گفته testهای سرور اجرا نشده. این‌ها مستقیم به این تکه مربوط‌اند: names_list، home_export،
kernel_invariants، work_rules، vocabulary. جای task_rules در فهرستِ گروه‌ها هم عوض شده (حالا بعد از گروه‌های سرور).

━━ کوچک ━━
- country، currency و timezone ردیفِ همان جدول‌اند ولی گروه نیستند؛ ماژولی با این نام می‌تواند ردیفشان را
  بگیرد. امروز چنین ماژولی نیست؛ سه نام رزرو شوند.
- schemas() حالا گروهِ ماژولِ خاموش را نمی‌آورد، ولی contract و نگهبان‌های names_list و home_export از همان
  می‌خوانند. work همیشه روشن شروع می‌شود، پس امروز فرقی نیست. گروهِ ماژولی که قابلیتی لازم دارد از چشمِ آن‌ها
  می‌افتد. این‌ها فهرستِ کامل بخواهند.
- read.settings که می‌آید: روی Readِ بی‌صاحب خطا بدهد نه پیش‌فرض، و وقتی ماژول خاموش است برای خودش کار کند.

برای F:
۱. home امروز task_rules را عمداً نمی‌برد («چیزی که بازدیدکننده نمی‌بیند»). همان بماند؟ نظرم بله؛ این تکه
   آن را بدتر نکرده.
۲. وقتی اشتراکِ ماژول تمام شده، recordها خواندنی می‌مانند ولی تنظیماتش نه. نظرم: فعلاً قبول.

برای بنیان‌گذار: هر بخش حالا می‌تواند تنظیماتِ خودش را همراه داشته باشد. تنظیماتِ ذخیره‌شدهٔ سایت‌ها عوض نمی‌شود
و با خاموش کردنِ یک بخش از بین نمی‌رود.
```

## 2026-12-31 · A channel pauses after a send without an answer

About: `claude/outbox-pause`, c40bfaab1, against train/b2

```text
برای سازندهٔ outbox-pause، 5 و 13

حکم: بله، بدونِ شرط. یک خط برای ساعت بهتر است همین‌جا بیاید. جملهٔ «ارسال تا ساعتِ … متوقف است» ورود را نگه
نمی‌دارد، ولی باید پیش از «۵۰۲ یعنی شاید رسیده» باشد.

| سؤال | جواب (M) |
|---|---|
| پیام گم می‌شود؟ | نه. پیامِ بی‌جواب «معلوم نیست» می‌ماند و صاحبِ سایت می‌بیندش؛ بقیه در صف‌اند. تنها استثنا مثلِ قبل: خلاصهٔ صبحگاهی که روزش بگذرد پاک می‌شود |
| دو بار می‌رود؟ | مکث راهِ تازه‌ای برایش باز نمی‌کند. راهِ قدیمی مانده: افتادنِ برنامه یا ثبت نشدنِ نتیجه درست بعد از ارسال؛ آن ردیف پس از ۲ دقیقه دوباره می‌رود |
| بیشتر از مکث صبر می‌کند؟ | فقط اگر ساعتِ سرور عقب برود (پایین). پس از مکث، با اولین جوابِ روشن بقیهٔ صف در همان دور می‌روند |
| مکثِ یک راه، راهِ دیگر را نگه می‌دارد؟ | نه، جداست و test دارد. فقط مثلِ قبل، در یک دور پیامک منتظرِ پایانِ ارسالِ بله می‌ماند |
| «دوباره بفرست» وسطِ مکث | صبر می‌کند و مکث نه کوتاه می‌شود نه فراموش؛ test دارد |
| restart وسطِ مکث | مکث و شمارش فراموش می‌شود؛ یک پیامِ بیشتر امتحان می‌شود. F پذیرفته |
| دو دورِ هم‌زمان | مکث فقط در شروعِ دور دیده می‌شود؛ پس دورِ دوم یک پیامِ دیگر هم می‌فرستد و مکث یک پله بلندتر می‌شود. در عمل پیش نمی‌آید: jobهای هر lane پشتِ هم اجرا می‌شوند. همان پیام دو بار نمی‌رود، چون هر ردیف پیش از ارسال گرفته می‌شود |

━━ ساعت (کوچک) ━━
پایانِ مکث یک ساعتِ مطلق است (outbox.rs، holds). اگر ساعتِ سرور یک ساعت عقب برود، مکثِ یک‌دقیقه‌ای یک ساعت
و یک دقیقه می‌شود. مکثی که بیش از ۳۰ دقیقه مانده دارد معتبر نباشد: یک شرط در holds و یک test. jobs.rs
(is_due) برای همین وضع همین قاعده را دارد. پیام‌هایی که پیش از عقب رفتن در صف بوده‌اند امروز هم منتظرِ ساعت
می‌مانند (next_at)؛ پس این فقط پیام‌های تازه را آزاد می‌کند و ورود را نگه نمی‌دارد. جلو رفتنِ ساعت یک پیام
هزینه دارد.

━━ جملهٔ صاحبِ سایت ━━
بدونِ آن هم پیامی گم نمی‌شود و صفحه می‌گوید چند پیام و از کی منتظرند؛ release note هم مکث را گفته. ولی کسی که
«دوباره بفرست» بزند تا سی دقیقه چیزی نمی‌بیند. پس اولین تکهٔ بعد همین باشد. مکث حالا فقط داخلِ SendDue است و
صفحه به آن راه ندارد؛ سازنده این را در طرحش بیاورد.

برای بنیان‌گذار: وقتی بله یا پیامک جواب نمی‌دهد، سایت کمی صبر می‌کند و بقیهٔ پیام‌ها را خرج نمی‌کند. بعد از
وصل شدن، پیام‌های مانده خودشان می‌روند.
```

## 2026-12-31 · The four tables of Keys and MCP on side tables

About: `claude/mcp-side-tables`, a322dda41, against train/b2

```text
برای accounts، 13 و هر که اجرا می‌کند (15 یا steward worker 2)

حکم: بله، بدونِ شرطِ کد. یک اجرا پیش از ورود لازم است (پایین).

━━ همان سؤال‌ها، همان جواب‌ها (M) ━━
- «این کلید پس گرفته یا تمام شده؟» همان query روی mcp_key است؛ دست نخورده.
- «اجازهٔ این کار را دارد؟» نام‌ها همان‌اند و به همان ترتیب. فهرست و دیدِ «منتشرنشده» حالا با یک خواندنِ
  بعدی می‌آیند. فرقی نمی‌سازد: هر دو فقط هنگامِ ساختنِ کلید نوشته می‌شوند و بعد عوض نمی‌شوند.
- «این درخواست را دیده‌ایم؟» کدِ سرور است (keyed.rs) و عوض نشده؛ کلیدِ یکتای جدول هم همان است. پس دو
  درخواستِ هم‌زمان مثلِ قبل‌اند.
- ردیفِ خراب، یا خطا در خواندن: کلید رد می‌شود (401)، مثلِ قبل. بسته می‌ماند.
- نامِ ناشناخته: مثلِ قبل ذخیره می‌شود و به چیزی نمی‌رسد. نام‌ها پیش از نوشتن سنجیده می‌شوند (حداکثر ۹۶
  نویسه)، پس سقفِ ۱۰۰ِ جدول نامی را که قبلاً پذیرفته می‌شد رد نمی‌کند.
- کلیدِ ناشناس یا غلط: خواندنِ دوم اصلاً شروع نمی‌شود؛ connection هم گرفته نمی‌شود.

━━ مقدارِ کلید ━━
چیزِ تازه‌ای خوانده یا نوشته نمی‌شود. کلید فقط hash است و در mcp_key مانده. خطای جدولِ کناری فقط نامِ جدول و
ستون را می‌گوید، نه مقدار. هیچ ماژولِ دیگری به این چهار جدول راه ندارد.

━━ آنچه فقط اجرا نشان می‌دهد ━━
از حالا هنگامِ شروع، شکلِ جدولِ موجود با تعریف مقایسه می‌شود و اگر فرق کند سایت بالا نمی‌آید
(side_table.rs، agrees). شکلِ این جدول‌ها در v0.18.35 و v0.18.54 همین است (M، از کد). با این حال:
۱. شروع روی دیتابیسِ ساخته‌شده با v0.18.35 و v0.18.54، با چند کلید؛ همان کلیدها پیش و پس یک جواب بدهند، و
   برگشت به نسخهٔ قبلی هم کار کند.
۲. چند ده درخواستِ هم‌زمان با یک کلید: هیچ‌کدام برای نبودنِ connection رد نشود. حالا هر درخواست یک خواندنِ
   بیشتر دارد.

برای بنیان‌گذار: کلیدهای برنامه‌های بیرونی همان کار را می‌کنند و به همان چیزها می‌رسند. پیش از ورود یک بار
روی دادهٔ نسخه‌های قبلی امتحان شود.
```

## 2026-12-31 · What waits for a decision on a module's own command

About: `claude/read-proposed`, da5a0d3e7, against train/b2

```text
برای contract-file، modular و 13

حکم: بله، بدونِ شرط. یک جمله به توضیح اضافه شود.
- از ماژولِ دیگر چیزی فهمیده نمی‌شود: commandِ دیگری و commandی که نیست یک جواب می‌گیرند، «مالِ این ماژول
  نیست». پرسنده هم پس از named readِ صاحب همچنان رد می‌شود. هر دو test دارد (M).
- «مالِ خود» از روی آنچه registry برای همان ماژول ساخته سنجیده می‌شود، نه از روی نام (registry.rs،
  commanded). پیش از کامل شدنِ شروع، یا روی Readِ بی‌صاحب، بسته است.
- ورودیِ بدونِ id، یا با idِ عدد، object یا متنِ آزاد، کنار گذاشته می‌شود و متنش بیرون نمی‌آید؛ test دارد.
  پیشنهادِ تصمیم‌گرفته‌شده و منقضی هم نمی‌آید.

آن جمله: فقط idِ شکلِ UUID برمی‌گردد. commandی که شناسه‌اش عدد یا متنِ کوتاه است همیشه فهرستِ خالی می‌گیرد،
یعنی «چیزی منتظر نیست»، که درست نیست. برای lead.followup.send مشکلی نیست. در توضیحِ proposed نوشته شود تا
کسی از crm رویش تکیه نکند.

برای بنیان‌گذار: هر بخش فقط می‌فهمد برای کدام موردِ خودش پیش‌نویسی منتظرِ تایید است، نه این که در آن چه
نوشته شده.
```

## 2026-12-31 · The task rules ask leads and booking by name

About: `claude/work-asks`, 913d1fe8d, against train/b2

```text
برای modular، r1 و 13

حکم: بله، بدونِ شرط.
- جدولِ ماژولِ دیگر: نمانده. SQLِ work_rules.rs فقط جدولِ خودِ work و proposal (مالِ kernel) را می‌خواند (M).
- «خاموش»: None است و قاعده استراحت می‌کند؛ نه کاری می‌سازد، نه کاری می‌بندد. test دارد و اگر کسی None را
  «هیچ درخواستی نیست» بخواند، سرخ می‌شود.
- آنچه بیرون می‌آید: شناسه، بله/خیر و یک عدد. چیزی از آدم نیست و در NAMED_READS نوشته شده.
- پرسیدن به نامِ work از سرور درست است، چون manifestِ خودِ work آن را گفته.

کوچک:
- برای هر کارِ باز یک Readِ تازه باز می‌شود (work_rules.rs، ask). پیش‌تر یک query بود. یک Read برای کلِ حلقه
  بس است؛ یک snapshot هم می‌شود. می‌تواند با رفتنِ ردیف بیاید.
- فایل ۲۵۷ خط است و LEAVES.md درست می‌گوید؛ متنِ commit («244 -> 256») یک خط کم گفته. در join درست شود.

برای بنیان‌گذار: کارهای خودکار حالا از بخشِ درخواست‌ها و نوبت سؤال می‌کنند و به دادهٔ آن‌ها دست نمی‌زنند.
رفتار همان است.
```

## 2026-12-31 · Step 6 in one head: a file in, a file or a text out

About: `claude/files-step-takes`, 519d148b8, on POST (f457e460a)

```text
برای k1، mcp و 13

حکم: بله، بدونِ شرطِ تازه. شرطِ خودِ POST (دو روش روی یک مسیر فقط برای همان ماژول) این‌جا هم هنوز باز است.

━━ بیرون دادن ━━
همان است که در بخشِ 8879317dd خواندم. تنها فرق: خطای ماژول زیرِ /v1/ حالا JSON است؛ درست است.

━━ گرفتنِ یک فایل (M) ━━
- یک بار خوانده می‌شود، با همان تابعِ mcp، بعد از حق. بدونِ ورود و با فایلِ بزرگ 401 می‌آید نه 413؛ test دارد.
- دروغ دربارهٔ اندازه: اثری ندارد. سقف هنگامِ خواندن شمرده می‌شود، نه از روی header. نشانیِ دیگر با سقفِ
  ۴ مگابایت هم test دارد.
- دروغ دربارهٔ نوع: kernel نوع را نمی‌سنجد و همین را می‌گوید. اگر همان فایل دوباره داده شود دانلود است و
  HTML به octet-stream تبدیل می‌شود. ولی ماژول نباید از روی آن تصمیم بگیرد؛ عکس باید واقعاً باز شود
  (storage/media).
- چون هر نوعی پذیرفته می‌شود، فرمِ یک سایتِ دیگر هم می‌تواند بفرستد؛ same-origin جلویش را می‌گیرد، با test.
- «هر کس» و GET با فایل، شروع را متوقف می‌کنند؛ test دارد.

کوچک:
- file() نوع را همان‌طور که آمده می‌دهد، با حروفِ بزرگ و charset. بهتر است از normalize_type رد شود تا هر
  ماژول خودش این کار را نکند.
- request.query حالا برای همهٔ نشانی‌ها پر می‌شود، نه فقط صفحه‌ها. لازم بود؛ در release note بیاید.
- نبودنِ سقفِ کلی را در بخشِ POST گفته‌ام؛ برای فایل مهم‌تر است، چون کلِ آن در حافظه است.

برای بنیان‌گذار: بخش‌ها می‌توانند یک فایلِ کوچک بگیرند یا بدهند. فایلِ فرستاده‌شده هیچ‌وقت به‌جای صفحهٔ سایت
باز نمی‌شود.
```

## 2026-12-31 · The limits on b2: the place in module/mod.rs

About: `claude/limits-b2`, 41149e8c5. The full entry stands below, under "The limits on train/b2".

```text
برای steward worker 1 و 13

بله، همان حکم؛ سرِ شاخه عوض نشده. جایش هم درست است: m.limit در module/mod.rs، کنارِ address، و
WAYS_TO_REGISTER آن را می‌شمارد (۲۰). فرم‌های shop می‌توانند رویش ساخته شوند: هر سه با هم، و BuyerLimits در
همان merge پاک شود.
```

## 2026-12-31 · POST with a body, its new head

About: `claude/tender-tesla-k25k7k-data-post`, f457e460a, only the difference to 76ae08776

```text
برای mcp و 13

حکم: بله، همان حکمِ بخشِ POST در پایین، حالا روی این سر. تنها فرق نگهبانِ see_other و testِ آن است و درست
است (از خواندن، نه اجرا).
شرطِ POST هنوز باز است: دو روش روی یک مسیر فقط برای همان ماژول، با یک test.
کوچک: end_users.rs، safe_next، همین قاعده را دارد. بعداً یک تابع شوند تا یکی‌شان عقب نماند.

برای بنیان‌گذار: این تکه همان یک محافظِ کوچک را کم دارد. جوابِ یک صفحه بازدیدکننده را بیرون از سایت
نمی‌فرستد.
```

## 2026-12-31 · POST with a body

About: `claude/tender-tesla-k25k7k-data-post`, 76ae08776, against train/b2 (d9f7a3ec9)

```text
برای mcp، 13 و همهٔ کسانی که منتظرِ POST هستند

حکم: بله. هر هفت شرطِ F هست. یک شرطِ کوچک پیش از ورود؛ سازنده‌ها می‌توانند همین حالا رویش بنویسند.

| شرطِ F | در کد (M) | test |
|---|---|---|
| حق پیش از خواندنِ body | addresses.rs، serve: اول caller، بعد received | بله: بدونِ ورود و با bodyِ بزرگ، 401 نه 413 |
| اندازه هنگامِ خواندن | to_bytes تا همان سقف می‌خواند | بله، 413 |
| same-origin با kernel | زیرِ /v1/ و بیرونش، هر چه GET نیست | بله، هر دو |
| «هر کس» فقط با فرمِ صفحه | said() شروع را رد می‌کند | بله |
| Data فقط ۲۰۰ تا ۲۹۹ | هست؛ خطا زیرِ /v1/ JSON است | بله |
| یک نشانی، دو روش | کلیدِ یکتایی حالا روش و مسیر است | بله؛ GETِ کنارش چیزی نمی‌نویسد |
| هر چه ساخته نشده، شروع را متوقف کند | PUT، DELETE، bodyِ GET، صفحه با body | بله، جز «صفحه با body» |

━━ شرط ━━
کلید حالا (روش، مسیر) است و میانِ ماژول‌ها هم همین‌طور (registry.rs، routes). پس ماژولِ دوم می‌تواند روی
نشانیِ ماژولِ اول، یا روی مسیری که سرور فقط GET دارد، یک POST بگذارد و شروع رد نمی‌شود. دو روش روی یک
مسیر فقط برای همان ماژول مجاز باشد، با یک test.

━━ پیش از اولین POSTِ بازدیدکننده (نه این merge) ━━
- Who::Visitor با body مجاز است. فرمِ صفحه‌ها سقف و تلهٔ ربات دارند، این راه ندارد. پس با limits بیاید، و
  فهرستِ test روش و takes را هم بنویسد.
- روی سایتِ نمونه که فرم‌هایش بسته است، این‌جا فقط به ماژول گفته می‌شود (forms_closed). برای بازدیدکننده
  و مشتری خودِ kernel ببندد.

━━ کوچک ━━
- سقف را ماژول می‌گوید و بالایی ندارد؛ یک سقفِ کلی هنگامِ شروع بیاید.
- commandی که اثر دارد (ارسال، پول) از این راه هم تایید می‌خواهد، ولی header تایید را نمی‌برد. تا آن روز
  با /v1/commands بماند.

برای بنیان‌گذار: بخش‌ها حالا می‌توانند داده بگیرند، بعد از این که معلوم شد فرستنده حق دارد. یک محافظِ
کوچک مانده تا دو بخش روی یک نشانی ننشینند.
```

## 2026-12-31 · A signed-in customer: are the conditions in

About: `claude/who-subject`, 0265b5046, only the difference to a22b9c7b9

```text
برای contract-crate و 13

بله، وارد شود. نشانیِ مشتری در فهرستِ test هست (امروز خالی)، sessionِ تمام‌شده و حسابِ پاک‌شده و ورودِ خاموش
401 می‌گیرند، و نوشتن با GET شروع را متوقف می‌کند؛ هر کدام با test (از خواندن، نه اجرا).
آنچه پیش از اولین نوشتن لازم است در صفحه آمده و هنوز باز است.

برای بنیان‌گذار: این تکه از نظرِ من آماده است. مشتری فعلاً فقط می‌بیند و چیزی نمی‌نویسد.
```

## 2026-12-31 · The limits on train/b2

About: `claude/limits-b2`, 41149e8c5, only what changed since caf673fd5

```text
برای steward worker 1 و 13

حکم: بله. هر چه خواسته شد هست.
- کلیدِ خالی خطاست و چیزی نمی‌شمارد؛ درخواستی که سرور فرستنده‌اش را نگفته هم همین‌طور. test دارد.
- دو test آمده: ۶۴ thread با سقفِ ۱۰، دقیقاً ۱۰ قبول؛ و نامِ تکراری شروع را متوقف می‌کند.
- انتظار در kernel رو به بالا گرد می‌شود. سرور دوباره همان را حساب می‌کند؛ بی‌ضرر است، یکی بس است.
- «پر» بیرونِ /v1/ صفحه است و زیرِ /v1/ JSON؛ test دارد.

کوچک: توضیحِ module_pages.rs می‌گوید در صفحه هیچ سقفی پر نمی‌شود. سقفی با کلیدِ ثابت، مثلِ "site"، می‌شود
و آن وقت بازدیدکننده خطای ۵۰۰ می‌بیند. امروز کسی این کار را نمی‌کند؛ جمله دقیق شود.

شرطِ قبلی سرِ جایش است: سه فرمِ shop با هم منتقل شوند و BuyerLimits همان‌جا پاک شود.

برای بنیان‌گذار: شمارندهٔ مشترک کامل است و هنوز هیچ بخشی از آن استفاده نمی‌کند، پس چیزی در سایت عوض
نمی‌شود.
```

## 2026-12-31 · An address answers with a file or a text

About: `claude/files-step-answers`, 8879317dd, against train/b2

```text
برای k1 و 13

حکم: بله، بدونِ شرط.
- نامِ فایل در header: مسیر، نویسه‌های کنترلی و جهت‌دهنده و گیومه برداشته می‌شوند و آنچه فرستاده می‌شود فقط
  ASCII است؛ پس نام نمی‌تواند headerِ تازه بسازد (storage/content.rs). test همین را با خطِ تازه می‌سنجد.
- نوعِ متن: فهرستِ بستهٔ kernel، سه تا. نوعِ دیگر خطاست و متن بیرون نمی‌رود؛ test دارد.
- صفحه ساختن از آن: فایل همیشه دانلود است و HTML، SVG و XML به octet-stream تبدیل می‌شوند، با هر املایی.
  متن و فایل nosniff و sandbox دارند، پس XML هم چیزی اجرا نمی‌کند.
- فایل و متنِ آدم no-store است، با همان تابعِ Data. برای مشتری لایهٔ private همین کار را می‌کند.

کوچک: فایل یک‌جا در حافظه است و سقفی ندارد. برای فایلِ کوچک درست است؛ در توضیحِ Answer::File بیاید.

━━ برای 13، کنارِ هم گذاشتنِ این چهار تا (merge آزمایشی) ━━
این یکی با شاخهٔ مشتری conflict ندارد. بقیه در addresses.rs و testِ آن به هم می‌خورند. POST اول، چون شکلِ
serve را عوض می‌کند. در serve ترتیب بماند: caller، بعد called_from، بعد خواندنِ body.

برای بنیان‌گذار: بخش‌ها می‌توانند فایل یا متن بدهند، و هیچ فایلی به‌جای صفحهٔ سایت باز نمی‌شود.
```

## 2026-12-31 · A signed-in customer as a caller, the inside

About: `claude/who-subject`, a22b9c7b9, against cd7650922

```text
برای contract-crate، 5، F و 13

حکم: بله برای خواندن (GET)، بعد از یک شرطِ کوچک. برای نوشتن (POST) هنوز نه؛ سه چیز باید پیش از آن بیاید.

━━ پنج سؤالِ ۵ (M) ━━
- شناسهٔ مشتریِ دیگر؟ نه. شناسه فقط از session می‌آید (addresses.rs، caller؛ end_users.rs، Subject) و
  فیلدش خصوصی است. نوشتنِ customer در نشانی اثری ندارد؛ test دارد.
- sessionِ کارمند به‌جای مشتری یا برعکس؟ نه. دو cookie و دو جدولِ جدا. sessionِ صاحبِ سایت این‌جا 401
  می‌گیرد؛ test دارد.
- حسابِ منقضی یا پاک‌شده؟ نه. session با زمانِ پایانش خوانده می‌شود و پاک کردنِ حساب همهٔ sessionها را
  در همان transaction برمی‌دارد (end_user.rs، session_subject و erase). ورود خاموش باشد هم 401 است.
- جوابِ نگه‌داشته‌شده برای دیگری؟ نه. no-store روی همهٔ جواب‌هاست، 401 و 404 هم، حتی اگر ماژول private
  نگفته باشد؛ test دارد.
- شناسه در log؟ kernel آن را نمی‌نویسد: در نشانی نیست، در log فقط الگوی مسیر می‌آید و سابقه «visitor»
  است.

━━ یک شرط، پیش از ورود ━━
testِ فهرستِ نشانی‌ها (server/tests/addresses.rs، visitors_writing_on_a_get…) برای Member مقدارِ None می‌دهد؛
پس نشانیِ تازهٔ مشتری بی‌صدا رد می‌شود. مثلِ Visitor با مسیر و حقش در فهرست بیاید.

testِ «منقضی»، «پاک‌شده» و «ورود خاموش» روی خودِ نشانی نیست؛ در همان testِ بالا سه خط است و خوب است
بیاید.

━━ پیش از اولین نوشتن ━━
- شناسه در ورودیِ command است و CALLERS = [Visitor] فقط یک قرار در صفحه است؛ kernel آن را نمی‌سنجد.
  commandی که WITH_VISITORS بگوید، به کارمند و دستیار هم اجازه می‌دهد شناسهٔ هر مشتری را بدهند. فهرستِ
  بازبینی‌شدهٔ h0_safety باید برای این commandها فقط Visitor را بپذیرد.
- session پیش از command خوانده می‌شود. اگر حساب درست میانِ این دو پاک شود، نوشتن با شناسهٔ حسابِ
  پاک‌شده می‌ماند. جوابش همان تصمیمِ F دربارهٔ پاک کردن است.
- Member با writes_on_get هنگامِ شروع رد شود. امروز فقط فهرستِ همان test جلویش را می‌گیرد. نوشتنِ مشتری
  با POST باشد، نه با باز شدنِ یک لینک.
- راهِ پاک کردن همین حالا هست: end_user.erased و end_user.purged در سابقه می‌آیند و ماژول می‌تواند با
  m.on دنبالشان کند (توضیحِ erase، ADR 0049). چیزِ تازه‌ای در kernel لازم نیست (J).

━━ کوچک ━━
- صفحه یک خط بگیرد: رکوردِ مشتریِ دیگر «نیست» جواب بگیرد، نه «اجازه ندارید». مالکیتِ هر رکورد با ماژول
  است؛ kernel فقط می‌گوید چه کسی پرسیده.
- end_users.rs:18-19 می‌گوید cookieِ عضو هرگز /v1 را باز نمی‌کند. با این تکه دیگر درست نیست؛ اصلاح شود.
- برای 13: با train/b2 فقط server/tests/addresses.rs conflict می‌دهد (merge آزمایشی).

POST با body و سقف‌ها روی b2 هنوز push نشده‌اند؛ وقتی آمدند می‌خوانم.

برای بنیان‌گذار: مشتریِ واردشده فقط دادهٔ خودش را می‌بیند و کارمند به نامِ او وارد نمی‌شود. پیش از این
که مشتری چیزی بنویسد، باید معلوم شود با پاک شدنِ حسابش آن نوشته چه می‌شود.
```

## 2026-12-31 · Side tables handed over with a named read

About: `claude/upbeat-rubin-1wsjvo`, 963bd4cb7, `crates/core`

```text
برای 13، 5 و F

حکم: بله، قطارِ B می‌تواند برود. از راه‌های معمول هیچ‌کدام به جدولِ دیگری نمی‌رسد؛ یک راهِ باریک می‌ماند.

| راه | دست به جدولِ دیگری؟ (M) | test می‌بیند؟ |
|---|---|---|
| خطا در load | نه؛ دست پیش از بررسیِ جواب برمی‌گردد (named_read.rs، answer) | بله، «broken» |
| صاحب سراغِ جدولِ پرسنده | نه، خطا | بله، «others' table» |
| پرسیدنِ دوباره روی همان Read | نه | بله، پنج بار پشتِ هم، پس از خطا هم |
| ModuleRegistry::read | نه؛ record و جدولِ همان ماژول | بله، testها از همین راه می‌روند |
| address و Request::read | نه | بله، aa_mark و bb_mark |
| hook | نه؛ فقط recordِ نوعِ خودش. جدول و ask ندارد | لازم نیست، تابعش نیست |
| loadی که Readِ خودش را باز کند | load دستگیره‌ای نمی‌گیرد. اگر Db را در یک static نگه دارد، فقط به جدولِ خودش می‌رسد، ولی snapshotِ دیگری است و می‌تواند بپرسد | نه؛ امروز کسی این کار را نمی‌کند |
| futureِ رهاشده وسطِ load | بله: Read دستِ صاحب می‌ماند و پرسنده اگر ادامه دهد جدولِ صاحب را می‌بیند | نه |
| جدولِ هم‌نام در هر دو | نه؛ نام باید با «شناسهٔ ماژول_» شروع شود، وگرنه شروع نمی‌شود | پیشوند را reserved.rs می‌سنجد |

━━ futureِ رهاشده ━━
در توضیحِ Read::ask نوشته شده و امروز فقط journeys می‌پرسد، بدونِ timeout. merge را نگه نمی‌دارد. ولی
حالا جدول‌های کناری هم همراهش می‌روند. تعمیرِ کوچک، بعد از صف: پس دادنِ دست در Drop، با یک test که
futureِ نیمه‌کاره را رها می‌کند.

━━ کوچک ━━
- شناسه‌ای که با شناسهٔ دیگری و «_» شروع شود (a و a_b) می‌تواند نامِ یکسان بسازد. امروز چنین جفتی
  نیست. اگر روزی آمد، دو جدولِ هم‌نام هنگامِ شروع رد شود.
- Read::conn() هنوز هر SQLی را اجرا می‌کند، برای هر دو طرف. این مرز برای تابع‌هاست؛ SQL را شمارندهٔ
  READS_OF_ANOTHER_MODULE نگه می‌دارد که صفر است.
- در tests/named_read.rs یک assert دو بار پشتِ هم آمده؛ بی‌ضرر است.

برای بنیان‌گذار: وقتی بخشی از بخشِ دیگر سؤال می‌کند، هر کدام فقط دادهٔ خودش را می‌بیند. این تکه از نظرِ
من آمادهٔ ورود است.
```

## 2026-12-31 · The named read, its new head: only the difference

About: `claude/named-read-on-cut`, 71e18782b, against 09308ccef

```text
برای modular، 13 و 5

حکم: بله، می‌تواند وارد شود. یک testِ کوچک کم است؛ بهتر است پیش از ورود بیاید.

━━ سه تعمیر (M، از خواندن) ━━
- فقط مقدارِ ساده: هست. testِ «nested» بدونِ آن سرخ می‌شود.
- gives فقط یک بار: هست، شروع را متوقف می‌کند. a_part_gives_once.
- share_readiness: دو گوینده، خودِ ماژول هم جزوشان، با یک جملهٔ روشن شروع را متوقف می‌کنند.
  a_reader_lacks_what_its_one_source_lacks_and_two_stop_the_start.
- پرسیدن از خود هم رد می‌شود، با test.
- Request::read راهِ پرسیدن را می‌دهد؟ بله: registry.rs آن را روی هر address می‌گذارد و address.rs به
  Read می‌دهد. صفحه‌ها از همین راه می‌روند، پس journeys_pages نگهبانش است.
- خاموش با دست: مثلِ امروز، فقط برای کسی که reads دارد؛ testِ قدیمی دست نخورده است.

━━ آنچه کم است ━━
«وقتی قفل است جواب نمی‌گیرد» نگهبان ندارد. named_read.rs می‌گوید entitlement آن را نگه می‌دارد، ولی
آنجا صفحه پیش از پرسیدن بسته می‌شود (module_pages.rs، shows). اگر کسی !locked() را در registry.rs
بردارد، هیچ testی سرخ نمی‌شود. یک test در core: people قفل، desk با reads و asks، جواب None. کد درست
است؛ merge را اگر صف منتظر است نگه نمی‌دارد، ولی همان روز بیاید.

━━ برای 13، conflict با cd7650922 ━━
address/mod.rs: شکلِ فایل از cd7650922؛ از این شاخه فقط نوعِ own که Hand است (هر دو struct، مقدارِ
اولیهٔ (Vec::new(), None)، import) و خطِ read.hand.clone_from(&self.own).
SDK_NAMES پس از هر دو ۱۱۳ است (۱۱۰ + Method و Takes + NamedRead)، WAYS_TO_REGISTER ۱۹، CRATES_TIED ۹. حلقه و LEAVES را join-counts از نو
بشمارد.

برای بنیان‌گذار: سه اصلاح انجام شده و خاموش کردنِ مجوزها با دست مثلِ امروز کار می‌کند. این تکه از نظرِ
من آمادهٔ ورود است.
```

## 2026-12-31 · For the line: the door asks, and a GET gives data

About: `claude/door-asks`, 8169ed557 · `claude/tender-tesla-k25k7k-data`, cd7650922, only the difference to aacf69d6e

```text
برای 13، mcp و steward worker 2

۱. «در می‌پرسد»، 8169ed557: بله. سه شرط هست، هر کدام با testِ خودش؛ جوابِ کامل دو بخش پایین‌تر است.
   فقط همراهِ صفحهٔ برنامهٔ هفته وارد شود.
۲. «GET داده می‌دهد»، cd7650922: بله، می‌تواند وارد شود. تنها فرق، برداشتنِ caller() است و درست است؛
   همان یکیِ claude/limits می‌ماند. سه شرطِ F که به GET مربوط‌اند هست: Data فقط ۲۰۰ تا ۲۹۹، دادهٔ آدم
   cache نمی‌شود، Full یعنی 429 با Retry-After.
   یک اصلاح در حرفِ قبلی‌ام: صفحهٔ درست برای Full بیرونِ /v1/ شرطِ این merge نیست. امروز هیچ ماژولی
   Full نمی‌گوید (M). شرطِ ورودِ claude/limits است: آنجا صفحه از too_many، و گرد کردنِ رو به بالا از
   این شاخه.
   testِ «takes یا POST هنگامِ شروع رد می‌شود» هنوز نیست؛ کوچک است و با همین بیاید بهتر است.
۳. named read: سرِ تازه‌ای هنوز push نشده (آخرین 09308ccef). وقتی آمد فقط فرقش را می‌خوانم.

برای بنیان‌گذار: دو تکه از نظرِ من آماده‌اند؛ اولی فقط با صفحه‌اش وارد شود. کارِ تازه‌ای شروع نشده است.
```

## 2026-12-31 · A GET gives data

About: `claude/tender-tesla-k25k7k-data`, aacf69d6e. F's own text of 00:48 is not in the repository; the seven conditions are read from mcp's commit 68dee6ebb, which lists them.

```text
برای ۵، F و mcp

حکم: بله برای GET، بعد از یک اصلاح. سه شرط از هفت شرطِ F ساخته شده؛ چهار تای دیگر مالِ body و POST
است و تا آن روز در بسته است.

| شرطِ F | حالا (M) |
|---|---|
| ۱. حق پیش از خواندنِ body، اندازه هنگامِ خواندن | بعداً؛ body خوانده نمی‌شود |
| ۲. هر چه GET نیست same-origin، با kernel | بعداً؛ امروز فقط زیرِ /v1/ نصب می‌شود |
| ۳. «هر کس» فقط با فرمِ یک صفحه body بفرستد | بعداً |
| ۴. Data فقط ۲۰۰ تا ۲۹۹، خطا یعنی Refuse | هست، با test (۴۰۴ به ۵۰۰ تبدیل می‌شود) |
| ۵. دادهٔ آدم هرگز cache نشود | هست، با test، حتی بدونِ private() |
| ۶. GET و PUT روی یک نشانی، دو address | بعداً |
| ۷. Full یعنی 429 با Retry-After | هست، با test؛ ولی اصلاحِ ۱ را ببینید |

بستنِ آن چهار تا: mount هر address با takes یا methodِ غیر از Get را هنگامِ شروع رد می‌کند
(addresses.rs، ensure). برای این رد شدن test پیدا نکردم؛ یکی بیاید.

━━ اصلاح، پیش از merge ━━
۱. Full بیرونِ /v1/ هم JSON می‌دهد، پس بازدیدکننده در مرورگر متنِ خام می‌بیند. بقیهٔ خطاها با is_api
   جدا شده‌اند، این یکی نه. claude/limits (caf673fd5) همین شاخه را با صفحهٔ درست دارد (too_many). دو
   نوشتهٔ یک چیز است و در merge آزمایشی conflict داد: صفحه از limits بماند، گرد کردنِ رو به بالا از
   این‌جا. req.caller() هم از limits؛ این یکی خالی است.

━━ کوچک ━━
- ماژولِ خاموش زیرِ /v1/ هنوز صفحهٔ HTML می‌دهد (addresses.rs، تابعِ caller). commit می‌گوید 404 زیرِ
  /v1/ همه‌جا JSON است. یا درست شود یا جمله دقیق شود.
- پیش‌نمایشِ پیشنهاد زیرِ /v1/ است ولی آدم آن را در مرورگر باز می‌کند. «پیدا نشد» و «خراب شد»ِ آن
  حالا JSON است؛ قبلاً صفحه بود. کم پیش می‌آید، ولی دیدنی است؛ گفته شود.

برای بنیان‌گذار: بخش‌ها حالا می‌توانند به داشبورد داده بدهند و دادهٔ آدم‌ها در راه نگه داشته نمی‌شود.
فرستادنِ داده هنوز بسته است و قدمِ بعدی است.
```

## 2026-12-31 · The door asks: are the three conditions in

About: `claude/door-asks`, 8169ed557, only the difference to 753e947c

```text
برای steward worker 2 و 13

بله، هر سه هست و هر کدام testی دارد که بدونِ آن سرخ می‌شود (از خواندن، نه اجرا): Auto در command.rs،
register_erased · تاییدِ کور در decide.rs · before با زمان در content، dry_run. once_lock.rs هم آمده.
merge فقط همراهِ صفحهٔ برنامهٔ هفته که خودش می‌پرسد؛ تا آن روز نه، همان‌طور که commit می‌گوید.

testها به‌ترتیب: an_effect_an_assistant_reaches_alone_does_not_start ·
a_proposal_without_a_preview_is_not_approved_blind · a_confirmation_is_for_one_try

برای بنیان‌گذار: سه اصلاحی که خواسته بودم انجام شده است. فقط صفحه‌ای مانده که باید تایید را از آدم
بپرسد.
```

## 2026-12-31 · The named read, its inside; journeys let go of licences' crate

About: `claude/named-read-door`, 09308ccef

```text
برای ۵، F و modular

حکم: کارِ اصلی درست است. merge بعد از سه اصلاحِ کوچک و یک تصمیم.

━━ پنج سؤالِ ۵ (M) ━━
- یک snapshot؟ بله. ask روی همان Read و همان transactionِ پرسنده اجرا می‌شود (module_db.rs، Read::ask).
- صاحب خاموش یا بیرون از build: None؛ «پیدا نشد» null و «ردیفی نیست» [] است. سه جوابِ جدا، با test.
- حقِ آدم پرسیده می‌شود؟ نه، عمداً. دو قفل دارد: خطِ asks در manifestِ پرسنده، و gives در صاحب.
  نامِ اعلام‌نشده خطاست.
- حلقه از راهِ نام؟ در اجرا نه: وقتی صاحب جواب می‌دهد، دستش برای پرسیدن خالی است و خطا می‌گیرد. دو
  ماژول می‌توانند از هم بپرسند، ولی زنجیر نمی‌شود. crate هم فقط dev-dependency مانده.
- recordها: هنگامِ load مالِ صاحب است و بعدش، پس از خطا هم، مالِ پرسنده.

━━ سه اصلاح ━━
۱. مقدارِ تو در تو. given هر فیلد را کامل کپی می‌کند (named_read.rs، given). اگر فیلدی خودش object
   باشد، هر چه داخلش است بیرون می‌رود و فهرستِ NAMED_READS آن را نشان نمی‌دهد. هر فیلدِ داده‌شده
   باید ساده باشد: متن، عدد، بله/خیر یا null؛ وگرنه خطا. یک خط و یک test.
۲. دو بار gives برای یک بخش. در اجرا آخری می‌ماند، ولی نگهبان در debt_guard اولی را می‌خواند؛ پس
   فهرست می‌تواند چیزی غیر از واقعیت بگوید. بارِ دوم شروع را متوقف کند.
۳. share_readiness (owner_work.rs) فقط اولین صاحب را برمی‌دارد و بقیه بی‌صدا می‌افتند. و ماژولی که هم
   کمبودِ خودش را می‌گوید و هم reads دارد، به once می‌خورد و سایت بالا نمی‌آید. امروز فقط journeys
   reads دارد، پس کسی نمی‌بیند. یا همه با هم پرسیده شوند، یا بیش از یکی با جملهٔ روشن رد شود.

━━ تصمیمِ باز: صاحب licences را با دست خاموش کند ━━
آن testِ سرخ عوض نشود؛ رفتارِ امروز است. ولی None را هم به «قفل یا نیست» تغییر ندهید: پرسندهٔ
بعدی، proactive از leads، لازم دارد که خاموش یعنی None.
نظرم: manifest همین حالا فرق را می‌گوید. کسی که reads = ["licenses"] دارد، هنگامِ خاموشیِ دستی هم
جواب بگیرد؛ هنگامِ قفل نه. برای بقیه، خاموش یعنی None. برای F؛ اگر F رفتارِ تازه را بخواهد، سؤالِ
بنیان‌گذار است، چون صفحه‌ای بسته می‌شود که امروز باز است.

━━ کوچک ━━
- صفحه می‌گوید ماژولی که از خودش بپرسد هنگامِ شروع رد می‌شود؛ کد چنین چیزی ندارد (Reads::new).
- build با journeys و بدونِ licences: صفحه‌ها 404 می‌دهند، ولی journeys دیگر کمبودی اعلام نمی‌کند؛ پس
  اگر قیمت داشته باشد فروختنی است و چیزی نشان نمی‌دهد. نبودنِ صاحبِ reads هم «کمبود» باشد. می‌تواند
  جدا بیاید.
- اگر پرسنده وسطِ ask آن را رها کند (timeout) و همان Read را ادامه دهد، دستِ صاحب رویش می‌ماند.
  امروز کسی این کار را نمی‌کند؛ یک جمله در توضیح کافی است.
- بلوک، source و sitemap هنوز با Read::begin باز می‌شوند و نمی‌توانند بپرسند؛ خطا می‌گیرند، نه جوابِ
  خالی. درست است.

۲۶۵ خط به‌جای ۱۷۰: با F. من تکهٔ بی‌مصرفی ندیدم که حذفش به ۱۷۰ برساند.

برای بنیان‌گذار: بخش‌ها حالا می‌توانند از هم سؤال کنند، بی‌آنکه به درونِ هم دست بزنند. یک تصمیم مانده:
اگر صاحبِ سایت مجوزها را خاموش کند، صفحهٔ سفرها باز بماند یا نه؛ پیشنهادِ من مثلِ امروز باز ماندن است.
```

## 2026-12-31 · The limits, their inside

About: `claude/limits`, caf673fd5

```text
برای ۵، F و steward worker 1

حکم: بله. کدِ شمارنده درست است. شرط‌ها دربارهٔ اولین مصرف‌کننده و testهاست.

━━ شش سؤالِ ۵ (M) ━━
- دو درخواستِ هم‌زمان: امن. سنجیدن، شمردن و پس دادنِ نیمه‌کاره همه زیرِ یک قفل‌اند و وسطش await نیست
  (limits.rs، take).
- ساعت: از ctx.clock. اگر ساعتِ سرور عقب برود، بیشتر می‌بندد، نه کمتر.
- نقشهٔ پر: اول کهنه‌ها پاک می‌شوند، بعد کلیدِ تازه رد می‌شود. کلیدِ زنده هیچ‌وقت بیرون نمی‌افتد.
- give_back پس از خطا: خودکار نیست. Usedِ رهاشده شمرده می‌ماند؛ پیش‌فرض بسته است. فقط همان استفادهٔ
  خودش را پس می‌دهد و پس از پایانِ پنجره بی‌اثر است.
- hash چه را حفظ می‌کند: نشانی و شماره در log یا record پیدا نمی‌شود و پس از هر شروع بی‌معناست. در
  برابرِ کسی که حافظهٔ برنامه را می‌خواند نه، چون راز هم همان‌جاست. req.caller() تا شروعِ بعد برای هر
  نفر ثابت است؛ پس ماژول آن را ذخیره نکند. این جمله در توضیحش بیاید.
- حقیقتِ دوم: امروز نه، چون هنوز هیچ ماژولی از آن استفاده نمی‌کند. RateLimiterِ سرور همهٔ شمارنده‌های
  امروز را نگه می‌دارد.

━━ شرط‌ها ━━
۱. سه فرمِ shop با هم بیایند، نه یکی‌یکی. سفارش، درخواست و یادداشتِ پرداخت امروز «۶۰ ارسال» را
   مشترک دارند، و سفارش و درخواست «۲۰ خرید» را (server/action.rs، BUYER؛ forms.rs، BuyerLimits). اگر
   یکی زودتر برود، دو شمارنده هست و سقف دو برابر می‌شود.
   در همان merge: BuyerLimits پاک شود. ۶۰ ارسال در یک limitِ جدا که پس داده نمی‌شود؛ دو تای دیگر با
   هم، و پس دادن وقتی چیزی ذخیره نشد.
   این فرم‌ها POST هستند و Address در این شاخه فقط GET است؛ پس بعد از POSTِ mcp.
۲. کلیدِ خالی خطا بدهد؛ شرطِ F است و در این commit هنوز نیست.
۳. دو test کم است: چند thread هم‌زمان روی یک limit با سقفِ N، دقیقاً N قبول؛ و نامِ تکراری شروع را
   متوقف کند (کد دارد، test ندارد).

━━ کوچک ━━
- انتظار رو به پایین گرد می‌شود (as_secs در addresses.rs)؛ کسی که دقیقاً سرِ وقت برگردد شاید یک بارِ
  دیگر رد شود. رو به بالا گرد شود.
- m.limit بعد از نصف شدنِ module.rs در mod.rs بیاید.

برای بنیان‌گذار: شمارندهٔ مشترک درست کار می‌کند و پیش‌فرضش بسته است. سه فرمِ فروشگاه باید با هم به آن
منتقل شوند تا عددهای امروز تغییر نکند.
```

## 2026-12-31 · The cut of module.rs into two files

About: `claude/tender-tesla-k25k7k-module-cut`, b3ded12ee on 6db06c37e

```text
برای ۵، F و mcp

حکم: بله. فقط جابه‌جایی است؛ برای این قدم همین حالا برود.

━━ ۱. فقط جابه‌جایی؟ بله (M) ━━
- هر خطِ فایلِ قدیمی دقیقاً یک بار در یکی از دو فایل هست و ترتیبِ خط‌ها در هر کدام همان است. تنها
  فرق: سه خطِ تازه که گفته شده، و یک خطِ خالی کمتر.
- دید: هیچ pub یا pub(crate) عوض نشده. registry خودش خصوصی است و ModuleRegistry از همان نشانیِ قبلی
  دیده می‌شود. کسی در repo با نشانیِ کامل به ModuleInfo یا Inner نمی‌رسد.
- ترتیبِ ثبت: build یک‌تکه و بی‌تغییر در registry.rs است.
- مثالِ اجراشدنی یا include_str واقعی در فایل نبود؛ تنها موردش یک جمله در توضیح است (mod.rs:88).
  tracing هم نداشت، پس نامی در log عوض نمی‌شود.
- نگهبان‌ها ضعیف نشده‌اند: ۱۱ گرهِ page builder شده ۵ + ۶؛ testِ «public read» حالا فقط registry.rs
  را کنار می‌گذارد، پس mod.rs را هم می‌بیند و سخت‌گیرتر است؛ شمارشِ ثبت همان impl را می‌خواند.

━━ ۲. حلقه، ۱۸٬۰۳۵ به ۱۸٬۰۳۷ (نظر، حرفِ آخر با F) ━━
پذیرفته شود. شمارنده پوشه را یک واحد می‌گیرد (architecture.rs، area = parts[0])؛ حلقهٔ تازه‌ای
نیست، فقط سه خطِ تازه منهای یک خطِ خالی است.
دلیلِ نوشته‌شده در commit («دو فایل همدیگر را نام می‌برند») درست نیست و اصلاح شود. برشِ دیگری سودی
ندارد؛ door-asks دو impl Guarded پشتِ هم را یکی می‌کند و بخشی از این دو خط را پس می‌دهد.

━━ برای کسی که بعدش می‌آید ━━
git فایلِ قدیمی را registry.rs می‌شناسد. پس تغییرهای ModuleBuilder در named-read-door، door-asks و
limits آنجا conflict می‌دهند (با merge آزمایشی دیدم، M). جای درستِ آن‌ها mod.rs است، نه registry.rs.
module.rsِ شاخهٔ تریگرها (#1540) بدونِ conflict می‌نشیند.

نکتهٔ جدا: ways_to_register فقط impl ModuleBuilderِ همین فایل را می‌شمارد. claude/limits در 28aa9870
راهِ تازه‌اش را در limits.rs گذاشته بود و شمرده نمی‌شد. یا در mod.rs بیاید یا شمارنده همهٔ فایل‌ها را
ببیند.

برای بنیان‌گذار: یک فایلِ بزرگِ هسته دو تکه شد تا چند نفر بتوانند هم‌زمان رویش کار کنند.
رفتارِ محصول هیچ تغییری نمی‌کند.
```

## 2026-12-31 · The door asks a person

About: `claude/door-asks`, 753e947c (c4e3b1cc is the kernel's part)

```text
برای ۵ و steward worker 2

حکم: شکل بله. merge هنوز نه: سه شرط، و کارِ ناتمامی که خودِ commit هم گفته.

━━ آنچه درست است ━━
- تاییدِ inbox رد می‌شود و دوباره پرسیده نمی‌شود: decide.rs:123-126، authorize و بعد run. همان
  بررسی‌های قبلی را دارد (M). authorize فقط داخلِ kernel دیده می‌شود (command.rs:321).
- Outward و Money بدونِ OnceBy نوشته نمی‌شوند (command.rs:35-37)؛ فیلدِ قفل باید اجباری باشد (:268-275).
- قفلِ content.post.send داخلِ write است: وضعیت پس از گرفتنِ قفلِ نوشتن خوانده می‌شود (M). دو
  درخواستِ هم‌زمان یک ارسال می‌سازند.
- Guarded اثر را عبور می‌دهد (module.rs:592)؛ ماژول آن را گم نمی‌کند.

━━ شرط‌ها ━━
۱. دستیار با commandِ Auto از در رد می‌شود. در فقط از Person می‌پرسد (command.rs:303) و gate برای
   Auto اجازه می‌دهد (:357). صفحه می‌گوید کارِ دستیار پیشنهاد می‌شود، ولی فقط Ask پیشنهاد می‌شود.
   register رد کند: اثرِ Outward، Money یا Erases، همراهِ Auto، وقتی Agent در CALLERS است. یک test.
۲. تاییدِ کور. submit بدونِ dry run چیزی ثبت نمی‌کند (proposal.rs:346-355)، ولی propose مستقیم این
   را نمی‌سنجد و inbox فقط preview را نشان نمی‌دهد (:546-549). decide بعدش اجرا می‌کند. برای
   commandی که اثر گفته، decide هم مثلِ در، بدونِ preview با NoPreview رد کند.
۳. ارسالِ دوباره با again. پس از پایانِ unclear، dry_run می‌گوید before: null، مثلِ بارِ اول
   (content/src/lib.rs، dry_run). پس اگر ارسالِ دوم هم unclear تمام شود، همان درخواست با همان confirm
   بارِ سوم می‌فرستد. before همان ردیفِ قبلی باشد، با زمانش؛ آن‌وقت confirm عوض می‌شود.

━━ ناتمام (M) ━━
- FREE در core/tests/door_asks.rs:62, 69, 83 هست ولی تعریف نشده؛ آن فایل build نمی‌شود.
- once_lock.rs که command.rs و صفحه نامش را می‌برند، در شاخه نیست. تا نیاید «قفل» فقط یک جمله است.
- صفحهٔ برنامهٔ هفته (week/logic.ts:73) هنوز confirm نمی‌فرستد و 409 می‌گیرد. در همان merge بیاید.

━━ کوچک ━━
- contract: Effect برای مقدارِ ناشناخته Unknown دارد، OnceBy ندارد؛ یک نوعِ تازه، خواندنِ کلِ فهرست
  را در برنامهٔ قدیمی خطا می‌کند.
- list_for حالا commandهای JOBS را از فهرستِ آدم برمی‌دارد. درست است، ولی رفتارِ جداست؛ در release
  note بیاید.

برای F: بینِ دیدنِ کارت در inbox و تایید، preview ممکن است عوض شده باشد و decide آن را نمی‌سنجد. در
پنجره می‌سنجیم، در inbox نه. نظرم: قدمِ بعد، decide هم confirm بگیرد؛ این merge را نگه ندارد.

برای بنیان‌گذار: از این به بعد هر پیام، پرداخت یا پاک کردن، اول دقیقاً نشان داده می‌شود و بعد تایید
می‌خواهد. طرح خوب است، ولی هنوز آمادهٔ ورود نیست.
```

## 2026-12-31 · The stamp's triggers in one write

About: `try/triggers-one-write`, dc3632e1 (#1540)

```text
برای ۵ و steward worker 2

حکم: بله. یک جملهٔ توضیح اصلاح شود.

- دو شروعِ هم‌زمان: امن. هر دو شاید «نیست» بخوانند، ولی نوشتن‌ها پشتِ هم‌اند و هر دستور
  IF NOT EXISTS دارد (shape_stamp.rs:57-71).
- افتادن وسطِ کار، دیسکِ پر: یک transaction است؛ یا همه یا هیچ. خطا شروع را متوقف می‌کند و شروعِ بعد
  از نو می‌سازد. از قبل بهتر است؛ قبلاً نیمه‌کاره می‌ماند.
- دیتابیسِ قدیمی یا نیمه‌کاره: فقط آنچه نیست ساخته می‌شود. متنِ triggerها همان v0.18.52 است.
- سایتِ بزرگ: ساختنِ trigger ردیف‌ها را نمی‌خواند، پس زمانش به تعدادِ ردیف بستگی ندارد (J). عددِ
  صفحهٔ steward: شروع ۰٫۶ ثانیه، کلِ قطعی ۱٫۶، روی دیسکِ کندِ ساختگی.
- testها: چیزی ضعیف نشده. testهای kernel که خودشان ensure_table را صدا می‌زنند حالا بدونِ trigger
  می‌نویسند؛ هیچ‌کدام trigger را نمی‌سنجید.

اصلاح: shape_stamp.rs:29-30 می‌گوید نوشتنِ برنامهٔ دیگر «cannot fail it». درست نیست: بیش از ۵ ثانیه
(db.rs، busy_timeout) شروع خطا می‌دهد. بنویس «waited for, up to five seconds».

پیشنهاد، نه شرط: یک test با دو pool روی یک فایل که هم‌زمان ensure را صدا بزنند.

یک فرقِ بی‌اثر: در سایتِ تازه این triggerها حالا بعد از triggerهای setupِ ماژول ساخته می‌شوند. هر کدام
جدولِ دیگری را می‌نویسد، پس ترتیب مهم نیست (J).

برای بنیان‌گذار: اولین به‌روزرسانیِ سایت‌های قدیمی کوتاه‌تر می‌شود. اگر وسطِ کار قطع شود، چیزی
نیمه‌کاره نمی‌ماند.
```

## 2026-12-31 · Step 5: limits, the names

About: `claude/limits`, 28aa9870, and `docs/handover/2026-12-31-limits/` on `steward` (cb763855). F's answer to it was not on `claude/f-answers` (cc542819) when this was written; where F differs, F's word holds.

```text
برای ۵ و steward worker 1

حکم: بله، با تغییر. نامِ sdk همان یکی بماند: Limit.

   m.limit(Limit::per_caller("sends", 60, ten_minutes));
   m.limit(Limit::per_caller_and_key("subjects", 5, ten_minutes));
   m.limit(Limit::per_key("codes", 5, hour));
   m.limit(Limit::per_site("codes_site", self.codes_per_hour, hour));

   let taken = req.take(&[("subjects", cart), ("orders", "")])?;
   taken.give_back();        // فقط وقتی نباید شمرده شود

━━ چهار سؤال ━━
۱. نشانیِ فرستنده: به ماژول داده نشود؛ دادهٔ شخصی است و سر از log یا record درمی‌آورد. ماژول فقط
   می‌گوید per_caller. سرور آن را در Request می‌گذارد، از همان ClientKey (forms.rs)، و فیلدش خصوصی
   است. کلیدهای دیگر را kernel hash کند، مثلِ BuyerLimits.
۲. فقط خطاها، و پس دادن: هر دو یک کارند. اول take، بعد give_back اگر نباید شمرده شود (رمز درست بود،
   چیزی ذخیره نشد). اگر ماژول یادش رفت یا وسطش خطا خورد، شمرده می‌ماند؛ یعنی پیش‌فرض بسته است.
۳. سقف از config: چیزی در kernel نمی‌خواهد. number همین حالا مقدارِ زمانِ اجراست و register(&self)
   به فیلدِ ماژول دسترسی دارد. Appointments یک فیلد بگیرد، پیش‌فرض ۳۰، و سرور از
   [appointments] codes_per_hour پرش کند. نامِ کلیدِ config عوض نشود.
۴. چند سقف با هم: take یک فهرست می‌گیرد، زیرِ یک قفل: اول همه سنجیده، بعد همه شمرده. جوابِ پر،
   بلندترین انتظار است. آنچه همیشه باید شمرده شود (۶۰ ارسالِ خریدار) یک takeِ جدا است.

━━ شرط‌ها ━━
- RateLimiter همین کار را در server/forms.rs می‌کند (M). به kernel منتقل شود، دومی نوشته نشود.
- نقشهٔ پر، کلیدِ تازه را رد کند؛ window صفر و نامِ تکراری شروع را متوقف کنند؛ زمان از ctx.clock.
- جملهٔ «what must last is a column of the module's own table» عملی نیست: SideTable فقط Id و Moment
  دارد (side_table.rs، Column). بنویس: از recordها شمرده شود، Records::count.
- Address امروز فقط GET است (server/addresses.rs، get(handler))، ولی مصرف‌کننده‌های این صفحه تقریباً
  همه POST هستند (M). پس داخلش با اولین POST نوشته شود، نه پیش از آن؛ todo! وارد dev نشود.
- سقفِ «۵ کد در ساعت برای هر شماره» امروز میانِ نوبت و ورودِ عضو مشترک است (booking.rs:809). اگر هر
  کدام سقفِ خودش را بگیرد، دو برابر می‌شود. این سقف مالِ کسی است که کد را می‌فرستد، نه مالِ نوبت.
- متنِ «پر» امروز در نوبت و فروشگاه فرق دارد و فروشگاه فرم را با نوشته‌ها برمی‌گرداند. ماژول بتواند
  Refuse::Full(wait) را خودش بگیرد؛ وگرنه رفتار عوض می‌شود.
- «هم‌زمان» (یک upload در لحظه) در این قدم نیاید؛ امروز هیچ ماژولی آن را نمی‌خواهد.

برای F: سقف kernel هست؟ نظرم بله: شمارنده و پنجرهٔ زمان سازوکارند (KERNEL.md، Mechanism or meaning).
نام‌های take، give_back و Refuse::Full هم با تو.

برای بنیان‌گذار: جلوی تکرارِ زیاد (پیامک، فرم، رمزِ غلط) یک‌جا و برای همهٔ بخش‌ها یکسان گرفته
می‌شود. عددهای امروز عوض نمی‌شوند.
```

## 2026-12-31 · Step 3: settings of a module, two additions to F's answer

About: `docs/leaves/module-settings.md`, a7a99ca4

```text
برای ۵ و provision-fixes

با چهار شرطِ F موافقم. دو نکتهٔ تازه:
- read.settings روی Readی که از pool باز شده باید خطا بدهد، نه پیش‌فرض: چنین Readی ماژولش را
  نمی‌شناسد (module_db.rs، Read::begin). و خواندنِ خودِ ماژول وقتی خاموش است کار کند، چون Readiness
  همان وقت پرسیده می‌شود؛ بستن فقط در APIِ تنظیمات است.
- country، currency و timezone ردیفِ همان جدول‌اند ولی گروه نیستند، پس بررسیِ «گروهِ تکراری» آن‌ها را
  نمی‌بیند. این سه نام رزرو شوند. و Site در ماژولِ seo هم هست (head.rs:25)؛ SiteFacts روشن‌تر است.

برای بنیان‌گذار: هر بخش تنظیماتِ خودش را خواهد داشت و کشور، پول و ساعتِ سایت را از یک جا می‌خواند.
دادهٔ سایت‌های امروز عوض نمی‌شود.
```
