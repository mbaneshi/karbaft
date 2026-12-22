#!/usr/bin/env python3
"""Draws the placeholder pictures a pack ships in its `media/` folder.

Every picture is a plain gradient with a simple shape and a Persian caption
that says what the owner should put there («عکس مطب شما»). Nothing is taken
from the web and no face is drawn: the portrait is a flat silhouette.

    scripts/pack-placeholders.py            # every pack listed below
    scripts/pack-placeholders.py dental     # one pack
    scripts/pack-placeholders.py --check    # fail if a listed file is missing

Needs Pillow built with libraqm (for Persian shaping) and WebP. The font is
the repository's own Vazirmatn (`themes/default/static/vazirmatn.woff2`).
The bytes depend on the Pillow and libwebp versions, so `--check` looks only
for the files, not for their content.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, features

ROOT = Path(__file__).resolve().parent.parent
FONT = ROOT / "themes/default/static/vazirmatn.woff2"

# Neutral greys with a little warmth: they sit under any theme.
TOP, BOTTOM = (236, 238, 240), (214, 219, 224)
SHAPE = (184, 191, 199)
INK = (84, 92, 102)
FRAME = (200, 206, 213)

# (file, width, height, shape, caption, small line under the caption)
SAMPLE = "تصویر نمونه"
DENTAL = [
    ("portrait.webp", 1000, 800, "person", "عکس شما", SAMPLE),
    ("doctor-1.webp", 800, 600, "person", "عکس شما", SAMPLE),
    ("doctor-2.webp", 800, 600, "person", "عکس همکار شما", SAMPLE),
    ("clinic-1.webp", 1200, 800, "picture", "عکس مطب شما", SAMPLE),
    ("clinic-2.webp", 1200, 800, "picture", "عکس اتاق درمان", SAMPLE),
    ("clinic-3.webp", 1200, 800, "picture", "عکس پذیرش و سالن انتظار", SAMPLE),
    ("before-1.webp", 800, 600, "picture", "قبل از درمان", "نمونهٔ کار ۱"),
    ("after-1.webp", 800, 600, "picture", "بعد از درمان", "نمونهٔ کار ۱"),
    ("before-2.webp", 800, 600, "picture", "قبل از درمان", "نمونهٔ کار ۲"),
    ("after-2.webp", 800, 600, "picture", "بعد از درمان", "نمونهٔ کار ۲"),
]

ENGINEERING = [
    ("field.webp", 1000, 800, "picture", "عکس کار میدانی شما", SAMPLE),
    ("office.webp", 1200, 800, "picture", "عکس دفتر شما", SAMPLE),
    ("engineer-1.webp", 800, 600, "person", "عکس شما", SAMPLE),
    ("engineer-2.webp", 800, 600, "person", "عکس همکار شما", SAMPLE),
    ("project-1.webp", 1200, 800, "picture", "عکس پروژهٔ شما", "نمونهٔ ۱"),
    ("project-2.webp", 1200, 800, "picture", "عکس پروژهٔ شما", "نمونهٔ ۲"),
    ("project-3.webp", 1200, 800, "picture", "عکس پروژهٔ شما", "نمونهٔ ۳"),
    ("project-4.webp", 1200, 800, "picture", "عکس پروژهٔ شما", "نمونهٔ ۴"),
]

LAW_OFFICE = [
    ("lawyer.webp", 1000, 800, "person", "عکس شما", SAMPLE),
    ("lawyer-1.webp", 800, 600, "person", "عکس شما", SAMPLE),
    ("lawyer-2.webp", 800, 600, "person", "عکس همکار شما", SAMPLE),
    ("office-1.webp", 1200, 800, "picture", "عکس دفتر شما", SAMPLE),
    ("office-2.webp", 1200, 800, "picture", "عکس اتاق جلسه", SAMPLE),
    ("office-3.webp", 1200, 800, "picture", "عکس پذیرش", SAMPLE),
]

SALON = [
    ("salon.webp", 1000, 800, "picture", "عکس سالن شما", SAMPLE),
    ("stylist-1.webp", 800, 600, "person", "عکس شما", SAMPLE),
    ("stylist-2.webp", 800, 600, "person", "عکس همکار شما", SAMPLE),
    ("stylist-3.webp", 800, 600, "person", "عکس همکار شما", SAMPLE),
    ("work-1.webp", 1200, 800, "picture", "عکس نمونه‌کار شما", "نمونهٔ ۱"),
    ("work-2.webp", 1200, 800, "picture", "عکس نمونه‌کار شما", "نمونهٔ ۲"),
    ("work-3.webp", 1200, 800, "picture", "عکس نمونه‌کار شما", "نمونهٔ ۳"),
    ("work-4.webp", 1200, 800, "picture", "عکس نمونه‌کار شما", "نمونهٔ ۴"),
    ("space-1.webp", 1200, 800, "picture", "عکس فضای سالن", SAMPLE),
    ("space-2.webp", 1200, 800, "picture", "عکس میز کار", SAMPLE),
]

RESTAURANT = [
    ("hall.webp", 1000, 800, "picture", "عکس رستوران شما", SAMPLE),
    ("dish-1.webp", 1200, 800, "picture", "عکس غذای شما", "نمونهٔ ۱"),
    ("dish-2.webp", 1200, 800, "picture", "عکس غذای شما", "نمونهٔ ۲"),
    ("dish-3.webp", 1200, 800, "picture", "عکس غذای شما", "نمونهٔ ۳"),
    ("space-1.webp", 1200, 800, "picture", "عکس سالن شما", SAMPLE),
    ("space-2.webp", 1200, 800, "picture", "عکس تراس یا حیاط", SAMPLE),
    ("space-3.webp", 1200, 800, "picture", "عکس میز چیده‌شده", SAMPLE),
]

PROFESSIONAL = [
    ("office.webp", 1000, 800, "picture", "عکس دفتر شما", SAMPLE),
    ("person-1.webp", 800, 600, "person", "عکس شما", SAMPLE),
    ("person-2.webp", 800, 600, "person", "عکس همکار شما", SAMPLE),
    ("project-1.webp", 1200, 800, "picture", "عکس کار شما", "نمونهٔ ۱"),
    ("project-2.webp", 1200, 800, "picture", "عکس کار شما", "نمونهٔ ۲"),
    ("project-3.webp", 1200, 800, "picture", "عکس کار شما", "نمونهٔ ۳"),
]

# The showcase pack reuses two of the engineering pictures.
SHOWCASE = [p for p in ENGINEERING if p[0] in ("field.webp", "office.webp")]

# A pack and the folders that receive its pictures.
PACKS = {
    "dental": (DENTAL, ["packs/dental/media", "packs/dental-leads/media"]),
    "engineering": (ENGINEERING, ["packs/engineering/media"]),
    "showcase": (SHOWCASE, ["packs/showcase/media"]),
    "law-office": (LAW_OFFICE, ["packs/law-office/media"]),
    "salon": (SALON, ["packs/salon/media"]),
    "restaurant": (RESTAURANT, ["packs/restaurant/media"]),
    "professional": (PROFESSIONAL, ["packs/professional/media"]),
}


def gradient(w, h):
    im = Image.new("RGB", (w, h))
    px = im.load()
    for y in range(h):
        t = y / max(h - 1, 1)
        row = tuple(round(a + (b - a) * t) for a, b in zip(TOP, BOTTOM))
        for x in range(w):
            px[x, y] = row
    return im


def person(d, w, h):
    """A flat silhouette: a circle over rounded shoulders."""
    r = min(w, h) * 0.14
    cx, cy = w / 2, h * 0.36
    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=SHAPE)
    sw, top = r * 1.9, cy + r * 1.25
    d.rounded_rectangle((cx - sw, top, cx + sw, top + r * 1.7), radius=r * 0.8, fill=SHAPE)


def picture(d, w, h):
    """The usual sign for a picture: a sun and two hills."""
    s = min(w, h)
    cx, cy = w / 2, h * 0.40
    r = s * 0.06
    d.ellipse((cx + s * 0.16 - r, cy - s * 0.17 - r, cx + s * 0.16 + r, cy - s * 0.17 + r), fill=SHAPE)
    base = cy + s * 0.14
    d.polygon([(cx - s * 0.30, base), (cx - s * 0.08, cy - s * 0.12), (cx + s * 0.10, base)], fill=SHAPE)
    d.polygon([(cx - s * 0.02, base), (cx + s * 0.14, cy - s * 0.02), (cx + s * 0.30, base)], fill=SHAPE)


def draw(spec):
    name, w, h, shape, caption, small = spec
    im = gradient(w, h)
    d = ImageDraw.Draw(im)
    m = round(min(w, h) * 0.04)
    d.rounded_rectangle((m, m, w - m, h - m), radius=m, outline=FRAME, width=max(2, m // 6))
    {"person": person, "picture": picture}[shape](d, w, h)
    big = ImageFont.truetype(str(FONT), round(min(w, h) * 0.075), layout_engine=ImageFont.Layout.RAQM)
    little = ImageFont.truetype(str(FONT), round(min(w, h) * 0.042), layout_engine=ImageFont.Layout.RAQM)
    y = h * (0.855 if shape == "person" else 0.72)
    d.text((w / 2, y), caption, font=big, fill=INK, anchor="mm", direction="rtl", language="fa")
    d.text((w / 2, y + min(w, h) * 0.078), small, font=little, fill=INK, anchor="mm", direction="rtl", language="fa")
    return name, im


def main(argv):
    check = "--check" in argv
    names = [a for a in argv if not a.startswith("--")] or sorted(PACKS)
    unknown = [n for n in names if n not in PACKS]
    if unknown:
        sys.exit(f"no placeholder list for: {', '.join(unknown)} (known: {', '.join(sorted(PACKS))})")
    if check:
        missing = [
            f"{folder}/{spec[0]}"
            for n in names
            for folder in PACKS[n][1]
            for spec in PACKS[n][0]
            if not (ROOT / folder / spec[0]).is_file()
        ]
        if missing:
            sys.exit("missing placeholder pictures:\n  " + "\n  ".join(missing))
        return
    if not (features.check("raqm") and features.check("webp")):
        sys.exit("Pillow needs libraqm (Persian shaping) and WebP support")
    for n in names:
        specs, folders = PACKS[n]
        for spec in specs:
            name, im = draw(spec)
            for folder in folders:
                out = ROOT / folder
                out.mkdir(parents=True, exist_ok=True)
                im.save(out / name, "WEBP", quality=82, method=6)
        print(f"{n}: {len(specs)} pictures in {', '.join(folders)}")


if __name__ == "__main__":
    main(sys.argv[1:])
