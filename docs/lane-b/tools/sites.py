def item(name, price, desc=""): return {"name": name, "price": price, **({"description": desc} if desc else {})}
# slots a site order fills; the default is the sample
def v(key, sample): return "{{%s|%s}}" % (key, sample)
def slots(name, city, mobile, address, hours, tagline):
    return dict(N=v("business_name", name), C=v("city", city), M=v("mobile", mobile), A=v("address", address), H=v("hours", hours), T=v("tagline", tagline))
def grad(i, a, b_, x2=0, y2=1): return f'<linearGradient id="{i}" x1="0" y1="0" x2="{x2}" y2="{y2}"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b_}"/></linearGradient>'
def shadow(x, y, rx, o=.22): return f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{rx*.16:.0f}" fill="#000" opacity="{o}"/>'
def leaf(x, y, ang, L, c, c2="#ffffff"): return f'<g transform="translate({x} {y}) rotate({ang})"><path d="M0 0C{L*.3} {-L*.3} {L*.8} {-L*.25} {L} 0C{L*.8} {L*.25} {L*.3} {L*.3} 0 0z" fill="{c}"/><path d="M4 0H{L*.85}" stroke="{c2}" stroke-width="3" opacity=".35"/></g>'

# ---------------- café: the printed menu is the first screen -----------------
C = "showcase-cafe"
def cup(x, y, k, body, dark):
    return (f'<g transform="translate({x} {y}) scale({k})">' + shadow(0, 118, 175) +
      '<ellipse cy="100" rx="160" ry="34" fill="#fdf8ef"/><ellipse cy="94" rx="112" ry="20" fill="#e6d8c0"/>' +
      f'<path d="M112-42c92-18 96 96 -14 92" fill="none" stroke="{dark}" stroke-width="30" stroke-linecap="round"/>' +
      f'<path d="M-122-62h244c0 110-52 158-122 158S-122 48-122-62z" fill="{body}"/><path d="M30-62h92c0 100-42 152-100 158 36-34 48-84 8-158z" fill="{dark}" opacity=".35"/>' +
      '<ellipse cy="-62" rx="122" ry="30" fill="#f7efe2"/><ellipse cy="-60" rx="104" ry="23" fill="#8a5230"/>' +
      '<path d="M0-44c-34-10-56-24-36-34 16-6 30 2 36 8 6-6 20-14 36-8 20 10-2 24-36 34z" fill="#f3e2c4"/>' +
      '<path d="M-36-112c-30-34 26-52-4-96M34-108c-24-30 30-52 0-104" fill="none" stroke="#c9ab85" stroke-width="10" stroke-linecap="round" opacity=".8"/></g>')
bean = lambda x, y, a: f'<g transform="translate({x} {y}) rotate({a})"><ellipse rx="22" ry="15" fill="#4a2a18"/><path d="M-18 0c12-10 24 10 36 0" stroke="#c59a72" stroke-width="3" fill="none"/></g>'
planks = "".join(f'<rect y="{y}" width="1600" height="151" fill="{c}"/><path d="M{(y*7)%900} {y+40}h{380}M{(y*13)%1100} {y+72}h{220}" stroke="#000" opacity=".12" stroke-width="3"/>' for y, c in zip(range(0, 900, 150), ["#8a5a38", "#7c4f30", "#865634", "#794c2e", "#83532f", "#76492b"]))
croissant = shadow(0, 60, 150) + '<path d="M-150 30c0-70 70-105 150-105s150 35 150 105c-30 14-55 2-68-16-20 30-48 40-82 40s-62-10-82-40c-13 18-38 30-68 16z" fill="#d9912f"/>' + "".join(f'<path d="M{x}-62q{d} 40 {d//2} 96" stroke="#9c5a17" stroke-width="7" fill="none" stroke-linecap="round"/>' for x, d in ((-62, -22), (0, 0), (62, 22))) + '<path d="M-96-38q96-52 192 0" stroke="#f4c273" stroke-width="10" fill="none" stroke-linecap="round"/>'
pot = shadow(0, 150, 130) + '<path d="M-92 140h184l-24-190h-136z" fill="#2f5d50"/><path d="M10 140h82l-24-190h-30z" fill="#000" opacity=".18"/><path d="M-70-50h140l-14-46h-112z" fill="#3f7565"/><circle cy="-114" r="20" fill="#c9772e"/><path d="M-68-30c-90-8-90 100 6 112" fill="none" stroke="#2f5d50" stroke-width="26" stroke-linecap="round"/><path d="M76-10l74-58 16 16-72 96z" fill="#2f5d50"/>'
plant = "".join(leaf(1548, 40, a, L, c) for a, L, c in ((100, 240, "#3d6b3a"), (135, 280, "#56874a"), (170, 250, "#2f5a30"), (75, 180, "#6b9a57")))
svg(C, "table", 1200, 900, planks + plant.replace("1548", "1148") + f'<g transform="translate(200 290) scale(1.3)">{pot}</g>' + cup(390, 640, 1.35, "#b4532a", "#7d3417") + cup(790, 330, 1.2, "#f1e6d2", "#c7b394") + f'<g transform="translate(870 670) rotate(-8) scale(1.25)"><ellipse cy="30" rx="200" ry="86" fill="#fdf8ef"/>{croissant}</g>' + "".join(bean(x, y, a) for x, y, a in ((150, 800, 20), (200, 835, -40), (600, 520, 70), (645, 565, 10), (1100, 470, -20), (1050, 525, 55), (520, 150, 30), (1000, 140, -60), (600, 840, 15))))
q = slots("کافه چهارسو", "شهر نمونه", "0900-000-0000", "خیابان نمونه، نبش چهارسو، پلاک ۴ (نشانی نمونه)", "شنبه تا چهارشنبه ۸ تا ۲۳، پنجشنبه و جمعه ۹ تا ۲۴", "قهوه و نان روز")
site(C, ["leads"], "fa",
  {"primary": "#3B2416", "accent": "#C9772E", "look": "editorial", "type_pair": "lalezar-vazirmatn", "roundness": "sharp", "density": "compact", "motion": "expressive", "palette": {"ground": "#F7EEDD"}},
  {"header_variant": "centered", "menu": [{"label": "فهرست", "href": "#menu"}, {"label": "از دانه تا فنجان", "href": "#bean"}, {"label": "کجاییم", "href": "#where"}], "footer_variant": "simple", "footer_credit_hidden": True, "footer_note": "سایت نمونه است: کافه، قیمت‌ها و نشانی ساختگی‌اند."},
  [ S(H(q["N"], 1, size="display"), P("از ۸ صبح تا ۱۱ شب · قهوهٔ تازه‌برشته، نان همان روز · " + q["C"], "lead"), spacing="tight"),
    S(GRID({"base": "1", "tablet": "2"},
        b("services", {"title": "گرم", "items": [item("اسپرسو", "۷۵"), item("آمریکانو", "۸۵"), item("کاپوچینو", "۱۱۵", "شیر کامل یا گیاهی"), item("لاته", "۱۲۰"), item("چای زعفرانی", "۷۰"), item("شکلات داغ", "۱۳۰")]}, variant="list"),
        b("services", {"title": "سرد", "items": [item("آیس لاته", "۱۳۵"), item("کلدبرو", "۱۴۵", "هجده ساعت دم‌کشیده"), item("لیموناد نعنا", "۹۵"), item("شربت خاکشیر", "۸۰"), item("آفوگاتو", "۱۵۰")]}, variant="list")),
      id="menu", spacing="tight"),
    S(GRID({"base": "1", "tablet": "2"}, b("services", {"title": "از تنور", "items": [item("کروسان کره‌ای", "۱۱۰"), item("کیک هویج و گردو", "۱۴۰"), item("نان دارچینی", "۹۵"), item("املت سبزی با نان", "۱۸۵", "تا ساعت ۱۲")], "note": "قیمت‌ها به هزار تومان و نمونه‌اند."}, variant="list"),
      IMG("table.jpg", "نقاشی میز چوبی کافه با قهوه‌جوش، دو فنجان، کروسان و دانهٔ قهوه")), spacing="tight"),
    S(H("از دانه تا فنجان"), b("steps", {"label": "از دانه تا فنجان", "items": [{"title": "برشته‌کاری", "text": "دوشنبه‌ها، در مقدار کم."}, {"title": "آسیاب", "text": "همان لحظهٔ سفارش."}, {"title": "دم", "text": "با دستگاه یا قطره‌ای."}, {"title": "فنجان", "text": "داغ، سر میز شما."}]}), id="bean", band="brand", spacing="loose"),
    S(GRID({"base": "1", "tablet": "2"},
        STACK(H("کجاییم"), b("contact", {"address": q["C"] + "، " + q["A"], "mobile": q["M"], "phone": "{{phone?}}"}), BTN("تماس بگیرید", "tel:{{mobile_tel|09000000000}}")),
        STACK(H("ساعت‌ها"), b("hours", {"rows": [{"days": "روزها", "hours": q["H"]}]}, variant="table"))), id="where", band="inverse", spacing="loose")],
  {"name": q["N"], "tagline": q["T"], "primary_color": "#3B2416"})

# ---------------- guesthouse: English, left to right, picture first ----------
G = "showcase-guesthouse"
star = "".join(f'<circle cx="{(x*173)%1600}" cy="{(x*97)%300}" r="{1.5+(x%3)}" fill="#fff" opacity=".8"/>' for x in range(1, 44))
def arch(x, y, w, h, lit): return f'<path d="M{x} {y}v{-(h-w/2)}a{w/2} {w/2} 0 0 1 {w} 0v{h-w/2}z" fill="{"#f6c96b" if lit else "#2c1f1a"}"/><path d="M{x+w/2} {y}v{-h+4}M{x} {y-h*.45}h{w}" stroke="#5a3a2a" stroke-width="5"/>'
bricks = "".join(f'<path d="M{x} {y}h34" stroke="#8a5a38" stroke-width="5" opacity=".35"/>' for i, y in enumerate(range(300, 500, 26)) for x in range(520 + (i % 2) * 40, 1420, 92))
tree = lambda x, y, k: f'<g transform="translate({x} {y}) scale({k})">' + shadow(0, 4, 90) + '<path d="M-8 0V-110M0-70l40-40M0-90l-36-36" stroke="#4a2f20" stroke-width="14" fill="none"/>' + "".join(f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="{c}"/>' for cx, cy, r, c in ((0, -170, 74, "#2f5a44"), (-56, -130, 52, "#3d6b4a"), (58, -136, 56, "#3a6347"))) + "".join(f'<circle cx="{cx}" cy="{cy}" r="10" fill="#d8483a"/>' for cx, cy in ((-40, -160), (30, -200), (66, -130), (-6, -118), (10, -170))) + '</g>'
svg(G, "house", 1600, 900, '<defs>' + grad("sky", "#152238", "#b9695a") + grad("wall", "#d9a471", "#a86f48") + '</defs><rect width="1600" height="900" fill="url(#sky)"/>' + star +
  '<circle cx="1360" cy="150" r="62" fill="#f8e3ae"/><circle cx="1384" cy="136" r="52" fill="#1d2b44"/>' +
  '<path d="M0 470l190-130 170 90 240-170 260 180 210-110 230 130 300-150v280H0z" fill="#5b4157"/><path d="M0 520l300-90 280 80 330-120 300 120 390-60v110H0z" fill="#44324a"/>' +
  '<path d="M520 270h900v260H520z" fill="url(#wall)"/><path d="M620 270a150 125 0 0 1 300 0zM960 270a100 84 0 0 1 200 0z" fill="#c28a5c"/><path d="M770 146v-46M1060 188v-34" stroke="#f2c36b" stroke-width="10"/>' + bricks +
  '<path d="M1250 70h120v460h-120z" fill="#b47a4f"/><path d="M1232 70h156v22h-156zM1232 190h156v18h-156z" fill="#8a5a38"/>' + "".join(f'<rect x="{x}" y="100" width="14" height="82" rx="7" fill="#3b2b22"/>' for x in (1272, 1303, 1334)) +
  "".join(arch(x, 530, 92, 180, lit) for x, lit in ((570, True), (710, False), (850, True), (990, True), (1130, False))) +
  '<path d="M500 530h940v16H500z" fill="#8a5a38"/><rect y="546" width="1600" height="354" fill="#4a3128"/>' + "".join(f'<path d="M800 546L{x} 900" stroke="#6b4632" stroke-width="3"/>' for x in range(-400, 2100, 190)) + "".join(f'<path d="M0 {y}h1600" stroke="#6b4632" stroke-width="3"/>' for y in (580, 630, 710, 820)) +
  tree(1490, 640, 1.25) + tree(420, 560, .8))
def room(wall, floor, quilt, beds, sky):
    w = 470 // beds
    return ('<defs>' + grad("w", wall, "#000000") + grad("s", sky, "#f4d9a8") + '</defs>' + f'<rect width="800" height="600" fill="{wall}"/><rect width="800" height="600" fill="url(#w)" opacity=".22"/>' +
      f'<rect y="430" width="800" height="170" fill="{floor}"/>' + "".join(f'<path d="M{x} 430l{(x-400)*.4:.0f} 170" stroke="#000" opacity=".18" stroke-width="3"/>' for x in range(0, 801, 80)) +
      '<path d="M560 300V140a80 80 0 0 1 160 0v160z" fill="url(#s)"/><path d="M640 60v240M560 190h160M560 300h160" stroke="#6b4632" stroke-width="9" fill="none"/><path d="M548 304h184v14H548z" fill="#6b4632"/>' +
      '<path d="M120 0v70" stroke="#3b2b22" stroke-width="4"/><path d="M80 120l40-52 40 52z" fill="#c9772e"/><circle cx="120" cy="128" r="14" fill="#ffe3a0"/>' +
      '<ellipse cx="390" cy="520" rx="330" ry="56" fill="#8f2f2a"/><ellipse cx="390" cy="520" rx="270" ry="42" fill="none" stroke="#e8c27a" stroke-width="7" stroke-dasharray="18 14"/>' +
      "".join(f'<g transform="translate({60+i*(w+16)} 330)">' + shadow(w/2, 168, w*.55) + f'<rect x="6" y="-40" width="{w-12}" height="90" rx="30" fill="#6b4632"/><rect width="{w}" height="150" rx="18" fill="#f7efe2"/><rect y="62" width="{w}" height="94" rx="14" fill="{quilt}"/><rect y="62" width="{w}" height="18" fill="#fff" opacity=".35"/><rect x="18" y="12" width="{max(w//2-22,44)}" height="40" rx="18" fill="#fff"/><rect x="{w//2+4}" y="12" width="{max(w//2-22,44)}" height="40" rx="18" fill="#e8c27a"/><path d="M10 156v18M{w-10} 156v18" stroke="#4a2f20" stroke-width="10"/></g>' for i in range(beds)) +
      '<g transform="translate(730 440)">' + shadow(0, 70, 56) + '<path d="M-34 0h68l-10 70h-48z" fill="#b4532a"/>' + leaf(0, 0, -130, 90, "#3d6b4a") + leaf(0, 0, -90, 110, "#56874a") + leaf(0, 0, -50, 90, "#2f5a44") + '</g>')
for f_, args in {"room-yard": ("#d9b48f", "#7a5236", "#2f6f6a", 1, "#7fb6c9"), "room-sky": ("#9fb6c9", "#6b4a36", "#b4532a", 2, "#5f93c4"), "room-roof": ("#44506e", "#5a3a2a", "#e0a43a", 3, "#152238")}.items():
    svg(G, f_, 800, 600, room(*args))
def rm(file, title, text, price, variant):
    r = b("image_text", {"title": title, "markdown": text + "\n\n**" + price + "** a night, breakfast included (sample price).", "image_src": f"media/{file}.jpg", "image_alt": "Drawing of " + title.lower(), "cta_label": "Ask for this room", "cta_href": "#ask"}, variant=variant)
    return r
q = slots("Blue Door House", "the old town", "+98 900 000 0000", "Sample Lane, the blue door (sample address)", "Check-in from 2 pm", "A courtyard guesthouse")
site(G, ["leads"], "en",
  {"primary": "#24344D", "accent": "#E0A43A", "look": "soft", "type_pair": "markazi", "roundness": "round", "density": "comfortable", "motion": "expressive"},
  {"header_variant": "bar", "menu": [{"label": "Rooms", "href": "#rooms"}, {"label": "Guest book", "href": "#house"}, {"label": "Getting here", "href": "#way"}], "header_cta_label": "Ask for dates", "header_cta_href": "#ask", "footer_variant": "columns", "footer_note": "A sample site: the house, the prices and the address are invented.", "footer_links": [{"label": "Ask for dates", "href": "#ask"}]},
  [ S(BOX(STACK(H("Sleep around a desert courtyard", 1, size="display"), P(q["N"] + " · five rooms in an old mud-brick house in " + q["C"] + ".", size="lg"), ROW(BTN("Ask for dates", "#ask"), BTN("See the rooms", "#rooms", "quiet"))),
          props={"backdrop": "media/house.jpg"}, surface="inverse", scrim="soft", height="screen", justify="end", pad="xl"), width="full", spacing="tight", band="inverse"),
    S(b("facts", {"items": [{"term": "Rooms", "value": "5"}, {"term": "Arrival", "value": q["H"]}, {"term": "Where", "value": q["C"]}, {"term": "We speak", "value": "English, Persian"}]}, variant="cells"), spacing="tight"),
    S(H("Three kinds of room", size="2xl"), rm("room-yard", "The courtyard room", "Opens straight onto the yard. Thick walls keep it cool all afternoon.", "€38", "image-start"), rm("room-sky", "The twin under the wind tower", "Two beds and the breeze the tower was built to catch.", "€44", "image-end"), rm("room-roof", "The roof family room", "Three beds and a door to the roof, for the stars.", "€62", "image-start"), id="rooms", spacing="loose"),
    S(b("testimonials", {"title": "From the guest book", "items": [{"quote": "We planned one night and stayed four.", "name": "A sample guest"}, {"quote": "The roof at midnight is the whole trip.", "name": "Another sample guest"}]}), id="house", band="brand", spacing="loose"),
    S(H("Getting here", size="2xl"), P("Station, short taxi, then follow the lanterns to the blue door. The line draws your way as you scroll.", "lead"), b("drawing", {"name": "route", "label": "The way from the station to the house", "start": "view", "pace": "calm"}), P(q["A"]), BTN("Call " + q["M"], "tel:{{mobile_tel|+989000000000}}", "quiet"), id="way", width="narrow", spacing="loose"),
    S(H("Ask for dates"), P("Tell us the nights and how many you are.", "muted"), b("form", {"target": "lead", "submit_label": "Send"}), id="ask", band="muted", width="narrow", spacing="loose")],
  {"name": q["N"], "tagline": q["T"], "primary_color": "#24344D"})

# ---------------- gym: a poster and a timetable ------------------------------
Y = "showcase-gym"
def plate(x, r, c): return f'<rect x="{x-r*.16:.0f}" y="{250-r}" width="{r*.32:.0f}" height="{2*r}" rx="{r*.1:.0f}" fill="{c}"/><rect x="{x-r*.16:.0f}" y="{250-r}" width="{r*.1:.0f}" height="{2*r}" fill="#fff" opacity=".18"/>'
lifter = ('<g transform="translate(600 0)">' + shadow(0, 842, 330, .45) +
  '<path d="M-52 520l-108 130 6 176h-62v30h118l8-196 98-94z" fill="#c98a62"/><path d="M52 520l108 130-6 176h62v30H98l-8-196-98-94z" fill="#b47750"/>' +
  '<path d="M-92 470h184l22 112-84 22-30-58-30 58-84-22z" fill="#151515"/>' +
  '<path d="M-104 340q104-52 208 0l-22 140H-82z" fill="#f4f4f0"/><path d="M0 314q64 4 104 26l-22 140H20z" fill="#000" opacity=".12"/>' +
  '<path d="M-92 352l-88-6-22-108 40-6 26 80 74-6zM92 352l88-6 22-108-40-6-26 80-74-6z" fill="#c98a62"/>' +
  '<circle cy="268" r="56" fill="#c98a62"/><path d="M-58 260q4-70 60-70t58 66q-34-32-64-30t-54 34z" fill="#1d1512"/><path d="M-58 252h116v16H-58z" fill="#d7ff3a"/>' +
  '<rect x="-430" y="238" width="860" height="22" rx="11" fill="#b9bdc2"/>' + plate(-378, 180, "#161616") + plate(-318, 132, "#2b2b2b") + plate(378, 180, "#161616") + plate(318, 132, "#2b2b2b") +
  '<rect x="-224" y="214" width="56" height="52" rx="18" fill="#c98a62"/><rect x="168" y="214" width="56" height="52" rx="18" fill="#b47750"/></g>')
svg(Y, "lift", 1200, 900, '<rect width="1200" height="900" fill="#d7ff3a"/>' + "".join(f'<path d="M{x} 900L{x+420} 0h70L{x+70} 900z" fill="#111" opacity=".07"/>' for x in range(-300, 1200, 210)) + '<circle cx="600" cy="420" r="330" fill="#111" opacity=".08"/><rect y="840" width="1200" height="60" fill="#111"/>' + lifter)
def day(d, *slots_): return STACK(H(d, 3), b("facts", {"items": [{"term": t, "value": v_} for t, v_ in slots_]}, variant="rows"))
def plan(name, price, lines): return BOX(STACK(H(name, 3), P(price, "strong", size="xl"), P(lines, "muted"), BTN("شروع می‌کنم", "#join")), surface="inverse", pad="l", radius="card", hover="lift", enter="zoom")
q = slots("آهن‌سرا", "شهر نمونه", "0900-000-0000", "خیابان نمونه، زیرزمین شمارهٔ ۲ (نشانی نمونه)", "هر روز جز جمعه، ۷ تا ۲۱", "باشگاه قدرتی")
site(Y, ["leads"], "fa",
  {"primary": "#111111", "accent": "#D7FF3A", "look": "bento", "type_pair": "vazirmatn-display", "roundness": "sharp", "density": "compact", "motion": "expressive", "scales": {"type": {"heading_weight": 900, "display": 6}}},
  {"header_variant": "bar", "menu": [], "header_cta_label": "جلسهٔ آزمایشی", "header_cta_href": "#join", "footer_variant": "simple", "footer_note": "سایت نمونه است: باشگاه، مربی‌ها و قیمت‌ها ساختگی‌اند."},
  [ S(b("grid", {}, {"tracks": "start_wide", "gap": "0"}, [
        BOX(STACK(H("وزنه بلند کن، نه بهانه.", 1, size="display"), P("باشگاه قدرتی " + q["N"] + " در " + q["C"] + " · گروه‌های کوچک، مربی بالای سر", size="lg"), ROW(BTN("جلسهٔ اول رایگان", "#join"), BTN("برنامهٔ هفته", "#week", "quiet"))), justify="center", pad="l"),
        IMG("lift.jpg", "نقاشی ورزشکاری که هالتر را بالای سر برده", "contained")]), band="inverse", width="full", spacing="tight"),
    S(H("برنامهٔ هفته", size="2xl"), GRID({"base": "1", "tablet": "3"},
        day("شنبه و دوشنبه", ("۷:۰۰", "قدرت پایه"), ("۱۷:۳۰", "وزنه‌برداری"), ("۱۹:۰۰", "آمادگی")),
        day("یکشنبه و سه‌شنبه", ("۷:۰۰", "تحرک و کمر"), ("۱۸:۰۰", "بانوان: قدرت"), ("۱۹:۳۰", "مبتدی")),
        day("چهارشنبه و پنجشنبه", ("۹:۰۰", "تکنیک"), ("۱۶:۰۰", "نوجوانان"), ("۱۸:۰۰", "تمرین آزاد"))), id="week", spacing="loose"),
    S(GRID({"base": "1", "tablet": "3"}, plan("یک ماه", "۱٫۴ میلیون تومان", "۱۲ جلسه، گروه حداکثر ۸ نفر"), plan("سه ماه", "۳٫۶ میلیون تومان", "۳۶ جلسه و برنامهٔ شخصی"), plan("خصوصی", "۴۵۰ هزار تومان، هر جلسه", "تو و مربی، ساعت دلخواه"), gap="s"), P("قیمت‌ها نمونه‌اند.", "muted"), band="muted", spacing="loose"),
    S(GRID({"base": "1", "tablet": "2"},
        STACK(H("بیا ببین", size="2xl"), P("نام و شماره بده؛ برای جلسهٔ آزمایشی زنگ می‌زنیم.", "lead"), b("contact", {"address": q["A"], "mobile": q["M"], "phone": "{{phone?}}"}), P(q["H"], "muted")),
        b("form", {"target": "lead", "submit_label": "رزرو جلسهٔ اول"})), id="join", spacing="loose")],
  {"name": q["N"], "tagline": q["T"], "primary_color": "#111111"})

# ---------------- translation office: Arabic, type only ----------------------
A = "showcase-translator"
q = slots("دار البيان", "المدينة النموذجية", "0900-000-0000", "شارع النموذج، الطابق الأول (عنوان تجريبي)", "من السبت إلى الأربعاء، ٩ – ١٧", "ترجمة محلّفة")
def big(num, title, text): return b("grid", {}, {"tracks": "end_wide", "gap": "l", "enter": "rise"}, [H(num, 2, size="display"), STACK(H(title, 3, size="2xl"), P(text, "lead")), ])
site(A, ["leads"], "ar",
  {"primary": "#111111", "accent": "#FF4A1C", "look": "neo", "type_pair": "lalezar-vazirmatn", "roundness": "sharp", "density": "comfortable", "motion": "expressive", "palette": {"ground": "#FFF6E5"}, "scales": {"type": {"display": 6}}},
  {"header_variant": "bar", "menu": [{"label": "الخدمات", "href": "#work"}, {"label": "راسلونا", "href": "#send"}], "footer_variant": "columns", "footer_credit_hidden": True, "footer_note": "موقع تجريبي: المكتب والأسعار والعنوان من نسج الخيال."},
  [ S(H("نصّك.", 1, size="display"), H("بلغةٍ أخرى.", 2, size="display"), H("بلا أخطاء.", 2, size="display"), P(q["N"] + " للترجمة في " + q["C"] + " · العربية والفارسية والإنجليزية", "lead"), ROW(BTN("أرسل ملفّك", "#send")), spacing="loose"),
    S(big("١", "ترجمة محلّفة", "الشهادات والعقود وأوراق السفر، مع ختم المترجم."), big("٢", "ترجمة علمية", "الأبحاث والرسائل، ويراجعها مختصّ في المجال."), big("٣", "ترجمة فورية", "للاجتماعات والمعارض، باليوم أو بنصف اليوم."), id="work", spacing="loose"),
    S(H("«نعيد إليك النص كما لو أنه كُتب بلغتك أولاً.»", 2, size="display"), band="inverse", spacing="loose"),
    S(b("services", {"title": "الأسعار", "items": [{"name": "صفحة محلّفة", "price": "من ٣٥٠ ألف تومان"}, {"name": "صفحة علمية", "price": "من ٢٨٠ ألف تومان"}, {"name": "يوم ترجمة فورية", "price": "من ٨ ملايين تومان"}], "note": "الأسعار تجريبية."}, variant="list"), spacing="loose"),
    S(GRID({"base": "1", "tablet": "2"}, STACK(H("راسلونا", size="2xl"), P(q["H"], "lead"), P(q["A"]), BTN(q["M"], "tel:{{mobile_tel|09000000000}}", "quiet")), b("form", {"target": "lead", "submit_label": "أرسل الطلب"})), id="send", band="brand", spacing="loose")],
  {"name": q["N"], "tagline": q["T"], "primary_color": "#111111"})

# ---------------- plant shop: the products are the first screen --------------
P_ = "showcase-plants"
def potted(kind, pot_c, bg):
    g = []
    if kind == "monstera":
        for x, y, a, s_ in ((-130, -300, -30, 1), (110, -330, 25, 1.1), (-10, -430, -5, 1.2), (150, -190, 55, .8), (-160, -160, -60, .8)):
            g.append(f'<path d="M0 0Q{x*.3} {y*.6} {x} {y}" stroke="#2f5a30" stroke-width="12" fill="none"/><g transform="translate({x} {y}) rotate({a}) scale({s_})"><path d="M0 70C-120 40-130-90 0-110 130-90 120 40 0 70z" fill="#2f7a45"/>' + "".join(f'<path d="M{d*104} {yy}L{d*34} {yy+14}" stroke="{bg}" stroke-width="13" stroke-linecap="round"/>' for d in (-1, 1) for yy in (-48, -8, 30)) + '<path d="M0 66V-96" stroke="#8fc48f" stroke-width="5"/></g>')
    elif kind == "snake":
        for x, h, a, c in ((-70, 380, -12, "#3d6b3a"), (-30, 470, -4, "#56874a"), (20, 520, 3, "#2f5a30"), (65, 400, 11, "#56874a"), (100, 300, 20, "#3d6b3a")):
            g.append(f'<g transform="translate({x*.6} 0) rotate({a})"><path d="M-30 0C-44 {-h*.6} -10 {-h*.85} 0 {-h} 10 {-h*.85} 44 {-h*.6} 30 0z" fill="{c}" stroke="#e8d36a" stroke-width="7"/>' + "".join(f'<path d="M-24 {-yy}q24 -14 48 0" stroke="#a9c98a" stroke-width="7" fill="none"/>' for yy in range(60, int(h*.75), 56)) + '</g>')
    elif kind == "cactus":
        g.append('<path d="M-60 0v-280a60 60 0 0 1 120 0V0zM-60-90h-40a44 44 0 0 1-44-44v-70a30 30 0 0 1 60 0v54h24zM60-150h30v-70a30 30 0 0 1 60 0v86a44 44 0 0 1-44 44H60z" fill="#3f8a57"/>' + "".join(f'<path d="M{x} -20V-300" stroke="#cfe8b0" stroke-width="4" stroke-dasharray="3 22"/>' for x in (-30, 0, 30)) + '<circle cy="-345" r="26" fill="#ef6f8f"/><circle cy="-345" r="10" fill="#ffd45a"/>')
    elif kind == "ficus":
        g.append('<path d="M0 0V-300M0-160l70-70M0-220l-60-60" stroke="#6b4a2e" stroke-width="14" fill="none"/>')
        for i, (x, y, a) in enumerate(((0, -300, -90), (0, -300, -140), (0, -300, -40), (70, -230, -10), (70, -230, -80), (-60, -280, -170), (-60, -280, -110), (0, -200, 10), (0, -180, 190), (0, -250, -30), (0, -270, 200))):
            g.append(leaf(x, y, a, 130, ("#2f5a44", "#3d6b4a", "#4f8a5c")[i % 3]))
    elif kind == "pothos":
        for sx, pts in ((-90, ((-190, -60), (-200, 60), (-170, 150))), (90, ((200, -40), (190, 90))), (0, ((-60, -200), (30, -260), (100, -200)))):
            g.append(f'<path d="M{sx} -20' + "".join(f' L{x} {y}' for x, y in pts) + '" stroke="#4c7a32" stroke-width="7" fill="none"/>')
            for i, (x, y) in enumerate(pts):
                g.append(leaf(x, y, 40 + i*95, 96, "#6aa84f", "#f4f0b0") + leaf(x, y, 180 + i*80, 80, "#4f8a3c", "#f4f0b0"))
    elif kind == "succulent":
        for r, n_, c in ((210, 11, "#4f8a7a"), (160, 9, "#6aa893"), (110, 7, "#8cc4a8"), (64, 5, "#b9dcc0")):
            for i in range(n_):
                g.append(f'<g transform="translate(0 -60) scale(1 .7)">' + leaf(0, 0, i*360/n_ + r, r, c, "#e59aa6") + '</g>')
    elif kind == "palm":
        for a, L in ((-165, 230), (-135, 300), (-105, 330), (-75, 320), (-45, 300), (-15, 230)):
            g.append(f'<g transform="translate(0 -40) rotate({a})"><path d="M0 0Q{L*.6} -30 {L} 20" stroke="#3d6b3a" stroke-width="8" fill="none"/>' + "".join(leaf(x, -14*(1-x/L), d, 90, "#56874a") for x in range(60, L, 36) for d in (-48, 52)) + '</g>')
    else:  # peace lily
        for a, L in ((-160, 230), (-130, 290), (-100, 250), (-70, 300), (-40, 260), (-15, 210)):
            g.append(leaf(0, -10, a, L, "#2f6b45"))
        for x, y in ((-70, -330), (60, -370), (10, -270)):
            g.append(f'<path d="M0 -20Q{x*.4} {y*.6} {x} {y}" stroke="#6b9a57" stroke-width="7" fill="none"/><path d="M{x} {y+20}C{x-60} {y-20} {x-10} {y-100} {x+6} {y-110} {x+50} {y-60} {x+46} {y} {x} {y+20}z" fill="#fffdf4"/><path d="M{x} {y+4}v-56" stroke="#e8b84a" stroke-width="13" stroke-linecap="round"/>')
    return (f'<rect width="800" height="800" fill="{bg}"/><rect y="640" width="800" height="160" fill="#000" opacity=".06"/><g transform="translate(400 600)">' + shadow(0, 150, 190) + "".join(g) +
        f'<path d="M-140-10h280l-36 160h-208z" fill="{pot_c}"/><path d="M30-10h110l-36 160H50z" fill="#000" opacity=".14"/><rect x="-156" y="-34" width="312" height="44" rx="14" fill="{pot_c}"/><rect x="-156" y="-34" width="312" height="14" rx="7" fill="#fff" opacity=".3"/></g>')
plants = [("monstera", "برگ‌انجیری (مونسترا)", 8500000, "#c9653a", "#eef0e2"), ("snake", "سانسوریا", 4200000, "#2f4858", "#f3e9d8"), ("cactus", "کاکتوس ستونی", 2900000, "#d9a441", "#f6e3dc"), ("ficus", "فیکوس الاستیکا", 6800000, "#e7e1d4", "#dfe9e4"),
          ("pothos", "پوتوس آویز", 1900000, "#8a5a78", "#f1ecd9"), ("succulent", "ساکولنت اچوریا", 950000, "#b4532a", "#e6ecf2"), ("palm", "نخل مرداب", 5400000, "#44624a", "#f4ead8"), ("lily", "اسپاتیفیلوم", 3600000, "#3f6f8a", "#e9efe0")]
seed = [{"type": "shop_category", "key": "plants", "data": {"name": "گیاهان آپارتمانی", "slug": "plants", "position": 1, "published": True, "attributes": []}}]
for k, name, price, pot_c, bg in plants:
    svg(P_, k, 800, 800, potted(k, pot_c, bg))
    seed.append({"type": "shop_product", "key": k, "data": {"name": name, "slug": k, "code": "PL-" + k.upper(), "attributes": [], "category": "@plants", "price_rial": price, "in_stock": True, "photos": [{"image": f"media/{k}.jpg", "alt": "نقاشی " + name}], "description": "گیاه سالم در گلدان سفالی؛ قیمت نمونه.", "published": True}})
q = slots("گلخانهٔ برگ", "شهر نمونه", "0900-000-0000", "بلوار نمونه، گلخانهٔ شمارهٔ ۷ (نشانی نمونه)", "هر روز ۱۰ تا ۲۰", "گیاه با گلدان، تا در خانه")
site(P_, ["shop", "leads"], "fa",
  {"primary": "#1F4D36", "accent": "#E8A33D", "look": "nature", "type_pair": "estedad", "roundness": "round", "density": "compact", "motion": "expressive", "palette": {"ground": "#F1F4EA"}},
  {"header_variant": "bar", "menu": [{"label": "همهٔ گیاه‌ها", "href": "/products"}, {"label": "نگهداری", "href": "#care"}, {"label": "ارسال", "href": "#send"}], "header_cta_label": "فروشگاه", "header_cta_href": "/products", "footer_variant": "columns", "footer_note": "سایت نمونه است: گلخانه، قیمت‌ها و نشانی ساختگی‌اند.", "footer_links": [{"label": "همهٔ گیاه‌ها", "href": "/products"}]},
  [ S(H("امروز در " + q["N"], 1), P("قیمت‌ها با گلدان · " + q["C"], "muted"), b("shop_products", {"category": "plants", "limit": 8}, variant="grid"), spacing="tight"),
    S(H("کدام گوشهٔ خانه؟"), b("rail", {"label": "گیاه برای هر گوشه"}, children=[b("image", {"image_src": f"media/{k}.jpg", "image_alt": "نقاشی " + cap, "caption": cap}) for k, cap in (("snake", "اتاق کم‌نور: سانسوریا"), ("cactus", "پنجرهٔ آفتابی: کاکتوس"), ("pothos", "طبقهٔ بلند: پوتوس"), ("lily", "کنار تخت: اسپاتیفیلوم"))]), id="care", band="brand", spacing="loose"),
    S(b("facts", {"items": [{"term": "ارسال", "value": "همان روز، داخل شهر"}, {"term": "گلدان", "value": "در قیمت است"}, {"term": "اگر پژمرد", "value": "تا یک هفته عوض می‌کنیم"}]}, variant="cells"), id="send", spacing="loose"),
    S(GRID({"base": "1", "tablet": "2"}, STACK(H("سر بزنید"), b("contact", {"address": q["A"], "mobile": q["M"], "phone": "{{phone?}}"}), P(q["H"], "muted")), STACK(H("گیاهتان حالش خوب نیست؟"), b("form", {"target": "lead", "submit_label": "بپرسید"}))), band="muted", spacing="loose")],
  {"name": q["N"], "tagline": q["T"], "primary_color": "#1F4D36"}, seed=seed)
