#!/usr/bin/env python3
"""Draws the product pictures the shop demo packs ship in `media/`.

Every picture is a flat illustration made here from plain shapes, in the
pack's own two theme colours (`theme.primary` and `theme.accent` of its
pack.json). Nothing is taken from the web, nothing is a maker's product
photo, and no logo, brand name or other text is drawn.

    tools/shop-pictures/draw.py              # every pack below
    tools/shop-pictures/draw.py mobile-shop  # one pack
    tools/shop-pictures/draw.py --check      # fail if a pack and this list disagree

`--check` reads each pack's `shop_product` rows: every `media/<file>` a
photo names must be a file this script draws and a file on disk, and every
product must have one to three photos. It does not compare bytes: they
depend on the Pillow and libwebp versions.

Needs Pillow with WebP. No network, no randomness: the same input gives
the same picture.
"""

import json
import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw, features

ROOT = Path(__file__).resolve().parent.parent.parent
SIZE = 640  # the picture, square: the shop's card and gallery are 1:1; a page asks for `?w=640`
SS = 2  # drawn at twice the size, then scaled down, for smooth edges
U = SIZE * SS / 1000  # one unit: shapes are placed on a 1000 × 1000 board

QUALITY = 82  # lossy WebP: a drawn picture of about 10 KiB

WHITE = (255, 255, 255)
BLACK = (0, 0, 0)


def rgb(hex_):
    h = hex_.lstrip("#")
    return tuple(int(h[i : i + 2], 16) for i in (0, 2, 4))


def mix(a, b, t):
    """`a` moved the fraction `t` of the way to `b`."""
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


class Palette:
    """The tones of one pack, all made from its two theme colours."""

    def __init__(self, primary, accent):
        p, a = rgb(primary), rgb(accent)
        self.main = p
        self.dark = mix(p, BLACK, 0.35)
        self.mid = mix(p, WHITE, 0.35)
        self.soft = mix(p, WHITE, 0.6)
        self.pale = mix(p, WHITE, 0.82)
        self.accent = a
        self.accent_dark = mix(a, BLACK, 0.25)
        self.accent_soft = mix(a, WHITE, 0.45)
        self.accent_pale = mix(a, WHITE, 0.8)
        self.light = mix(mix(p, a, 0.5), WHITE, 0.94)
        self.blend = mix(p, a, 0.5)
        self.grounds = [mix(p, WHITE, 0.9), mix(a, WHITE, 0.88), mix(mix(p, a, 0.5), WHITE, 0.9)]
        self.spots = [mix(p, WHITE, 0.8), mix(a, WHITE, 0.74), mix(mix(p, a, 0.5), WHITE, 0.8)]

    def tone(self, name):
        return getattr(self, name)


class Board:
    """A drawing surface in board units (0 to 1000 each way)."""

    def __init__(self, pal, view=0):
        self.pal = pal
        self.im = Image.new("RGB", (SIZE * SS, SIZE * SS), pal.grounds[view % 3])
        self.d = ImageDraw.Draw(self.im)
        # A round spot behind the thing and a shadow under it.
        self.circle(500, 480, 360, pal.spots[view % 3])

    @staticmethod
    def _box(x0, y0, x1, y1):
        return (round(x0 * U), round(y0 * U), round(x1 * U), round(y1 * U))

    def rect(self, x0, y0, x1, y1, fill, r=0, outline=None, width=0):
        self.d.rounded_rectangle(
            self._box(x0, y0, x1, y1), radius=round(r * U), fill=fill, outline=outline, width=round(width * U)
        )

    def oval(self, x0, y0, x1, y1, fill, outline=None, width=0):
        self.d.ellipse(self._box(x0, y0, x1, y1), fill=fill, outline=outline, width=round(width * U))

    def circle(self, x, y, r, fill, outline=None, width=0):
        self.oval(x - r, y - r, x + r, y + r, fill, outline, width)

    def poly(self, points, fill):
        self.d.polygon([(round(x * U), round(y * U)) for x, y in points], fill=fill)

    def line(self, points, fill, width):
        self.d.line([(round(x * U), round(y * U)) for x, y in points], fill=fill, width=round(width * U), joint="curve")
        r = width / 2
        for x, y in (points[0], points[-1]):
            self.circle(x, y, r, fill)

    def arc(self, x0, y0, x1, y1, start, end, fill, width):
        self.d.arc(self._box(x0, y0, x1, y1), start, end, fill=fill, width=round(width * U))

    def slice(self, x0, y0, x1, y1, start, end, fill):
        self.d.pieslice(self._box(x0, y0, x1, y1), start, end, fill=fill)

    def shadow(self, x, y, w, h=26):
        self.oval(x - w / 2, y - h / 2, x + w / 2, y + h / 2, mix(self.pal.spots[0], self.pal.dark, 0.22))

    def turned(self, draw, angle, at):
        """What `draw(board)` paints, turned `angle` degrees about `at`."""
        layer = Image.new("RGBA", self.im.size, (0, 0, 0, 0))
        other = Board.__new__(Board)
        other.pal, other.im, other.d = self.pal, layer, ImageDraw.Draw(layer)
        draw(other)
        layer = layer.rotate(angle, resample=Image.BICUBIC, center=(at[0] * U, at[1] * U))
        self.im.paste(layer, (0, 0), layer)
        self.d = ImageDraw.Draw(self.im)

    def inside(self, x0, y0, x1, y1, r, fill, draw):
        """A rounded box filled with `fill`, with what `draw(board)` paints
        kept inside it."""
        layer = Image.new("RGBA", self.im.size, (*fill, 255))
        other = Board.__new__(Board)
        other.pal, other.im, other.d = self.pal, layer, ImageDraw.Draw(layer)
        draw(other)
        mask = Image.new("L", self.im.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle(self._box(x0, y0, x1, y1), radius=round(r * U), fill=255)
        self.im.paste(layer, (0, 0), mask)
        self.d = ImageDraw.Draw(self.im)

    def done(self):
        return self.im.resize((SIZE, SIZE), Image.LANCZOS)


# ---- the mobile shop --------------------------------------------------------


def phone_front(b, x, y, w, h, tone, screen=None):
    p = b.pal
    r = w * 0.16
    b.rect(x, y, x + w, y + h, p.tone(tone), r)
    m = w * 0.05

    # A plain wallpaper: a sun and two soft hills, in the pack's tones.
    def wallpaper(o):
        o.circle(x + w * 0.66, y + h * 0.3, w * 0.13, p.accent)
        o.slice(x - w * 0.2, y + h * 0.55, x + w * 0.75, y + h * 1.25, 180, 360, p.mid)
        o.slice(x + w * 0.3, y + h * 0.66, x + w * 1.3, y + h * 1.3, 180, 360, p.soft)

    b.inside(x + m, y + m, x + w - m, y + h - m, r - m, screen or p.dark, wallpaper)
    b.circle(x + w / 2, y + m * 2.3, w * 0.035, p.tone(tone))


def phone_back(b, x, y, w, h, tone, lenses=3):
    p = b.pal
    r = w * 0.16
    body = p.tone(tone)
    b.rect(x, y, x + w, y + h, body, r)
    b.rect(x + w * 0.04, y + w * 0.04, x + w * 0.5, y + h * 0.985, mix(body, WHITE, 0.1), r * 0.8)
    b.rect(x, y, x + w, y + h, None, r, outline=mix(body, BLACK, 0.18), width=w * 0.022)
    # The camera: plain rings on a plate.
    plate = mix(body, BLACK, 0.2)
    cx, cy, s = x + w * 0.3, y + w * 0.3, w * 0.36
    b.rect(cx - s / 2, cy - s / 2, cx + s / 2, cy - s / 2 + s * (0.55 + 0.45 * (lenses > 1)), plate, s * 0.3)
    spots = [(cx - s * 0.17, cy - s * 0.17), (cx + s * 0.17, cy + s * 0.2), (cx - s * 0.17, cy + s * 0.2)][:lenses]
    if lenses == 1:
        spots = [(cx, cy - s * 0.22)]
    for lx, ly in spots:
        b.circle(lx, ly, s * 0.13, p.dark if tone != "dark" else p.main)
        b.circle(lx, ly, s * 0.06, p.accent_soft)


def phone(b, view, tone="main", lenses=3):
    if view == 0:
        b.shadow(500, 870, 330)
        phone_front(b, 345, 130, 310, 730, tone)
    elif view == 1:
        b.shadow(500, 870, 330)
        phone_back(b, 345, 130, 310, 730, tone, lenses)
    else:
        b.shadow(500, 860, 560)
        b.turned(lambda o: phone_back(o, 250, 170, 270, 640, tone, lenses), 8, (385, 490))
        b.turned(lambda o: phone_front(o, 480, 200, 270, 640, tone), -6, (615, 520))


def case(b, view):
    p = b.pal
    if view == 0:
        b.shadow(500, 870, 340)
        x, y, w, h = 340, 130, 320, 730
        b.rect(x, y, x + w, y + h, p.accent, 62)
        b.rect(x + 22, y + 22, x + w - 22, y + h - 22, p.accent_soft, 46)
        b.rect(x + 50, y + 50, x + 170, y + 230, p.grounds[0], 40)
        b.rect(x + 50, y + 50, x + 170, y + 230, None, 40, outline=p.accent_dark, width=8)
        for i in range(3):
            b.rect(x + w - 14, y + 210 + i * 78, x + w + 8, y + 262 + i * 78, p.accent_dark, 8)
    else:
        b.shadow(500, 860, 540)
        b.turned(lambda o: phone_back(o, 270, 180, 270, 640, "main", 3), 7, (405, 500))

        def shell(o):
            o.rect(470, 190, 760, 850, p.accent, 58)
            o.rect(492, 212, 738, 828, p.accent_soft, 42)
            o.rect(514, 236, 622, 396, p.grounds[1], 36)

        b.turned(shell, -7, (615, 520))


def charger(b, view):
    p = b.pal
    if view == 0:
        b.shadow(500, 850, 420)
        # The cable, then the brick with its two pins on top.
        b.arc(250, 520, 620, 900, 0, 180, p.dark, 22)
        b.line([(250, 710), (250, 560)], p.dark, 22)
        b.rect(215, 470, 285, 580, p.mid, 16)
        b.rect(232, 420, 268, 480, p.soft, 8)
        b.rect(520, 150, 572, 300, p.soft, 10)
        b.rect(668, 150, 720, 300, p.soft, 10)
        b.rect(440, 270, 800, 720, p.light, 60)
        b.rect(440, 270, 800, 720, None, 60, outline=p.soft, width=10)
        b.rect(470, 300, 640, 690, WHITE, 44)
        b.circle(620, 600, 34, p.accent)
        b.poly([(628, 572), (600, 606), (618, 606), (610, 630), (640, 594), (622, 594)], WHITE)
        b.rect(596, 700, 644, 730, p.mid, 8)
    else:
        b.shadow(500, 850, 520)
        for i, r in enumerate((250, 190, 130)):
            b.circle(500, 500, r, None, outline=p.dark if i % 2 == 0 else p.mid, width=26)
        b.rect(690, 440, 800, 540, p.mid, 18)
        b.rect(790, 462, 860, 518, p.soft, 8)
        b.rect(160, 470, 280, 560, p.mid, 18)
        b.rect(100, 492, 170, 538, p.soft, 8)
        b.circle(500, 500, 60, p.accent)


def earbuds(b, view):
    p = b.pal

    def bud(o, x, y, flip=1):
        o.rect(x - 22, y, x + 22, y + 190, p.light, 22)
        o.rect(x - 22, y, x + 22, y + 190, None, 22, outline=p.soft, width=6)
        o.circle(x + 14 * flip, y + 10, 62, p.light, outline=p.soft, width=6)
        o.circle(x + 40 * flip, y + 4, 26, p.dark)
        o.rect(x - 8, y + 150, x + 8, y + 176, p.accent, 6)

    if view == 0:
        b.shadow(500, 860, 520)
        # The open lid, the two buds standing in it, the body in front.
        b.rect(240, 250, 760, 520, p.mid, 120)
        b.rect(270, 280, 730, 520, p.soft, 96)
        bud(b, 400, 330, -1)
        bud(b, 600, 330, 1)
        b.rect(220, 500, 780, 840, p.main, 130)
        b.rect(220, 500, 780, 560, p.dark, 0)
        b.rect(220, 470, 780, 540, p.main, 30)
        b.circle(500, 690, 16, p.accent)
    else:
        b.shadow(500, 800, 480)
        b.turned(lambda o: bud(o, 380, 330, -1), 14, (380, 430))
        b.turned(lambda o: bud(o, 640, 360, 1), -14, (640, 460))


def glass(b, view):
    p = b.pal
    b.shadow(500, 870, 420 if view == 0 else 520)
    if view == 0:
        phone_front(b, 300, 150, 300, 700, "dark")
        # The sheet of glass, lifted off the screen: pale, with two glints.
        layer = Image.new("RGBA", b.im.size, (0, 0, 0, 0))
        d = ImageDraw.Draw(layer)
        box = Board._box(400, 110, 720, 790)
        d.rounded_rectangle(box, radius=round(48 * U), fill=(*p.light, 150), outline=(*p.accent, 255), width=round(8 * U))
        d.line([(455 * U, 300 * U), (600 * U, 170 * U)], fill=(*WHITE, 230), width=round(18 * U))
        d.line([(455 * U, 380 * U), (540 * U, 300 * U)], fill=(*WHITE, 230), width=round(12 * U))
        b.im.paste(layer, (0, 0), layer)
        b.d = ImageDraw.Draw(b.im)
        b.circle(560, 150, 14, p.accent)
    else:
        for i, tone in enumerate((p.soft, p.accent_soft, p.light)):
            x = 250 + i * 90
            b.rect(x, 170 + i * 30, x + 320, 800 + i * 30, tone, 48, outline=p.mid if i < 2 else p.accent, width=8)
        b.line([(505, 420), (640, 290)], WHITE, 18)
        b.line([(505, 500), (590, 420)], WHITE, 12)


def wrench(b, x, y, length, tone):
    """A spanner standing upright at (x, y), its jaw at the top."""
    b.rect(x - 22, y, x + 22, y + length, tone, 20)
    b.circle(x, y, 62, tone)
    b.poly([(x - 26, y - 70), (x + 26, y - 70), (x + 26, y - 4), (x - 26, y - 4)], b.pal.spots[0])
    b.circle(x, y + length, 40, tone)
    b.circle(x, y + length, 16, b.pal.spots[0])


def repair_screen(b, view):
    p = b.pal
    b.shadow(500, 870, 520)
    x, y, w, h = 250, 140, 300, 720
    b.rect(x, y, x + w, y + h, p.main, 48)
    b.rect(x + 16, y + 16, x + w - 16, y + h - 16, p.dark, 34)
    # The crack: plain lines from one point.
    cx, cy = x + 190, y + 250
    for dx, dy in ((-170, -90), (-150, 120), (-40, 330), (90, 210), (95, -60), (30, -220), (-70, -230)):
        b.line([(cx, cy), (cx + dx * 0.55, cy + dy * 0.5), (cx + dx, cy + dy)], p.soft, 7)
    b.circle(cx, cy, 14, p.soft)
    b.rect(x, y, x + w, y + h, None, 48, outline=p.main, width=16)
    b.turned(lambda o: wrench(o, 700, 300, 420, p.accent), -18, (700, 500))


def repair_battery(b, view):
    p = b.pal
    b.shadow(500, 870, 520)
    x, y, w, h = 240, 140, 300, 720
    b.rect(x, y, x + w, y + h, p.main, 48)
    b.rect(x + 18, y + 18, x + w - 18, y + h - 18, p.pale, 32)
    b.rect(x + 40, y + 60, x + 150, y + 170, p.mid, 26)
    b.circle(x + 95, y + 115, 26, p.dark)
    # The battery inside, a third full, with a lightning sign.
    bx, by, bw, bh = x + 50, y + 220, w - 100, 420
    b.rect(bx, by, bx + bw, by + bh, p.light, 22, outline=p.dark, width=10)
    b.rect(bx + 18, by + bh - 150, bx + bw - 18, by + bh - 18, p.accent, 12)
    b.rect(bx + bw / 2 - 30, by - 22, bx + bw / 2 + 30, by + 4, p.dark, 8)
    mx, my = bx + bw / 2, by + 150
    b.poly([(mx + 26, my - 90), (mx - 44, my + 16), (mx - 4, my + 16), (mx - 24, my + 96), (mx + 46, my - 12), (mx + 6, my - 12)], p.dark)
    b.turned(lambda o: wrench(o, 700, 300, 420, p.accent), -18, (700, 500))


# ---- handicrafts ------------------------------------------------------------


def band(b, y, x0, x1, tone, other, step=44):
    """A row of small diamonds: the pattern on a pot or a weave."""
    n = max(1, round((x1 - x0) / step))
    w = (x1 - x0) / n
    for i in range(n):
        cx = x0 + w * (i + 0.5)
        b.poly([(cx, y - 15), (cx + w * 0.36, y), (cx, y + 15), (cx - w * 0.36, y)], tone if i % 2 == 0 else other)


def bowl(b, view, glaze="accent"):
    p = b.pal
    g = p.tone(glaze)
    if view == 0:
        b.shadow(500, 800, 560)
        b.slice(190, 110, 810, 800, 0, 180, g)
        b.oval(190, 385, 810, 525, mix(g, WHITE, 0.3))
        b.oval(225, 400, 775, 510, mix(g, BLACK, 0.18))
        b.rect(400, 770, 600, 810, p.main, 14)
        band(b, 600, 300, 700, p.light, mix(g, WHITE, 0.5), 50)
    else:
        b.shadow(500, 840, 600, 34)
        b.circle(500, 490, 330, g)
        b.circle(500, 490, 290, mix(g, WHITE, 0.3))
        b.circle(500, 490, 225, mix(g, BLACK, 0.12))
        b.circle(500, 490, 90, mix(g, WHITE, 0.3))
        for k in range(12):
            a = math.radians(k * 30)
            b.circle(500 + 258 * math.cos(a), 490 + 258 * math.sin(a), 12, p.light)


def vase(b, view):
    p = b.pal
    b.shadow(500, 860, 380)

    def body(tone, light):
        b.oval(330, 380, 670, 860, tone)
        b.rect(440, 190, 560, 440, tone, 30)
        b.oval(410, 150, 590, 230, tone)
        b.oval(432, 164, 568, 216, p.dark)
        b.oval(370, 440, 470, 760, light)

    if view == 0:
        body(p.main, p.mid)
        band(b, 560, 345, 655, p.accent, p.accent_soft)
        band(b, 620, 335, 665, p.light, p.accent_soft)
        b.rect(430, 836, 570, 866, p.dark, 12)
    else:
        body(p.accent, p.accent_soft)
        band(b, 590, 340, 660, p.light, p.main)
        b.rect(430, 836, 570, 866, p.accent_dark, 12)
        # Three plain stems.
        for dx, top in ((-50, 60), (0, 20), (50, 80)):
            b.line([(500 + dx * 0.3, 190), (500 + dx, top + 60)], p.main, 8)
            b.circle(500 + dx, top + 40, 30, p.mid)


def cups(b, view):
    p = b.pal

    def cup(x, y, s, tone, inner):
        b.oval(x - 150 * s, y + 150 * s, x + 150 * s, y + 210 * s, p.light, outline=p.soft, width=6)
        b.arc(x + 60 * s, y + 20 * s, x + 170 * s, y + 130 * s, 270, 90, tone, 20 * s)
        b.slice(x - 100 * s, y - 120 * s, x + 100 * s, y + 190 * s, 0, 180, tone)
        b.rect(x - 100 * s, y - 10 * s, x + 100 * s, y + 36 * s, tone)
        b.oval(x - 100 * s, y - 40 * s, x + 100 * s, y + 20 * s, mix(tone, WHITE, 0.35))
        b.oval(x - 84 * s, y - 30 * s, x + 84 * s, y + 12 * s, inner)

    b.shadow(500, 800, 620)
    if view == 0:
        cup(350, 500, 1.15, p.main, p.dark)
        cup(660, 560, 1.15, p.accent, p.accent_dark)
    else:
        cup(500, 470, 1.7, p.accent, p.accent_dark)


def wall_plate(b, view):
    p = b.pal
    b.shadow(500, 880, 420, 22)
    s = 1 if view == 0 else 1.35
    cy = 480 if view == 0 else 560
    b.circle(500, cy, 340 * s, p.main)
    b.circle(500, cy, 310 * s, p.light)
    b.circle(500, cy, 250 * s, p.accent_soft)
    for k in range(8):
        a = math.radians(k * 45)
        x, y = 500 + 150 * s * math.cos(a), cy + 150 * s * math.sin(a)
        b.circle(x, y, 62 * s, p.accent if k % 2 == 0 else p.main)
        b.circle(x, y, 24 * s, p.light)
    b.circle(500, cy, 86 * s, p.main)
    b.circle(500, cy, 40 * s, p.accent)
    for k in range(16):
        a = math.radians(k * 22.5)
        b.circle(500 + 280 * s * math.cos(a), cy + 280 * s * math.sin(a), 10 * s, p.main)


def weave(b, x0, y0, x1, y1, tones, fringe=True, rows=7):
    """A flat-woven rug: stripes with a row of diamonds on every other one."""
    p = b.pal
    if fringe:
        for i in range(int((x1 - x0) // 22)):
            x = x0 + 11 + i * 22
            b.line([(x, y0 - 30), (x, y0 + 4)], p.light, 6)
            b.line([(x, y1 - 4), (x, y1 + 30)], p.light, 6)
    h = (y1 - y0) / rows
    for i in range(rows):
        b.rect(x0, y0 + i * h, x1, y0 + (i + 1) * h + 1, tones[i % len(tones)])
        if i % 2 == 1:
            band(b, y0 + (i + 0.5) * h, x0 + 10, x1 - 10, p.light, tones[(i + 1) % len(tones)], 60)
    b.rect(x0, y0, x1, y1, None, 0, outline=p.dark, width=10)


def kilim(b, view):
    p = b.pal
    tones = [p.main, p.accent, p.mid, p.accent_soft]
    if view == 0:
        b.shadow(500, 900, 600, 22)
        weave(b, 250, 130, 750, 850, tones)
    else:
        weave(b, 60, -40, 940, 1040, tones, fringe=False, rows=5)


def termeh(b, view):
    p = b.pal
    b.shadow(500, 880, 660, 22)
    x0, y0, x1, y1 = (170, 170, 830, 830) if view == 0 else (-60, -60, 1060, 1060)
    b.rect(x0, y0, x1, y1, p.main, 6)
    b.rect(x0 + 34, y0 + 34, x1 - 34, y1 - 34, p.accent, 0)
    b.rect(x0 + 52, y0 + 52, x1 - 52, y1 - 52, p.main, 0)
    n = 7 if view == 0 else 6
    w = (x1 - x0 - 140) / n
    # Rows of leaning drops, the cloth's paisley, as plain shapes.
    for i in range(n):
        for j in range(n):
            cx, cy = x0 + 70 + w * (i + 0.5), y0 + 70 + w * (j + 0.5)
            tone = p.accent if (i + j) % 2 == 0 else p.accent_soft
            b.circle(cx, cy + w * 0.08, w * 0.24, tone)
            b.poly([(cx - w * 0.2, cy), (cx + w * 0.1, cy - w * 0.36), (cx + w * 0.2, cy)], tone)
            b.circle(cx, cy + w * 0.08, w * 0.09, p.main)


def cushion(b, view):
    p = b.pal
    b.shadow(500, 860, 600)
    x0, y0, x1, y1 = (200, 200, 800, 800) if view == 0 else (120, 250, 880, 780)
    # Soft corners: a plump square.
    b.rect(x0, y0, x1, y1, p.main, 90)
    for cx, cy in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
        b.circle(cx + (30 if cx == x0 else -30), cy + (30 if cy == y0 else -30), 42, p.main)
    stripes = [p.accent, p.light, p.mid, p.accent_soft, p.accent]
    h = (y1 - y0 - 120) / len(stripes)
    for i, tone in enumerate(stripes):
        b.rect(x0 + 40, y0 + 60 + i * h + 8, x1 - 40, y0 + 60 + (i + 1) * h - 8, tone, 10)
    band(b, y0 + 60 + 1.5 * h, x0 + 60, x1 - 60, p.main, p.accent, 56)
    band(b, y0 + 60 + 3.5 * h, x0 + 60, x1 - 60, p.main, p.light, 56)


def necklace(b, view, stone="accent"):
    p = b.pal
    g = p.tone(stone)
    if view == 0:
        b.arc(170, -330, 830, 560, 15, 165, p.mid, 14)
        for k in range(9):
            a = math.radians(30 + k * 15)
            b.circle(500 + 330 * math.cos(a), 115 + 445 * math.sin(a), 17, p.soft)
        b.poly([(500, 540), (590, 680), (500, 890), (410, 680)], p.mid)
        b.poly([(500, 585), (560, 688), (500, 835), (440, 688)], g)
        b.poly([(500, 585), (560, 688), (500, 696), (440, 688)], mix(g, WHITE, 0.35))
        b.circle(500, 545, 26, p.mid)
    else:
        b.shadow(500, 880, 300)
        b.poly([(500, 160), (700, 420), (500, 860), (300, 420)], p.mid)
        b.poly([(500, 230), (650, 425), (500, 770), (350, 425)], g)
        b.poly([(500, 230), (650, 425), (500, 450), (350, 425)], mix(g, WHITE, 0.35))
        b.poly([(500, 450), (650, 425), (500, 770)], mix(g, BLACK, 0.15))
        b.circle(500, 150, 34, None, outline=p.mid, width=14)


def bracelet(b, view):
    p = b.pal
    b.shadow(500, 800, 600)
    metal = p.accent
    if view == 0:
        b.oval(190, 290, 810, 760, metal)
        b.oval(260, 330, 740, 650, p.spots[0])
        b.oval(190, 290, 810, 760, None, outline=p.accent_dark, width=10)
        # The engraving: a row of diamonds along the front.
        for k in range(9):
            a = math.radians(30 + k * 15)
            x, y = 500 + 275 * math.cos(a), 505 + 205 * math.sin(a)
            b.poly([(x, y - 22), (x + 18, y), (x, y + 22), (x - 18, y)], p.light)
    else:
        b.rect(60, 330, 940, 690, metal, 40)
        b.rect(60, 330, 940, 690, None, 40, outline=p.accent_dark, width=12)
        band(b, 420, 110, 890, p.light, p.accent_dark, 78)
        band(b, 510, 110, 890, p.accent_dark, p.light, 78)
        band(b, 600, 110, 890, p.light, p.accent_dark, 78)


def earrings(b, view, stone="accent"):
    p = b.pal
    g = p.tone(stone)

    def one(x, y, s):
        b.arc(x - 46 * s, y - 150 * s, x + 46 * s, y - 20 * s, 180, 400, p.mid, 10 * s)
        b.circle(x, y, 26 * s, p.mid)
        b.oval(x - 74 * s, y + 30 * s, x + 74 * s, y + 250 * s, p.mid)
        b.oval(x - 52 * s, y + 56 * s, x + 52 * s, y + 224 * s, g)
        b.oval(x - 34 * s, y + 76 * s, x + 6 * s, y + 150 * s, mix(g, WHITE, 0.4))

    if view == 0:
        b.shadow(500, 830, 520)
        one(360, 360, 1.25)
        one(640, 360, 1.25)
    else:
        b.shadow(500, 880, 320)
        one(500, 330, 2.0)


def tile(b, view):
    p = b.pal

    def one(x0, y0, s):
        b.rect(x0, y0, x0 + s, y0 + s, p.light, s * 0.04)
        b.rect(x0 + s * 0.05, y0 + s * 0.05, x0 + s * 0.95, y0 + s * 0.95, p.main, 0)
        c = (x0 + s / 2, y0 + s / 2)
        # An eight-pointed star: two squares, one turned.
        r = s * 0.36
        for turn in (0, 45):
            pts = [(c[0] + r * math.cos(math.radians(turn + 45 + k * 90)), c[1] + r * math.sin(math.radians(turn + 45 + k * 90))) for k in range(4)]
            b.poly(pts, p.accent)
        b.circle(c[0], c[1], s * 0.15, p.light)
        b.circle(c[0], c[1], s * 0.07, p.main)
        for dx in (0.12, 0.88):
            for dy in (0.12, 0.88):
                b.circle(x0 + s * dx, y0 + s * dy, s * 0.045, p.accent_soft)

    if view == 0:
        b.shadow(500, 880, 600, 22)
        one(210, 210, 580)
    else:
        for i in range(2):
            for j in range(2):
                one(110 + i * 395, 110 + j * 395, 385)


def ring(b, view, stone="accent"):
    p = b.pal
    g = p.tone(stone)
    b.shadow(500, 860, 420)
    s = 1 if view == 0 else 1.45
    cy = 560 if view == 0 else 700
    b.circle(500, cy, 250 * s, None, outline=p.mid, width=44 * s)
    b.arc(500 - 250 * s, cy - 250 * s, 500 + 250 * s, cy + 250 * s, 200, 250, p.soft, 14 * s)
    top = cy - 250 * s
    b.rect(500 - 110 * s, top - 70 * s, 500 + 110 * s, top + 60 * s, p.mid, 30 * s)
    b.oval(500 - 86 * s, top - 120 * s, 500 + 86 * s, top + 30 * s, g)
    b.oval(500 - 56 * s, top - 100 * s, 500 - 6 * s, top - 40 * s, mix(g, WHITE, 0.4))


# ---- the restaurant ---------------------------------------------------------


def plate(b, cx, cy, r, rim=None):
    p = b.pal
    b.oval(cx - r, cy - r, cx + r, cy + r, rim or p.light, outline=p.soft, width=8)
    b.circle(cx, cy, r * 0.78, WHITE, outline=p.pale, width=6)


def dip(b, view, tone="accent_soft", garnish="dots"):
    """A bowl seen from above: a spread with a swirl and its garnish."""
    p = b.pal
    b.shadow(500, 860, 620, 30)
    r = 330 if view == 0 else 440
    cy = 490 if view == 0 else 560
    b.circle(500, cy, r, p.main)
    b.circle(500, cy, r * 0.88, p.tone(tone))
    for k, rr in enumerate((0.62, 0.4, 0.2)):
        b.arc(500 - r * rr, cy - r * rr, 500 + r * rr, cy + r * rr, 30 + k * 70, 300 + k * 70, mix(p.tone(tone), WHITE, 0.4), r * 0.04)
    if garnish == "dots":  # fried mint and walnut
        for k in range(7):
            a = math.radians(k * 51 + 10)
            b.circle(500 + r * 0.5 * math.cos(a), cy + r * 0.5 * math.sin(a), r * 0.06, p.dark if k % 2 else p.accent_dark)
        b.circle(500, cy, r * 0.12, p.light)
    elif garnish == "egg":
        b.circle(500 - r * 0.12, cy - r * 0.05, r * 0.3, p.light)
        b.circle(500 - r * 0.12, cy - r * 0.05, r * 0.13, p.accent)
        for k in range(5):
            a = math.radians(k * 60 - 40)
            b.circle(500 + r * 0.6 * math.cos(a), cy + r * 0.6 * math.sin(a), r * 0.05, p.dark)
    else:  # diced: a salad
        tones = [p.main, p.accent, p.light, p.mid, p.accent_dark]
        k = 0
        for i in range(-3, 4):
            for j in range(-3, 4):
                x, y = 500 + i * r * 0.2 + (j % 2) * r * 0.06, cy + j * r * 0.2
                if (x - 500) ** 2 + (y - cy) ** 2 < (r * 0.7) ** 2:
                    b.rect(x - r * 0.07, y - r * 0.07, x + r * 0.07, y + r * 0.07, tones[k % 5], r * 0.02)
                    k += 1


def rice(b, cx, cy, w, h):
    p = b.pal
    b.oval(cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2, mix(p.light, p.accent, 0.06), outline=p.pale, width=5)
    b.oval(cx - w * 0.2, cy - h * 0.34, cx + w * 0.2, cy + h * 0.02, mix(p.accent, WHITE, 0.25))
    for k in range(10):
        a = math.radians(k * 36 + 12)
        x, y = cx + w * 0.33 * math.cos(a), cy + h * 0.3 * math.sin(a)
        b.line([(x - 9, y - 4), (x + 9, y + 4)], p.pale, 6)


def kebab(b, view, kind="minced"):
    p = b.pal
    b.shadow(500, 850, 680, 30)
    s = 1 if view == 0 else 1.3
    plate(b, 500, 500, 400 * s)
    rice(b, 500 - 110 * s, 470, 380 * s, 300 * s)

    def skewers(o):
        tone = {"minced": p.main, "flat": p.dark, "chunks": p.accent}[kind]
        for i in range(2 if kind != "flat" else 1):
            y = 430 + i * 90 * s - (0 if kind != "flat" else -40)
            x0, x1 = 540, 540 + 250 * s
            if kind == "chunks":
                o.line([(x0 - 30, y), (x1 + 30, y)], p.mid, 8)
                for k in range(5):
                    x = x0 + (x1 - x0) * (k + 0.5) / 5
                    o.rect(x - 28 * s, y - 30 * s, x + 28 * s, y + 30 * s, tone, 12 * s)
                    o.rect(x - 14 * s, y - 22 * s, x + 4 * s, y - 8 * s, p.accent_soft, 5)
            else:
                thick = (34 if kind == "minced" else 52) * s
                o.rect(x0, y - thick, x1, y + thick, tone, thick if kind == "minced" else 16 * s)
                for k in range(6):
                    x = x0 + (x1 - x0) * (k + 0.7) / 6.4
                    o.line([(x, y - thick * 0.6), (x, y + thick * 0.6)], mix(tone, WHITE, 0.25), 7)

    b.turned(skewers, 24, (700, 500))
    # A grilled tomato and a leaf.
    b.circle(500 + 150 * s, 500 + 210 * s, 58 * s, p.accent_dark if kind != "chunks" else p.main)
    b.circle(500 + 136 * s, 500 + 196 * s, 18 * s, p.accent_soft)
    b.oval(500 - 30 * s, 500 + 200 * s, 500 + 70 * s, 500 + 250 * s, p.mid)


def stew(b, view, tone="main"):
    p = b.pal
    b.shadow(500, 850, 700, 30)
    if view == 0:
        plate(b, 350, 560, 270)
        rice(b, 350, 560, 330, 280)
        cx, cy, r = 660, 400, 250
    else:
        cx, cy, r = 500, 520, 400
    b.circle(cx, cy, r, p.accent if tone == "main" else p.main)
    b.circle(cx, cy, r * 0.86, p.tone(tone))
    for k in range(6):
        a = math.radians(k * 60 + 15)
        x, y = cx + r * 0.45 * math.cos(a), cy + r * 0.45 * math.sin(a)
        b.rect(x - r * 0.11, y - r * 0.09, x + r * 0.11, y + r * 0.09, mix(p.tone(tone), BLACK, 0.3), r * 0.05)
        b.circle(x + r * 0.16, y - r * 0.14, r * 0.045, p.accent_soft)
    b.circle(cx, cy, r * 0.12, mix(p.tone(tone), WHITE, 0.3))


def drink(b, view, kind="doogh"):
    p = b.pal
    b.shadow(500, 870, 320)
    x0, x1, top, base = 370, 630, 190, 860
    body = [(x0 - 30, top), (x1 + 30, top), (x1, base), (x0, base)]
    b.poly(body, p.light)
    if kind == "doogh":
        b.poly([(x0 - 24, top + 110), (x1 + 24, top + 110), (x1, base), (x0, base)], WHITE)
        b.oval(x0 - 26, top + 90, x1 + 26, top + 130, mix(WHITE, p.pale, 0.5))
        for x, y in ((430, 330), (560, 420), (470, 560), (580, 640), (440, 720)):
            b.circle(x, y, 9, p.mid)
        b.oval(450, top + 96, 520, top + 124, p.mid)
    else:
        fill = p.accent_soft
        b.poly([(x0 - 24, top + 110), (x1 + 24, top + 110), (x1, base), (x0, base)], fill)
        b.oval(x0 - 26, top + 90, x1 + 26, top + 130, mix(fill, WHITE, 0.3))
        for k in range(16):
            b.circle(405 + (k * 73) % 190, 560 + (k * k * 37 + k * 11) % 270, 7, p.dark)
        for x, y in ((440, 360), (540, 470)):
            b.rect(x, y, x + 64, y + 64, mix(WHITE, fill, 0.3), 10)
        b.line([(560, 90), (520, 760)], p.main, 16)
    # The glass's own edges over the drink.
    b.line([(x0 - 30, top), (x0, base)], p.soft, 10)
    b.line([(x1 + 30, top), (x1, base)], p.soft, 10)
    b.line([(x0, base), (x1, base)], p.soft, 14)
    b.oval(x0 - 30, top - 22, x1 + 30, top + 22, None, outline=p.soft, width=10)


def dessert(b, view, kind="faloodeh"):
    p = b.pal
    b.shadow(500, 860, 600, 30)
    r = 320 if view == 0 else 430
    cy = 490 if view == 0 else 560
    b.circle(500, cy, r, p.main)
    b.circle(500, cy, r * 0.88, p.light)
    if kind == "faloodeh":
        # Fine white noodles in a red syrup, with a slice of lime.
        b.circle(500, cy, r * 0.8, mix(p.main, WHITE, 0.55))
        for k in range(16):
            a = math.radians(k * 23)
            b.arc(500 - r * 0.6 + r * 0.25 * math.cos(a), cy - r * 0.6 + r * 0.25 * math.sin(a),
                  500 + r * 0.35 + r * 0.25 * math.cos(a), cy + r * 0.35 + r * 0.25 * math.sin(a),
                  k * 40, k * 40 + 150, WHITE, r * 0.03)
        b.slice(500 + r * 0.1, cy - r * 0.7, 500 + r * 0.7, cy - r * 0.1, 200, 20, p.accent)
        b.slice(500 + r * 0.18, cy - r * 0.62, 500 + r * 0.62, cy - r * 0.18, 200, 20, p.accent_pale)
    else:
        # Saffron pudding with a cinnamon lattice and pistachio dots.
        def lattice(o):
            for k in range(-3, 4):
                x = 500 + k * r * 0.26
                o.line([(x - r * 0.5, cy - r * 0.62), (x + r * 0.5, cy + r * 0.62)], p.main, r * 0.035)
                o.line([(x + r * 0.5, cy - r * 0.62), (x - r * 0.5, cy + r * 0.62)], p.main, r * 0.035)

        b.inside(500 - r * 0.8, cy - r * 0.8, 500 + r * 0.8, cy + r * 0.8, r * 0.8, p.accent, lattice)
        b.circle(500, cy, r * 0.8, None, outline=mix(p.accent, WHITE, 0.25), width=r * 0.05)
        for k in range(10):
            a = math.radians(k * 36)
            b.circle(500 + r * 0.62 * math.cos(a), cy + r * 0.62 * math.sin(a), r * 0.04, p.light)


# ---- what each pack gets ----------------------------------------------------

# pack → [(product slug, drawer, its arguments, number of views)]. A file is
# `<slug>-<view>.webp`, views counted from 1.
PACKS = {
    "mobile-shop": [
        ("galaxy-a55-128", phone, {"tone": "main", "lenses": 3}, 3),
        ("galaxy-a55-256", phone, {"tone": "dark", "lenses": 3}, 3),
        ("iphone-13-128", phone, {"tone": "light", "lenses": 2}, 3),
        ("iphone-15-256", phone, {"tone": "mid", "lenses": 2}, 3),
        ("redmi-note-13-128", phone, {"tone": "blend", "lenses": 3}, 3),
        ("poco-x6-pro-256", phone, {"tone": "accent", "lenses": 3}, 3),
        ("case-galaxy-a55", case, {}, 2),
        ("charger-samsung-25w", charger, {}, 2),
        ("redmi-buds-5", earbuds, {}, 2),
        ("glass-iphone-13", glass, {}, 2),
        ("screen-replacement", repair_screen, {}, 1),
        ("battery-replacement", repair_battery, {}, 1),
    ],
    "handicrafts": [
        ("bowl-turquoise", bowl, {"glaze": "accent"}, 2),
        ("vase-handmade", vase, {}, 2),
        ("cup-set-2", cups, {}, 2),
        ("wall-plate", wall_plate, {}, 2),
        ("tile-star", tile, {}, 2),
        ("kilim-1x15", kilim, {}, 2),
        ("termeh-table", termeh, {}, 2),
        ("jajim-cushion", cushion, {}, 2),
        ("necklace-turquoise", necklace, {"stone": "accent"}, 2),
        ("bracelet-copper", bracelet, {}, 2),
        ("earrings-agate", earrings, {"stone": "main"}, 2),
        ("ring-turquoise", ring, {"stone": "accent"}, 2),
    ],
    "restaurant": [
        ("kashk-bademjan", dip, {"tone": "accent_soft", "garnish": "dots"}, 2),
        ("mirza-ghasemi", dip, {"tone": "accent", "garnish": "egg"}, 2),
        ("salad-shirazi", dip, {"tone": "light", "garnish": "diced"}, 1),
        ("koobideh", kebab, {"kind": "minced"}, 2),
        ("joojeh", kebab, {"kind": "chunks"}, 2),
        ("barg", kebab, {"kind": "flat"}, 2),
        ("ghormeh", stew, {"tone": "dark"}, 2),
        ("fesenjan", stew, {"tone": "main"}, 2),
        ("doogh", drink, {"kind": "doogh"}, 1),
        ("sharbat", drink, {"kind": "sharbat"}, 1),
        ("faloodeh", dessert, {"kind": "faloodeh"}, 2),
        ("sholeh-zard", dessert, {"kind": "sholeh"}, 2),
    ],
}


def pack_json(pack):
    return json.loads((ROOT / "packs" / pack / "pack.json").read_text(encoding="utf-8"))


def files(pack):
    return [f"{slug}-{v + 1}.webp" for slug, _, _, views in PACKS[pack] for v in range(views)]


def draw(pack):
    theme = pack_json(pack)["theme"]
    pal = Palette(theme["primary"], theme["accent"])
    out = ROOT / "packs" / pack / "media"
    out.mkdir(parents=True, exist_ok=True)
    total = 0
    for slug, drawer, args, views in PACKS[pack]:
        for v in range(views):
            board = Board(pal, v)
            drawer(board, v, **args)
            path = out / f"{slug}-{v + 1}.webp"
            board.done().save(path, "WEBP", quality=QUALITY, method=6)
            total += path.stat().st_size
    print(f"{pack}: {len(files(pack))} pictures, {total // 1024} KiB, in {out.relative_to(ROOT)}")


def check(pack):
    """What is wrong between the pack's product photos and this list."""
    wrong = []
    drawn = set(files(pack))
    media = ROOT / "packs" / pack / "media"
    products = [row["data"] for row in pack_json(pack).get("seed", []) if row.get("type") == "shop_product"]
    if len(products) < 12:
        wrong.append(f"{pack}: {len(products)} products, fewer than 12")
    used = set()
    for product in products:
        photos = product.get("photos", [])
        if not 1 <= len(photos) <= 3:
            wrong.append(f"{pack}/{product['slug']}: {len(photos)} photos, not one to three")
        for photo in photos:
            name = photo["image"].removeprefix("media/")
            used.add(name)
            if name not in drawn:
                wrong.append(f"{pack}/{product['slug']}: {photo['image']} is not drawn by this script")
            elif not (media / name).is_file():
                wrong.append(f"{pack}/{product['slug']}: {photo['image']} is not on disk; run the script")
            if not photo.get("alt"):
                wrong.append(f"{pack}/{product['slug']}: {photo['image']} has no text")
    wrong += [f"{pack}: {name} is drawn but no product shows it" for name in sorted(drawn - used)]
    return wrong


def main(argv):
    names = [a for a in argv if not a.startswith("--")] or sorted(PACKS)
    unknown = [n for n in names if n not in PACKS]
    if unknown:
        sys.exit(f"no picture list for: {', '.join(unknown)} (known: {', '.join(sorted(PACKS))})")
    if "--check" in argv:
        wrong = [w for n in names for w in check(n)]
        if wrong:
            sys.exit("shop pictures and packs disagree:\n  " + "\n  ".join(wrong))
        print(f"ok: {sum(len(files(n)) for n in names)} pictures in {len(names)} packs")
        return
    if not features.check("webp"):
        sys.exit("Pillow needs WebP support")
    for n in names:
        draw(n)


if __name__ == "__main__":
    main(sys.argv[1:])
