# UI engine: reference document

> **Two texts, one document. The Persian text is the original, written by F and approved by the founder; the English text below it is a faithful translation for the sessions that work in English. Where the two differ, the Persian counts.** Point 11 is still open. Other designs refer to this document. Decision row: FD-81 in `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`.

<div dir="rtl" lang="fa">

## سند مرجعِ موتور رابط. نوشتهٔ F، با تأیید بنیان‌گذار، ۲۸ دسامبر ۲۰۲۶ (متن کامل، بدون تغییر)

به نشست ۵، از بنیان‌گذار. سند مرجعِ موتور رابط. نوشتهٔ F، با تأیید من.
نشست ۳ آن را در مخزن بگذارد؛ طرح‌های دیگر به آن ارجاع بدهند. بین نشست‌ها پخش کن.

۱. هدف
یک موتور که هر صفحه‌ای را، با هر طراحی، حرکت و تعامل، به‌شکل داده توصیف و رسم کند؛ برای
داشبورد و سایت هر دو؛ وصل به داده، فرمان و گردش کار؛ قابل کار برای آدم و هوش مصنوعی.

۲. تصمیم‌های من
- همهٔ قابلیت‌ها باز است. هفت ممنوعیتِ قبلی برداشته شد، از جمله FD-18 (بدون بوم آزاد).
- آزادی و کیفیت هم‌وزن‌اند: هر قابلیت با سنجشِ ماشینیِ خودش می‌آید.
- هنوز سایتی تحویل نشده؛ قالب تا درست شدن آزادانه عوض می‌شود.
- زمان‌بندی نمی‌خواهم؛ هر کار صاحب دارد و نتیجه‌اش را می‌بینم.

۳. موتور از چه ساخته شده
  گره (با شناسهٔ ثابت) · سبک (پله یا مقدار آزاد) · خواندن (داده، با اجازهٔ بررسی‌شده) ·
  کنش (نام یک فرمان) · انتخاب (آنچه بازدیدکننده در صفحه عوض می‌کند) · تکه (چیدمانِ نام‌دار) ·
  ظاهر · جا (منو، خانه، جای نام‌دار) · قطعهٔ کددار (نام‌دار، نوع‌دار، شمرده‌شده).
ماژول با یک ثبت صفحه، خواندن، کنش و جای خودش را می‌آورد.
همه با سه عمل کار می‌کنند: افزودن، حذف، جابه‌جایی با شناسه. دستیار عدد و نشانی نمی‌نویسد.

۴. ثابت می‌ماند
قاعده‌های ایران (هیچ منبع خارجی)؛ داده فقط از خواندن و منطق فقط در فرمان؛ اجازه = Caller؛
«حرکت کمتر» = بدون حرکت؛ هر حرکتِ بیش از پنج ثانیه راه توقف دارد.

۵. قالبِ مقدار آزاد
- هر کلیدِ سبک: رشته = پله (مثل امروز)، شیء = مقدار آزاد. ذخیره‌شده‌های امروز معتبر می‌مانند.
- سه نوع، عدد + واحد از فهرست بسته؛ هرگز رشتهٔ CSS، calc، var یا url:
    طول {"len": n, "unit": "px|rem|%|vw|svh|ch"} با کف و سقف · زاویه {"deg": n} ·
    رنگ {"l","c","h","a"} در OKLCH یا {"role": "..."}
- رنگ آزاد: {"light": .., "dark": ..}؛ dark نبود، Rust می‌سازد. هر دو سنجیده می‌شود.
- گرادیان: {"kind": "linear|radial", "angle": .., "stops": [..]} حداکثر پنج ایستگاه.
- با عوض شدنِ ظاهر: پله عوض می‌شود، مقدار آزاد می‌ماند؛ سنجش دوباره؛ ویرایشگر «برگشت به پله» دارد.
- CSS را فقط Rust می‌سازد.

۶. قالبِ لایه
- shift: گره در جریان می‌ماند، فقط دیده‌شدنش جابه‌جا می‌شود.
    "shift": {"inline": طول, "block": طول}, "rotate": زاویه
- layer: گره روی نزدیک‌ترین ظرفِ خودش می‌نشیند.
    "layer": {"at": {"inline": "start|center|end", "block": "start|center|end"},
              "offset": {"inline": طول, "block": طول}, "z": −۲ تا ۱۰, "decorative": bool}
  همیشه نسبت به ظرف و منطقی (نه چپ و راست)؛ ترتیبِ خواندن = ترتیبِ سند؛ تزئینی فقط برای
  گرهٔ بدون متن و کنش؛ در عرض گوشی می‌تواند به جریان برگردد.
- شکل: "clip" با نام از فهرست. مسیرِ آزاد فعلاً نه.

۷. سنجش کیفیت
  رنگ و گرادیان → خواناییِ متن · شیشه → خوانایی روی سیاه و سفید، جایگزینِ مات ·
  لایه → متن و دکمه پوشیده نشود · مقدار آزاد → عرض ۳۶۰ نشکند · حرکت → توقف و «حرکت کمتر» ·
  ویدئو و قلم → وزن، منبع فقط سایت · انتخاب → صفحه‌کلید و صفحه‌خوان.
قابلیتِ بدون سنجش به dev نمی‌رود. engine-spec بررسی‌کننده را از «ممنوع» به «سنجش» می‌برد.

۸. ترتیب کار
الف. نیمه‌تمام‌ها به dev.
ب.  کل کارت یک پیوند؛ هدرِ ثابت برای بسته.
ج.  ماژول صفحه، خواندن و کنش خودش را بیاورد (اول: فهرست کالای فروشگاه).
د.  سبکِ باز: شیشه، لایه و شکل، حرکت پیوسته، جلوهٔ نشانگر، رنگ و قلم آزاد، ویدئو.
ه.  خواندنِ محاسبه‌شده و انتخاب در صفحه (اول: روز و ساعتِ رزرو).
و.  الگوهای داشبورد؛ هر صفحه با رفتنِ ماژولش به پوشهٔ خودش.
ز.  ظاهرِ تازهٔ داشبورد روی همین موتور.
ح.  قطعهٔ کددار و عاملِ برنامه‌نویس.
«ج» و «د» هم‌زمان می‌روند.

۹. عددهای پایان
بخش‌های مرجع ۱۸ از ۶۱ → همه جز قطعهٔ کددار · داشبورد از داده ۲ تا ۵ از ۶۸ → هر صفحهٔ غیرخاص ·
فایل مشترکِ ماژول تازه ۱۱ → فهرست ساخت و دو فهرست بازبینی · حالتِ دست‌ساز ۷/۳۱/۹۵ → ۰ ·
قابلیتِ بازِ بدون سنجش → ۰.

۱۰. طرح حرکت (نشست ۲)
توقف: یک دکمه برای کل سایت، در قاب، با صفحه‌کلید. سقف اسکریپت: همان، خام.
واژه‌ها: بی‌حرکت / شناور / چرخان / روان؛ آرام / معمولی؛ مدتِ آزاد با کفِ ایمن.

۱۱. هنوز باز
صفحه‌ای که در سنجش رد شد: منتشر نشود، یا با هشدار منتشر شود. تا جواب من، «رد» بسازید.

جواب بده: هر بند، صاحبش.

</div>

---

## Reference document of the interface engine. Written by F, approved by the founder, 28 December 2026 (English version, faithful)

To session 5, from the founder. The reference document of the interface engine. Written by F, with my approval.
Session 3 puts it in the repository; other designs refer to it. Distribute it among the sessions.

**1. Goal**
One engine that describes and draws any page, with any design, motion and interaction, as data; for the dashboard and the site alike; connected to data, commands and workflow; workable for people and for artificial intelligence.

**2. My decisions**
- Every capability is open. The seven earlier prohibitions are lifted, including FD-18 (no free canvas).
- Freedom and quality weigh the same: every capability arrives with its own machine measurement.
- No site has been handed over yet; the format may change freely until it is right.
- I do not want timelines; every task has an owner and I see its result.

**3. What the engine is made of**
  node (with a stable id) · style (a step or a free value) · read (data, with a checked permission) · action (the name of a command) · choice (what the visitor changes on the page) · piece (a named layout) · look · place (menu, home, a named place) · coded part (named, typed, counted).
A module brings its own page, read, action and place with one registration.
All of them work with three operations: add, remove, move by id. The assistant writes no number and no address.

**4. What stays fixed**
The Iran rules (no foreign source); data only from reads and logic only in commands; permission = Caller; "reduced motion" = no motion; every movement longer than five seconds has a way to stop it.

**5. Format of the free value**
- Every style key: a string = a step (as today), an object = a free value. Today's stored values stay valid.
- Three kinds, a number plus a unit from a closed list; never a CSS string, calc, var or url:
    length {"len": n, "unit": "px|rem|%|vw|svh|ch"} with a floor and a ceiling · angle {"deg": n} ·
    colour {"l","c","h","a"} in OKLCH or {"role": "..."}
- Free colour: {"light": .., "dark": ..}; if dark is missing, Rust makes it. Both are measured.
- Gradient: {"kind": "linear|radial", "angle": .., "stops": [..]}, at most five stops.
- When the look changes: a step changes, a free value stays; measured again; the editor has "back to a step".
- Only Rust makes CSS.

**6. Format of the layer**
- shift: the node stays in the flow, only its appearance is moved.
    "shift": {"inline": length, "block": length}, "rotate": angle
- layer: the node sits on its nearest container.
    "layer": {"at": {"inline": "start|center|end", "block": "start|center|end"},
              "offset": {"inline": length, "block": length}, "z": -2 to 10, "decorative": bool}
  Always relative to the container and logical (not left and right); reading order = document order; decorative only for a node with no text and no action; at phone width it may return to the flow.
- Shape: "clip" with a name from a list. A free path, not for now.

**7. Quality measurement**
  colour and gradient → readability of text · glass → readability on black and white, an opaque fallback ·
  layer → text and buttons are not covered · free value → does not break at width 360 · motion → stop and "reduced motion" ·
  video and font → weight, source only the site · choice → keyboard and screen reader.
A capability without measurement does not go to dev. engine-spec moves the checker from "forbidden" to "measured".

**8. Order of work**
A. The half-finished work to dev.
B. The whole card one link; a fixed header for the package.
C. A module brings its own page, read and action (first: the shop's product list).
D. The open style: glass, layer and shape, continuous motion, pointer effect, free colour and font, video.
E. Computed read and choice on the page (first: the booking's day and hour).
F. Dashboard patterns; each page goes to its own folder when its module goes.
G. The dashboard's new look on this same engine.
H. The coded part and the programmer agent.
"C" and "D" go at the same time.

**9. End numbers**
Reference sections 18 of 61 → all except the coded part · dashboard from data 2 to 5 of 68 → every non-special page ·
shared files for a new module 11 → the build list and two review lists · hand-made state 7/31/95 → 0 ·
open capability without measurement → 0.

**10. Motion design (session 2)**
Stop: one button for the whole site, in the frame, with the keyboard. Script ceiling: the same, raw.
Words: still / floating / turning / flowing; calm / normal; free duration with a safe floor.

**11. Still open**
A page that failed measurement: not published, or published with a warning. Until my answer, build "refused".

Answer: every point, its owner.
