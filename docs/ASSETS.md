# SwiftClean — Asset Specification

This document lists every media asset used by SwiftClean, where it lives, and the exact
format it must have. All paths are relative to the repository root.

## Status overview

| Asset group | Path | Status |
|---|---|---|
| App icon, logo, Windows icon set | `assets/branding/` | Generated (in repo) |
| 10 language flags | `assets/flags/` | Generated (in repo) |
| Theme backgrounds | `assets/backgrounds/` | Delivered and bundled (5 WebP images, in repo) |
| Background music & UI sounds | `assets/audio/` | Delivered and bundled (2 music tracks + 5 synthesized UI sounds, in repo) |

Everything under `assets/` is source material. The Tauri frontend imports these files at build
time, so they are embedded into the final `.exe` (no runtime downloads, no hidden network calls).

---

## 1. Branding (generated, no action needed)

Reproducible via `python scripts/generate_branding.py` (requires Pillow + NumPy).

| File | Format | Notes |
|---|---|---|
| `assets/branding/swiftclean-master-1024.png` | PNG, 1024×1024, RGBA, transparent corners | Master icon: cyan → violet → indigo squircle, white four-point sparkle, tapered comet swoosh, small companion sparkle |
| `assets/branding/swiftclean.ico` | ICO, 16/20/24/32/40/48/64/128/256 px, 32-bit RGBA | Windows executable icon |
| `assets/branding/logo.svg` | SVG, `viewBox="0 0 1024 1024"` | Vector source, used in-app (sidebar / about screen) |
| `assets/branding/icons/icon.ico`, `icon.png` (512), `128x128.png`, `128x128@2x.png`, `32x32.png` | PNG / ICO | Icon set consumed by Tauri bundler (NSIS installer, window icon) |

If the mark is ever redesigned, replace `swiftclean-master-1024.png` (1024×1024 PNG, RGBA,
rounded tile with transparent corners) and re-run the script to regenerate the vector and `.ico`.

---

## 2. Language flags (generated, no action needed)

Reproducible via `python scripts/generate_flags.py`.

| Language | Code | File |
|---|---|---|
| English | `en` | `assets/flags/en.svg` |
| Русский | `ru` | `assets/flags/ru.svg` |
| 简体中文 | `zh` | `assets/flags/zh.svg` |
| Español | `es` | `assets/flags/es.svg` |
| Deutsch | `de` | `assets/flags/de.svg` |
| Français | `fr` | `assets/flags/fr.svg` |
| Português | `pt` | `assets/flags/pt.svg` |
| 日本語 | `ja` | `assets/flags/ja.svg` |
| 한국어 | `ko` | `assets/flags/ko.svg` |
| Türkçe | `tr` | `assets/flags/tr.svg` |

Specification for all flags: SVG, `viewBox="0 0 28 20"` (1.4:1), rounded corners (`rx=4.2`),
flat colors, no text, no raster images, no external references. Rendered in the language menu at
28×20 CSS px (crisp at any DPI). Custom raster flags are not needed — Windows does not render
flag emoji, which is why SwiftClean ships its own SVG set.

---

## 3. Theme backgrounds — delivered

Used as full-window background images behind a translucent UI layer. Stored in
`assets/backgrounds/`. All five backgrounds were delivered by the maintainer, converted to WebP
and are bundled into the application.

| File | Status | Used by | Content guidance |
|---|---|---|---|
| `assets/backgrounds/cyberpunk.webp` | Delivered (187 KB) | Cyberpunk | Night city / neon streets / abstract circuit-grid, deep blues, purples, magenta & cyan accents |
| `assets/backgrounds/anime-neon.webp` | Delivered (287 KB) | Anime / Neon | Neon-lit night scene in anime aesthetic, pinks/violets/teals, safe-for-work, no text |
| `assets/backgrounds/dark.webp` | Delivered (29 KB) | Dark | Subtle dark abstract texture (low contrast) |
| `assets/backgrounds/light.webp` | Delivered (29 KB) | Light | Subtle light abstract texture (soft, airy, low contrast) |
| `assets/backgrounds/minimal.webp` | Delivered (27 KB) | Minimalism | Almost flat, near-monochrome paper/mesh texture |

If a background file is ever removed, that theme simply falls back to its built-in CSS gradient.

Technical requirements for every background:

- **Aspect / resolution:** 16:9, target **2560×1440** (1920×1080 or 3840×2160 are accepted; the UI
  crops with `background-size: cover` and `background-position: center`).
- **Target file:** WebP, quality ~85, **≤ 900 KB per image** (sources up to ~10 MB are fine, they
  will be re-encoded).
- **Color profile:** sRGB, opaque (no alpha channel).
- **Composition:** overall mid-to-dark luminance for the Cyberpunk/Anime-Neon themes. Keep the
  **left ~320 px and the top ~48 px low in contrast and detail** (navigation sidebar and title
  bar overlay there). Avoid important subjects at the extreme edges.
- **No text, no watermarks, no logos, no UI mockups.**
- **Content:** SFW only; no real people's likenesses.

---

## 4. Audio — delivered

Stored in `assets/audio/`. The two music tracks were delivered by the maintainer; the five UI
sounds are synthesized by `scripts/generate_ui_sounds.py`.

### 4.1 Background music (in-app ambient / lo-fi player)

| File | Status | Purpose |
|---|---|---|
| `assets/audio/ambient-lofi.mp3` | Delivered (3.6 MB) | Default loop: calm lo-fi / warm ambient |
| `assets/audio/ambient-focus.mp3` | Delivered (3.7 MB) | Second track: deep-focus ambient / space pad |

- **Duration:** 2–5 minutes, loop-friendly (first and last seconds should match in mood/level;
  a clean loop point is ideal — otherwise a short crossfade will be applied).
- **Target encoding:** MP3, 44.1 kHz, stereo, 128–160 kbps CBR, **≤ 7 MB per track**
  (a 3-minute track at 160 kbps is ~3.5 MB).
- **Loudness:** integrated ≈ **−16 LUFS** (±2), true peak ≤ −1 dBTP, no clipping, no sudden loud
  transients, no spoken vocals. Soft musical texture only.
- **Rights:** must be your own work or licensed for redistribution inside a GPL-3.0 open-source
  application (CC0, CC-BY 3.0/4.0, or equivalent). Record attribution in
  `assets/audio/CREDITS.md`.

### 4.2 UI sounds (delivered, synthesized)

| File | Status | Purpose | Target |
|---|---|---|---|
| `assets/audio/ui-click.wav` | Delivered | Button click | WAV PCM 16-bit, mono, short, peak ≈ −8 dBFS, fade in/out |
| `assets/audio/ui-toggle.wav` | Delivered | Toggle switch | same, ~90 ms |
| `assets/audio/ui-success.wav` | Delivered | Completed scan / applied preset | same, soft chime |
| `assets/audio/ui-error.wav` | Delivered | Failed action / warning | same, soft low tone |
| `assets/audio/ui-notify.wav` | Delivered | Notifications (restore point created, update ready) | same, ~300 ms |

No clipping, no DC offset, no silence padding longer than 10 ms. If UI sounds are absent, the app
falls back to a tiny built-in synthesized click (or silence if the user disables SFX).

### 4.3 Credits

Whenever audio is added, also drop `assets/audio/CREDITS.md`:

```markdown
| File | Title | Author | Source URL | License |
|---|---|---|---|---|
| ambient-lofi.mp3 | ... | ... | ... | CC BY 4.0 |
| ui-click.wav | ... | ... | ... | CC0 1.0 |
```

It will be linked from `README.md` and the in-app About/Settings screen.

---

## 5. Replacing assets

1. Replace files in place using the exact names above.
2. Regenerate branding or synthesized UI sounds with the scripts in `scripts/` when applicable.
3. Run `npm run build` to verify the frontend still bundles every asset.
4. Update `assets/audio/CREDITS.md` whenever a music track changes.
