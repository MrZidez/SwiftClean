#!/usr/bin/env python3
"""Generate the 10 rounded, flat-style language flag icons for SwiftClean.

Output: assets/flags/<code>.svg  (viewBox 0 0 28 20, clipped rounded rectangle)
Codes:  en ru zh es de fr pt ja ko tr

Run:  python scripts/generate_flags.py
"""
from __future__ import annotations

import math
import pathlib

OUT_DIR = pathlib.Path(__file__).resolve().parent.parent / "assets" / "flags"
W, H, R = 28.0, 20.0, 4.2  # canvas size and corner radius (all flags share 1.4:1 box)


def header() -> str:
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W:g} {H:g}" '
        f'width="{W:g}" height="{H:g}">'
    )


def wrap(cid: str, body: str, defs: str = "") -> str:
    return (
        header()
        + f'<defs><clipPath id="{cid}"><rect width="{W:g}" height="{H:g}" rx="{R}"/></clipPath>{defs}</defs>'
        + f'<g clip-path="url(#{cid})">{body}</g>'
        + (
            f'<rect x="0.4" y="0.4" width="{W - 0.8:g}" height="{H - 0.8:g}" '
            f'rx="{R - 0.4}" fill="none" stroke="#0B1020" stroke-opacity="0.18" stroke-width="0.8"/>'
        )
        + "</svg>\n"
    )


def star_points(cx: float, cy: float, r_out: float, r_in: float, rot: float = 0.0, n: int = 5) -> str:
    pts = []
    for k in range(2 * n):
        ang = math.radians(-90.0 + rot + k * 180.0 / n)
        r = r_out if k % 2 == 0 else r_in
        pts.append(f"{cx + r * math.cos(ang):.2f},{cy + r * math.sin(ang):.2f}")
    return " ".join(pts)


def star(cx: float, cy: float, r_out: float, r_in: float, rot: float = 0.0, fill: str = "#FFFFFF") -> str:
    return f'<polygon points="{star_points(cx, cy, r_out, r_in, rot)}" fill="{fill}"/>'


# --------------------------------------------------------------------------- en (United States)
def flag_en() -> str:
    cid = "sc-flag-en"
    stripe_h = H / 13.0
    cw, ch = 11.6, stripe_h * 7.0
    body = [f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>']
    for i in range(13):
        if i % 2 == 0:
            body.append(f'<rect y="{i * stripe_h:.3f}" width="{W}" height="{stripe_h + 0.02:.3f}" fill="#B22234"/>')
    body.append(f'<rect width="{cw:.3f}" height="{ch:.3f}" fill="#3C3B6E"/>')
    for row in range(10):
        y = (row + 0.5) * ch / 10.0
        if row % 2 == 0:
            xs = [(c + 0.5) * cw / 12.0 for c in (0, 2, 4, 6, 8, 10)]
        else:
            xs = [(c + 0.5) * cw / 12.0 for c in (1, 3, 5, 7, 9)]
        for x in xs:
            body.append(star(x, y, 0.62, 0.26))
    return wrap(cid, "".join(body))


# --------------------------------------------------------------------------- ru
def flag_ru() -> str:
    body = (
        f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>'
        f'<rect y="{H / 3:.3f}" width="{W}" height="{H / 3:.3f}" fill="#0039A6"/>'
        f'<rect y="{2 * H / 3:.3f}" width="{W}" height="{H / 3 + 0.02:.3f}" fill="#D52B1E"/>'
    )
    return wrap("sc-flag-ru", body)


# --------------------------------------------------------------------------- zh (China, simplified)
def flag_zh() -> str:
    body = [f'<rect width="{W}" height="{H}" fill="#DE2910"/>']
    bx, by = 4.9, 4.95
    body.append(star(bx, by, 2.85, 1.11, 0.0, "#FFDE00"))
    for x, y, r in ((9.55, 1.95, 0.98), (11.55, 4.15, 0.98), (11.55, 7.45, 0.98), (9.55, 9.65, 0.98)):
        rot = math.degrees(math.atan2(by - y, bx - x)) + 90.0
        body.append(star(x, y, r, r * 0.40, rot, "#FFDE00"))
    return wrap("sc-flag-zh", "".join(body))


# --------------------------------------------------------------------------- es (Spain)
def flag_es() -> str:
    shield = "M 7.05,7.95 L 10.35,7.95 L 10.35,10.85 Q 10.35,12.25 8.70,12.95 Q 7.05,12.25 7.05,10.85 Z"
    defs = f'<clipPath id="sc-es-shield"><path d="{shield}"/></clipPath>'
    crest = [
        f'<g clip-path="url(#sc-es-shield)">',
        # Castile (red, gold castle)
        '<rect x="6.8" y="7.8" width="1.95" height="2.72" fill="#C60B1E"/>',
        '<rect x="7.42" y="8.62" width="0.66" height="1.02" fill="#FFC400"/>',
        '<rect x="7.28" y="8.36" width="0.24" height="0.34" fill="#FFC400"/>',
        '<rect x="7.63" y="8.36" width="0.24" height="0.34" fill="#FFC400"/>',
        '<rect x="7.98" y="8.36" width="0.24" height="0.34" fill="#FFC400"/>',
        '<rect x="7.22" y="9.78" width="1.06" height="0.22" fill="#FFC400"/>',
        # Leon (white, red lion)
        '<rect x="8.7" y="7.8" width="1.8" height="2.72" fill="#F7F3E8"/>',
        '<path d="M 9.1,9.05 L 9.42,8.42 L 9.72,8.95 L 10.12,8.72 L 10.02,9.42 L 10.28,9.9 L 9.62,9.86 L 9.34,10.2 L 9.06,9.74 L 8.82,9.36 Z" fill="#C60B1E"/>',
        # Aragon (gold, red pallets)
        '<rect x="6.8" y="10.5" width="1.95" height="1.2" fill="#FFC400"/>',
        '<rect x="7.2" y="10.5" width="0.3" height="1.2" fill="#C60B1E"/>',
        '<rect x="7.72" y="10.5" width="0.3" height="1.2" fill="#C60B1E"/>',
        '<rect x="8.24" y="10.5" width="0.3" height="1.2" fill="#C60B1E"/>',
        # Navarre (red, gold chains)
        '<rect x="8.7" y="10.5" width="1.8" height="1.2" fill="#C60B1E"/>',
        '<path d="M 8.95,10.72 L 10.25,12.3 M 10.25,10.72 L 8.95,12.3 M 9.6,10.6 L 9.6,12.55" fill="none" stroke="#FFC400" stroke-width="0.2"/>',
        '<circle cx="9.6" cy="11.6" r="0.22" fill="#C60B1E"/>',
        # Bourbon oval
        '<ellipse cx="8.7" cy="10.0" rx="0.5" ry="0.68" fill="#FFFFFF" stroke="#2B4EA2" stroke-width="0.2"/>',
        '<rect x="8.62" y="9.45" width="0.16" height="1.1" fill="#FFC400"/>',
        "</g>",
        f'<path d="{shield}" fill="none" stroke="#8A5A00" stroke-width="0.28" stroke-linejoin="round"/>',
        # Pillars of Hercules
        '<rect x="6.28" y="8.6" width="0.34" height="3.4" rx="0.12" fill="#E8D7A8" stroke="#8A5A00" stroke-width="0.14"/>',
        '<rect x="10.78" y="8.6" width="0.34" height="3.4" rx="0.12" fill="#E8D7A8" stroke="#8A5A00" stroke-width="0.14"/>',
        # simple crown on top
        '<path d="M 7.55,7.98 L 7.8,7.35 L 8.2,7.78 L 8.7,7.2 L 9.2,7.78 L 9.6,7.35 L 9.85,7.98 Z" fill="#C60B1E" stroke="#8A5A00" stroke-width="0.14" stroke-linejoin="round"/>',
    ]
    body = (
        f'<rect width="{W}" height="{H}" fill="#AA151B"/>'
        f'<rect y="5" width="{W}" height="10" fill="#F1BF00"/>'
        f'<rect y="15" width="{W}" height="5" fill="#AA151B"/>'
        + "".join(crest)
    )
    return wrap("sc-flag-es", body, defs)


# --------------------------------------------------------------------------- de
def flag_de() -> str:
    body = (
        f'<rect width="{W}" height="{H}" fill="#000000"/>'
        f'<rect y="{H / 3:.3f}" width="{W}" height="{H / 3:.3f}" fill="#DD0000"/>'
        f'<rect y="{2 * H / 3:.3f}" width="{W}" height="{H / 3 + 0.02:.3f}" fill="#FFCE00"/>'
    )
    return wrap("sc-flag-de", body)


# --------------------------------------------------------------------------- fr
def flag_fr() -> str:
    body = (
        f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>'
        f'<rect width="{W / 3:.3f}" height="{H}" fill="#0055A4"/>'
        f'<rect x="{2 * W / 3:.3f}" width="{W / 3 + 0.02:.3f}" height="{H}" fill="#EF4135"/>'
    )
    return wrap("sc-flag-fr", body)


# --------------------------------------------------------------------------- pt (Portugal)
def flag_pt() -> str:
    gx = 11.2  # green section width
    cx, cy = gx, 10.0
    shield = "M 9.95,8.0 L 12.45,8.0 L 12.45,10.55 Q 12.45,11.9 11.2,12.6 Q 9.95,11.9 9.95,10.55 Z"
    parts = [
        f'<rect width="{W}" height="{H}" fill="#DA291C"/>',
        f'<rect width="{gx:g}" height="{H}" fill="#046A38"/>',
        # armillary sphere
        f'<circle cx="{cx}" cy="{cy}" r="3.85" fill="none" stroke="#FFE900" stroke-width="0.8"/>',
        f'<ellipse cx="{cx}" cy="{cy}" rx="3.85" ry="1.75" fill="none" stroke="#FFE900" stroke-width="0.55"/>',
        f'<path d="M {cx - 3.85},{cy} L {cx + 3.85},{cy}" stroke="#FFE900" stroke-width="0.55"/>',
        # shield
        f'<path d="{shield}" fill="#FFFFFF" stroke="#DA291C" stroke-width="0.55" stroke-linejoin="round"/>',
        # five blue quinas (cross)
        '<rect x="10.98" y="8.62" width="0.44" height="0.44" fill="#003399"/>',
        '<rect x="10.44" y="9.16" width="0.44" height="0.44" fill="#003399"/>',
        '<rect x="11.52" y="9.16" width="0.44" height="0.44" fill="#003399"/>',
        '<rect x="10.98" y="9.16" width="0.44" height="0.44" fill="#003399"/>',
        '<rect x="10.98" y="9.70" width="0.44" height="0.44" fill="#003399"/>',
        # gold bezants inside the quinas
        *[
            f'<circle cx="{x:.2f}" cy="{y:.2f}" r="0.085" fill="#FFE900"/>'
            for (x, y) in (
                (11.2, 8.84), (10.66, 9.38), (11.74, 9.38), (11.2, 9.38), (10.66, 9.38),
                (11.2, 9.92), (11.2, 9.38), (10.66, 9.38), (11.74, 9.38),
            )
        ],
        # castle at bottom centre of the red border
        '<rect x="10.95" y="11.55" width="0.5" height="0.5" rx="0.08" fill="#FFE900"/>',
    ]
    return wrap("sc-flag-pt", "".join(parts))


# --------------------------------------------------------------------------- ja
def flag_ja() -> str:
    body = (
        f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>'
        f'<circle cx="{W / 2:g}" cy="{H / 2:g}" r="5.7" fill="#BC002D"/>'
    )
    return wrap("sc-flag-ja", body)


# --------------------------------------------------------------------------- ko (South Korea)
def _trigram(x: float, y: float, rot: float, pattern: tuple[int, int, int]) -> str:
    """pattern: 1 = solid bar, 0 = broken bar. Bars stacked top-to-bottom in local space."""
    bar_w, bar_h, gap = 4.4, 0.62, 0.42
    total_h = 3 * bar_h + 2 * gap
    parts = [f'<g transform="translate({x:g} {y:g}) rotate({rot:g})">']
    for i, solid in enumerate(pattern):
        by = -total_h / 2 + i * (bar_h + gap)
        if solid:
            parts.append(f'<rect x="{-bar_w / 2:g}" y="{by:.2f}" width="{bar_w:g}" height="{bar_h:g}" rx="0.28" fill="#0B0B0B"/>')
        else:
            half = (bar_w - 0.62) / 2
            parts.append(f'<rect x="{-bar_w / 2:g}" y="{by:.2f}" width="{half:.2f}" height="{bar_h:g}" rx="0.28" fill="#0B0B0B"/>')
            parts.append(f'<rect x="{0.62 / 2:.2f}" y="{by:.2f}" width="{half:.2f}" height="{bar_h:g}" rx="0.28" fill="#0B0B0B"/>')
    parts.append("</g>")
    return "".join(parts)


def flag_ko() -> str:
    cx, cy, r = 14.0, 10.0, 4.3
    # taegeuk: red upper half, blue lower half, interlocking S-curve
    red = (
        f"M {cx - r:g},{cy:g} A {r:g},{r:g} 0 0 1 {cx + r:g},{cy:g} "
        f"A {r / 2:g},{r / 2:g} 0 0 1 {cx:g},{cy:g} "
        f"A {r / 2:g},{r / 2:g} 0 0 0 {cx - r:g},{cy:g} Z"
    )
    body = [
        f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>',
        f'<circle cx="{cx:g}" cy="{cy:g}" r="{r:g}" fill="#0047A0"/>',
        f'<path d="{red}" fill="#CD2E3A"/>',
        _trigram(6.3, 4.15, -45.0, (1, 1, 1)),   # geon  (heaven) top-left
        _trigram(21.7, 4.15, 45.0, (0, 1, 0)),   # gam   (water)  top-right
        _trigram(6.3, 15.85, -45.0, (1, 0, 1)),  # ri    (fire)   bottom-left
        _trigram(21.7, 15.85, 45.0, (0, 0, 0)),  # gon   (earth)  bottom-right
    ]
    return wrap("sc-flag-ko", "".join(body))


# --------------------------------------------------------------------------- tr
def flag_tr() -> str:
    body = (
        f'<rect width="{W}" height="{H}" fill="#E30A17"/>'
        '<circle cx="10.7" cy="10" r="4.05" fill="#FFFFFF"/>'
        '<circle cx="11.98" cy="10" r="3.24" fill="#E30A17"/>'
        + star(17.35, 10.0, 2.0, 0.78, -90.0, "#FFFFFF")
    )
    return wrap("sc-flag-tr", body)


FLAGS = {
    "en": flag_en,
    "ru": flag_ru,
    "zh": flag_zh,
    "es": flag_es,
    "de": flag_de,
    "fr": flag_fr,
    "pt": flag_pt,
    "ja": flag_ja,
    "ko": flag_ko,
    "tr": flag_tr,
}


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for code, fn in FLAGS.items():
        path = OUT_DIR / f"{code}.svg"
        path.write_text(fn(), encoding="utf-8", newline="\n")
        print(f"wrote {path.relative_to(OUT_DIR.parent.parent)}  ({path.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
