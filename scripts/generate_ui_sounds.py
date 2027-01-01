#!/usr/bin/env python3
"""Synthesize the SwiftClean UI sound effects (soft, short, royalty-free).

Outputs (48 kHz, 16-bit PCM, mono):
  assets/audio/ui-click.wav
  assets/audio/ui-toggle.wav
  assets/audio/ui-success.wav
  assets/audio/ui-error.wav
  assets/audio/ui-notify.wav

Run:  python scripts/generate_ui_sounds.py
"""
from __future__ import annotations

import pathlib
import wave

import numpy as np

SR = 48000
OUT_DIR = pathlib.Path(__file__).resolve().parent.parent / "assets" / "audio"
PEAK_DBFS = -7.0


def t_axis(duration: float) -> np.ndarray:
    return np.arange(int(SR * duration), dtype=np.float64) / SR


def env_ad(t: np.ndarray, attack: float, decay: float) -> np.ndarray:
    a = np.clip(t / max(attack, 1e-5), 0.0, 1.0)
    d = np.exp(-np.clip(t - attack, 0.0, None) / max(decay, 1e-5))
    return a * d


def fade_edges(x: np.ndarray, ms_in: float = 3.0, ms_out: float = 8.0) -> np.ndarray:
    n_in = min(len(x), int(SR * ms_in / 1000))
    n_out = min(len(x), int(SR * ms_out / 1000))
    y = x.copy()
    if n_in:
        y[:n_in] *= np.linspace(0.0, 1.0, n_in) ** 2
    if n_out:
        y[-n_out:] *= np.linspace(1.0, 0.0, n_out) ** 2
    return y


def normalize(x: np.ndarray, peak_dbfs: float = PEAK_DBFS) -> np.ndarray:
    peak = float(np.max(np.abs(x))) or 1.0
    target = 10 ** (peak_dbfs / 20.0)
    return x * (target / peak)


def write_wav(name: str, x: np.ndarray) -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    x = np.clip(x, -1.0, 1.0)
    pcm = (x * 32767.0).astype("<i2")
    path = OUT_DIR / name
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())
    print(f"wrote {path.relative_to(OUT_DIR.parent.parent)}  ({path.stat().st_size} bytes, {len(x) / SR * 1000:.0f} ms)")


def place(dst: np.ndarray, src: np.ndarray, at_ms: float, gain: float = 1.0) -> None:
    start = int(SR * at_ms / 1000.0)
    end = min(len(dst), start + len(src))
    if end > start:
        dst[start:end] += src[: end - start] * gain


def sine(t: np.ndarray, freq: float) -> np.ndarray:
    return np.sin(2 * np.pi * freq * t)


def make_click() -> np.ndarray:
    dur = 0.055
    t = t_axis(dur)
    # soft woody tick: pitched sine falling slightly + a breath of filtered noise
    phase = 2 * np.pi * (1050 * t - 900 * t * t)
    body = np.sin(phase) * env_ad(t, 0.0015, 0.010)
    body += 0.35 * np.sin(2 * phase) * env_ad(t, 0.001, 0.006)
    rng = np.random.default_rng(7)
    noise = rng.standard_normal(len(t)) * env_ad(t, 0.0005, 0.004) * 0.10
    return fade_edges(normalize(body + noise), 1.5, 12.0)


def make_toggle() -> np.ndarray:
    dur = 0.085
    out = np.zeros(int(SR * dur))
    t1 = t_axis(0.030)
    tick1 = (sine(t1, 780) + 0.3 * sine(t1, 1560)) * env_ad(t1, 0.001, 0.007)
    t2 = t_axis(0.045)
    tick2 = (sine(t2, 1180) + 0.25 * sine(t2, 2360)) * env_ad(t2, 0.001, 0.011)
    place(out, tick1, 0.0, 0.8)
    place(out, tick2, 28.0, 1.0)
    return fade_edges(normalize(out), 1.5, 16.0)


def make_success() -> np.ndarray:
    dur = 0.34
    out = np.zeros(int(SR * dur))
    for at, freq, gain in ((0.0, 659.25, 0.85), (95.0, 880.0, 1.0)):
        t = t_axis(0.24)
        tone = (sine(t, freq) + 0.22 * sine(t, freq * 2) + 0.08 * sine(t, freq * 3)) * env_ad(t, 0.004, 0.065)
        place(out, tone, at, gain)
    return fade_edges(normalize(out), 3.0, 35.0)


def make_error() -> np.ndarray:
    dur = 0.26
    out = np.zeros(int(SR * dur))
    for at, freq, gain in ((0.0, 311.13, 0.9), (85.0, 246.94, 1.0)):
        t = t_axis(0.17)
        tone = (sine(t, freq) + 0.28 * sine(t, freq * 2) + 0.10 * sine(t, freq * 3)) * env_ad(t, 0.006, 0.055)
        place(out, tone, at, gain)
    return fade_edges(normalize(out, -8.0), 4.0, 40.0)


def make_notify() -> np.ndarray:
    dur = 0.36
    t = t_axis(dur - 0.01)
    f = 987.77  # B5 bell
    bell = (
        sine(t, f) * env_ad(t, 0.002, 0.075)
        + 0.45 * sine(t, f * 2.0) * env_ad(t, 0.002, 0.045)
        + 0.20 * sine(t, f * 3.01) * env_ad(t, 0.002, 0.028)
        + 0.12 * sine(t, f * 4.2) * env_ad(t, 0.002, 0.018)
    )
    out = np.zeros(int(SR * dur))
    place(out, bell, 0.0, 1.0)
    return fade_edges(normalize(out), 2.0, 40.0)


def main() -> None:
    write_wav("ui-click.wav", make_click())
    write_wav("ui-toggle.wav", make_toggle())
    write_wav("ui-success.wav", make_success())
    write_wav("ui-error.wav", make_error())
    write_wav("ui-notify.wav", make_notify())


if __name__ == "__main__":
    main()
