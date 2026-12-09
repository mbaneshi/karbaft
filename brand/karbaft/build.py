"""Build the Karbaft brand v1.0 logo set (spec 2026-12-09-brand-identity-v1-design).

Run from the repo root:

    uv run --with fonttools --with brotli --with uharfbuzz --with cairosvg \
        python -I brand/karbaft/build.py

Reads only the vendored Vazirmatn (variable, `wght` axis). Every word is
shaped with HarfBuzz and written as <path> outlines, so no file needs a font
at view time. Output is deterministic: running it twice changes nothing.
"""

from __future__ import annotations

import io
from pathlib import Path

import cairosvg
import uharfbuzz as hb
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "brand/karbaft"
STATIC = ROOT / "web/dashboard/static"
FONT = STATIC / "fonts/Vazirmatn.woff2"

# The approved palette (final).
TEAL_DEEP = "#006B70"
TEAL_BRIGHT = "#38C8BE"
SAFFRON = "#F2B84B"
EMERALD = "#159A80"
INK = "#11262D"
IVORY = "#FFF8ED"

NAME_FA = "کاربافت"
NAME_LATIN = "Karbaft"

SVG_NS = 'xmlns="http://www.w3.org/2000/svg"'


def symbol(mode: str) -> str:
    """The four-arm symbol on a 120 x 120 grid (geometry from the approved kit)."""
    c1, c2, c3, c4, core = TEAL_DEEP, TEAL_BRIGHT, SAFFRON, EMERALD, INK
    if mode == "dark":
        c1, c2, c3, c4, core = TEAL_BRIGHT, IVORY, SAFFRON, EMERALD, IVORY
    elif mode == "mono":
        c1 = c2 = c3 = c4 = core = INK
    return "".join(
        f'<polygon points="{pts}" fill="{fill}"/>'
        for pts, fill in [
            ("18,18 68,18 54,38 38,38 38,54 18,68", c1),
            ("102,18 102,68 82,54 82,38 66,38 52,18", c2),
            ("102,102 52,102 66,82 82,82 82,66 102,52", c3),
            ("18,102 18,52 38,66 38,82 54,82 68,102", c4),
            ("60,48 72,60 60,72 48,60", core),
        ]
    )


def num(x: float) -> str:
    s = f"{x:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


class Face:
    """One static instance of Vazirmatn at a given weight."""

    def __init__(self, weight: int) -> None:
        font = TTFont(FONT)
        inst = instantiateVariableFont(font, {"wght": weight})
        buf = io.BytesIO()
        inst.flavor = None
        inst.save(buf)
        self.data = buf.getvalue()
        self.font = TTFont(io.BytesIO(self.data))
        self.upm = self.font["head"].unitsPerEm
        self.glyphs = self.font.getGlyphSet()
        self.order = self.font.getGlyphOrder()

    def outline(self, text: str, size: float, tracking: float = 0.0) -> tuple[str, float]:
        """`text` shaped and outlined at `size` px, origin at the left end of
        the baseline. Returns the path data and the advance width in px."""
        face = hb.Face(self.data)
        f = hb.Font(face)
        buf = hb.Buffer()
        buf.add_str(text)
        buf.guess_segment_properties()
        hb.shape(f, buf, {"kern": True, "liga": True})
        scale = size / self.upm
        x = 0.0
        parts = []
        for info, pos in zip(buf.glyph_infos, buf.glyph_positions):
            name = self.order[info.codepoint]
            pen = SVGPathPen(self.glyphs, ntos=num)
            gx = x + pos.x_offset * scale
            gy = -pos.y_offset * scale
            self.glyphs[name].draw(TransformPen(pen, (scale, 0, 0, -scale, gx, gy)))
            d = pen.getCommands()
            if d:
                parts.append(d)
            x += pos.x_advance * scale + tracking
        return "".join(parts), x - tracking


def svg(view: str, body: str) -> str:
    return f'<svg {SVG_NS} viewBox="{view}" fill="none">{body}</svg>\n'


def lockup(mode: str, latin: Face, persian: Face) -> str:
    bg, fg, fa = (IVORY, INK, TEAL_DEEP) if mode == "light" else (INK, IVORY, TEAL_BRIGHT)
    lat, _ = latin.outline(NAME_LATIN, 44, tracking=-1.5)
    per, w = persian.outline(NAME_FA, 44)
    return svg(
        "0 0 520 140",
        f'<rect width="520" height="140" fill="{bg}"/>'
        f'<g transform="translate(24,10)">{symbol(mode)}</g>'
        f'<path transform="translate(166,84)" fill="{fg}" d="{lat}"/>'
        f'<line x1="348" y1="42" x2="348" y2="98" stroke="{fg}" stroke-opacity="0.22" stroke-width="2"/>'
        f'<path transform="translate({num(492 - w)},85)" fill="{fa}" d="{per}"/>',
    )


def tile(rx: int) -> str:
    """The symbol on an ink tile, 512 x 512 (app icon, PWA icons, avatar).
    The symbol stays inside the central 80 % circle, so the tile is also a
    safe maskable icon."""
    corner = f' rx="{rx}"' if rx else ""
    return svg(
        "0 0 512 512",
        f'<rect width="512" height="512"{corner} fill="{INK}"/>'
        f'<g transform="translate(64,64) scale(3.2)">{symbol("dark")}</g>',
    )


def png(source: str, size: int, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(cairosvg.svg2png(bytestring=source.encode(), output_width=size, output_height=size))


def main() -> None:
    latin = Face(800)
    persian = Face(700)
    files = {
        OUT / "symbol-light.svg": svg("0 0 120 120", symbol("light")),
        OUT / "symbol-dark.svg": svg("0 0 120 120", symbol("dark")),
        OUT / "symbol-mono.svg": svg("0 0 120 120", symbol("mono")),
        OUT / "lockup-light.svg": lockup("light", latin, persian),
        OUT / "lockup-dark.svg": lockup("dark", latin, persian),
        OUT / "app-icon.svg": tile(112),
        STATIC / "favicon.svg": tile(112),
    }
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    square = tile(0)
    png(square, 512, OUT / "avatar-512.png")
    png(square, 192, STATIC / "icons/icon-192.png")
    png(square, 512, STATIC / "icons/icon-512.png")
    png(square, 180, STATIC / "icons/apple-touch-icon.png")
    for p in [*files, OUT / "avatar-512.png"]:
        print(p.relative_to(ROOT))


if __name__ == "__main__":
    main()
