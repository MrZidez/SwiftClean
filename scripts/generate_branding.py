#!/usr/bin/env python3
"""Generate the SwiftClean brand mark (raster + vector) and all Windows icon sizes.

Outputs:
  assets/branding/swiftclean-master-1024.png   1024x1024 RGBA master (transparent corners)
  assets/branding/swiftclean.ico               multi-size icon (16..256)
  assets/branding/logo.svg                     vector source for in-app use
  assets/branding/icons/icon.png               512x512
  assets/branding/icons/32x32.png
  assets/branding/icons/128x128.png
  assets/branding/icons/128x128@2x.png
  assets/branding/icons/icon.ico

The mark: a rounded squircle tile with a cyan -> violet -> indigo gradient,
a bold four-point "clean" sparkle, a tapered comet swoosh and a small companion sparkle.

Run:  python scripts/generate_branding.py
"""
from __future__ import annotations

import math
import pathlib

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parent.parent
BRAND = ROOT / "assets" / "branding"
ICONS = BRAND / "icons"

SIZE = 1024          # logical canvas
S = 3                # supersample factor for the raster render
N = SIZE * S

TILE = (40.0, 40.0, 984.0, 984.0)  # x0, y0, x1, y1
TILE_RX = 212.0

GRAD_STOPS = (0.0, 0.52, 1.0)
GRAD_COLORS = ((34, 211, 238), (124, 58, 237), (30, 27, 75))  # #22D3EE -> #7C3AED -> #1E1B4B
GLOW = (300.0, 230.0, 560.0, 0.30)   # cx, cy, radius, strength (white glow)
SHADE = (960.0, 990.0, 760.0, 0.36)  # cx, cy, radius, strength (dark corner)

MAIN_SPARKLE = dict(cx=422.0, cy=453.0, R=232.0, k=0.17)
SMALL_SPARKLE = dict(cx=776.0, cy=267.0, R=74.0, k=0.20)
SWOOSH = dict(cx=466.0, cy=467.0, Rc=346.0, wmax=66.0, a0=150.0, a1=-32.0, power=0.85)

ICON_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


# --------------------------------------------------------------------------- geometry
def _quad(p0, p1, p2, steps=32):
    out = []
    for i in range(steps + 1):
        t = i / steps
        x = (1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0]
        y = (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1]
        out.append((x, y))
    return out


def sparkle_points(cx, cy, R, k=0.18, steps=32):
    corners = [(cx, cy - R), (cx + R, cy), (cx, cy + R), (cx - R, cy)]
    ctrl = [(cx + k * R, cy - k * R), (cx + k * R, cy + k * R), (cx - k * R, cy + k * R), (cx - k * R, cy - k * R)]
    pts = []
    for i in range(4):
        seg = _quad(corners[i], ctrl[i], corners[(i + 1) % 4], steps)
        pts.extend(seg if i == 0 else seg[1:])
    return pts


def swoosh_points(cx, cy, Rc, wmax, a0, a1, power=0.85, steps=160):
    outer, inner = [], []
    for i in range(steps + 1):
        u = i / steps
        th = math.radians(a0 + (a1 - a0) * u)
        w = wmax * (math.sin(math.pi * u) ** power)
        ro = Rc + w * 0.5
        ri = Rc - w * 0.5
        outer.append((cx + ro * math.cos(th), cy + ro * math.sin(th)))
        inner.append((cx + ri * math.cos(th), cy + ri * math.sin(th)))
    return outer + inner[::-1]


def shapes():
    return [
        sparkle_points(**MAIN_SPARKLE),
        sparkle_points(**SMALL_SPARKLE),
        swoosh_points(**SWOOSH),
    ]


def fmt(pts):
    return " ".join(f"{x:.2f},{y:.2f}" for x, y in pts)


# --------------------------------------------------------------------------- raster
def hex_rgb(c):
    return f"#{c[0]:02X}{c[1]:02X}{c[2]:02X}"


def render_master() -> Image.Image:
    # --- gradient + glows, computed in float32 at supersampled resolution
    x = np.arange(N, dtype=np.float32) / S
    y = np.arange(N, dtype=np.float32) / S
    xx = x[None, :]
    yy = y[:, None]

    t = np.clip(((xx - TILE[0]) * 0.58 + (yy - TILE[1]) * 0.42) / (TILE[2] - TILE[0]), 0.0, 1.0)
    chans = []
    for c in range(3):
        vals = [GRAD_COLORS[i][c] for i in range(3)]
        chans.append(np.interp(t, GRAD_STOPS, vals).astype(np.float32))

    # soft white glow, top-left
    gx, gy, gr, gs = GLOW
    d = np.sqrt((xx - gx) ** 2 + (yy - gy) ** 2)
    ga = gs * np.clip(1.0 - d / gr, 0.0, 1.0) ** 2
    for c in range(3):
        chans[c] = chans[c] * (1.0 - ga) + 255.0 * ga

    # soft dark shade, bottom-right
    sx, sy, sr, ss = SHADE
    d2 = np.sqrt((xx - sx) ** 2 + (yy - sy) ** 2)
    sa = ss * np.clip(1.0 - d2 / sr, 0.0, 1.0) ** 1.6
    for c in range(3):
        chans[c] = chans[c] * (1.0 - sa)

    rgb = np.stack([np.clip(chans[c], 0, 255).astype(np.uint8) for c in range(3)], axis=-1)
    base = Image.fromarray(rgb, "RGB").convert("RGBA")

    # --- symbol: blurred halo underneath, crisp white shapes on top
    poly = shapes()
    crisp = Image.new("L", (N, N), 0)
    dc = ImageDraw.Draw(crisp)
    for p in poly:
        dc.polygon([(px * S, py * S) for px, py in p], fill=255)
    halo = crisp.filter(ImageFilter.GaussianBlur(radius=16.0 * S))

    base = Image.alpha_composite(base, _tinted(halo, 255, 255, 255, 0.30))
    base = Image.alpha_composite(base, _tinted(crisp, 255, 255, 255, 1.0))

    # --- rounded tile mask + downsample
    tile_mask = Image.new("L", (N, N), 0)
    ImageDraw.Draw(tile_mask).rounded_rectangle(
        [TILE[0] * S, TILE[1] * S, TILE[2] * S, TILE[3] * S], radius=TILE_RX * S, fill=255
    )
    base.putalpha(tile_mask)
    return base.resize((SIZE, SIZE), Image.LANCZOS)


def _tinted(mask: Image.Image, r: int, g: int, b: int, opacity: float) -> Image.Image:
    a = mask.point(lambda v: int(v * opacity))
    solid = Image.new("L", mask.size, 0)
    return Image.merge("RGBA", (Image.new("L", mask.size, r), Image.new("L", mask.size, g), Image.new("L", mask.size, b), a))


# --------------------------------------------------------------------------- vector
def render_svg() -> str:
    poly = shapes()
    swoosh_poly = fmt(poly[2])
    main_poly = fmt(poly[0])
    small_poly = fmt(poly[1])
    g0, g1, g2 = (hex_rgb(c) for c in GRAD_COLORS)
    gx, gy, gr, gs = GLOW
    sx, sy, sr, ss = SHADE
    x0, y0, x1, y1 = TILE
    lines = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">',
        "  <defs>",
        f'    <clipPath id="sc-tile"><rect x="{x0:g}" y="{y0:g}" width="{x1 - x0:g}" height="{y1 - y0:g}" rx="{TILE_RX:g}"/></clipPath>',
        '    <linearGradient id="sc-grad" gradientUnits="userSpaceOnUse" x1="120" y1="90" x2="910" y2="980">',
        f'      <stop offset="0" stop-color="{g0}"/>',
        f'      <stop offset="0.52" stop-color="{g1}"/>',
        f'      <stop offset="1" stop-color="{g2}"/>',
        "    </linearGradient>",
        f'    <radialGradient id="sc-glow" gradientUnits="userSpaceOnUse" cx="{gx:g}" cy="{gy:g}" r="{gr:g}">',
        f'      <stop offset="0" stop-color="#FFFFFF" stop-opacity="{gs:g}"/>',
        '      <stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>',
        "    </radialGradient>",
        f'    <radialGradient id="sc-shade" gradientUnits="userSpaceOnUse" cx="{sx:g}" cy="{sy:g}" r="{sr:g}">',
        f'      <stop offset="0" stop-color="#05030F" stop-opacity="{ss:g}"/>',
        '      <stop offset="1" stop-color="#05030F" stop-opacity="0"/>',
        "    </radialGradient>",
        '    <filter id="sc-blur" x="-20%" y="-20%" width="140%" height="140%">',
        '      <feGaussianBlur stdDeviation="16"/>',
        "    </filter>",
        "  </defs>",
        '  <g clip-path="url(#sc-tile)">',
        f'    <rect x="{x0:g}" y="{y0:g}" width="{x1 - x0:g}" height="{y1 - y0:g}" fill="url(#sc-grad)"/>',
        f'    <rect x="{x0:g}" y="{y0:g}" width="{x1 - x0:g}" height="{y1 - y0:g}" fill="url(#sc-glow)"/>',
        f'    <rect x="{x0:g}" y="{y0:g}" width="{x1 - x0:g}" height="{y1 - y0:g}" fill="url(#sc-shade)"/>',
        '    <g fill="#FFFFFF" opacity="0.32" filter="url(#sc-blur)">',
        f'      <polygon points="{main_poly}"/>',
        f'      <polygon points="{small_poly}"/>',
        f'      <polygon points="{swoosh_poly}"/>',
        "    </g>",
        '    <g fill="#FFFFFF">',
        f'      <polygon points="{main_poly}"/>',
        f'      <polygon points="{small_poly}"/>',
        f'      <polygon points="{swoosh_poly}"/>',
        "    </g>",
        "  </g>",
        "</svg>",
        "",
    ]
    return "\n".join(lines)


# --------------------------------------------------------------------------- main
def main() -> None:
    BRAND.mkdir(parents=True, exist_ok=True)
    ICONS.mkdir(parents=True, exist_ok=True)

    master = render_master()
    master_path = BRAND / "swiftclean-master-1024.png"
    master.save(master_path, format="PNG", optimize=True)
    print(f"wrote {master_path.relative_to(ROOT)}")

    ico_path = BRAND / "swiftclean.ico"
    master.save(ico_path, format="ICO", sizes=[(s, s) for s in ICON_SIZES])
    print(f"wrote {ico_path.relative_to(ROOT)}")

    svg_path = BRAND / "logo.svg"
    svg_path.write_text(render_svg(), encoding="utf-8", newline="\n")
    print(f"wrote {svg_path.relative_to(ROOT)}")

    # Tauri / NSIS icon set
    for name, s in (("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256), ("icon.png", 512)):
        img = master if s == 1024 else master.resize((s, s), Image.LANCZOS)
        out = ICONS / name
        img.save(out, format="PNG", optimize=True)
        print(f"wrote {out.relative_to(ROOT)}")

    ico2 = ICONS / "icon.ico"
    master.save(ico2, format="ICO", sizes=[(s, s) for s in ICON_SIZES])
    print(f"wrote {ico2.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
