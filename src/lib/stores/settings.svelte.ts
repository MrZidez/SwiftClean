import { api } from '../api';
import { applyTheme, THEMES } from '../themes';
import type { LangCode, Settings, ThemeId } from '../types';
import { LANG_CODES } from '../types';
import { i18n } from '../../i18n/i18n.svelte';

/** Older builds stored theme display names instead of ids; map them during migration. */
const LEGACY_THEMES: Record<string, ThemeId> = {
  midnight: 'dark',
  'midnight dark': 'dark',
  dark: 'dark',
  daylight: 'light',
  light: 'light',
  cyberpunk: 'cyberpunk',
  minimal: 'minimal',
  minimalism: 'minimal',
  anime: 'anime',
  'anime neon': 'anime',
  neon: 'anime',
};

function clamp(value: unknown, min: number, max: number, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value) ? Math.min(max, Math.max(min, value)) : fallback;
}

/** Accepts only settings that still make sense for this build, filling the rest from defaults. */
function sanitize(stored: Partial<Settings> | null, language: LangCode): Settings {
  const merged: Settings = { ...DEFAULT_SETTINGS, ...(stored ?? {}), language };
  const rawTheme = typeof merged.theme === 'string' ? merged.theme.trim().toLowerCase() : '';
  merged.theme = (merged.theme in THEMES ? merged.theme : LEGACY_THEMES[rawTheme]) ?? 'dark';
  if (merged.backdrop !== 'mica' && merged.backdrop !== 'acrylic' && merged.backdrop !== 'solid') {
    merged.backdrop = DEFAULT_SETTINGS.backdrop;
  }
  if (merged.background !== 'theme' && merged.background !== 'none') merged.background = DEFAULT_SETTINGS.background;
  if (merged.musicTrack !== 'lofi' && merged.musicTrack !== 'focus') merged.musicTrack = DEFAULT_SETTINGS.musicTrack;
  if (typeof merged.accent !== 'string' || !/^#[0-9a-fA-F]{6}$/.test(merged.accent)) merged.accent = null;
  merged.radius = Math.round(clamp(merged.radius, 0, 32, DEFAULT_SETTINGS.radius));
  merged.glass = Math.round(clamp(merged.glass, 0, 100, DEFAULT_SETTINGS.glass));
  merged.backgroundDim = Math.round(clamp(merged.backgroundDim, 0, 92, DEFAULT_SETTINGS.backgroundDim));
  merged.musicVolume = clamp(merged.musicVolume, 0, 1, DEFAULT_SETTINGS.musicVolume);
  merged.consoleHeight = Math.round(clamp(merged.consoleHeight, 120, 520, DEFAULT_SETTINGS.consoleHeight));
  merged.sfx = merged.sfx === true;
  merged.musicAutoplay = merged.musicAutoplay === true;
  merged.restorePointBeforeClean = merged.restorePointBeforeClean === true;
  merged.autoCheckUpdates = merged.autoCheckUpdates !== false;
  merged.consoleOpen = merged.consoleOpen === true;
  merged.reducedMotion = merged.reducedMotion === true;
  return merged;
}

export const DEFAULT_SETTINGS: Settings = {
  version: 1,
  language: 'en',
  theme: 'dark',
  accent: null,
  radius: 16,
  glass: 55,
  backdrop: 'mica',
  background: 'theme',
  backgroundDim: 42,
  sfx: true,
  musicAutoplay: false,
  musicVolume: 0.35,
  musicTrack: 'lofi',
  restorePointBeforeClean: false,
  autoCheckUpdates: true,
  consoleOpen: false,
  consoleHeight: 230,
  reducedMotion: false,
};

class SettingsStore {
  value = $state<Settings>({ ...DEFAULT_SETTINGS });
  loaded = $state(false);
  private saveTimer: ReturnType<typeof setTimeout> | null = null;
  private lastBackdropKey = '';

  async load(): Promise<void> {
    let stored: Partial<Settings> | null = null;
    try {
      stored = await api.loadSettings();
    } catch {
      stored = null;
    }

    let language = 'en' as LangCode;
    if (stored && typeof stored.language === 'string' && (LANG_CODES as string[]).includes(stored.language)) {
      language = stored.language as LangCode;
    } else {
      try {
        const detected = await api.detectLanguage();
        if ((LANG_CODES as string[]).includes(detected)) language = detected as LangCode;
      } catch {
        /* keep English */
      }
    }

    this.value = sanitize(stored, language);
    this.apply();
    this.loaded = true;
    if (!stored) this.saveNow();
  }

  update(patch: Partial<Settings>): void {
    this.value = { ...this.value, ...patch };
    this.apply();
    this.scheduleSave();
  }

  reset(): void {
    this.value = { ...DEFAULT_SETTINGS, language: this.value.language };
    this.apply();
    this.saveNow();
  }

  apply(): void {
    applyTheme(this.value);
    i18n.setLocale(this.value.language);
    this.applyBackdrop();
  }

  applyBackdrop(): void {
    const theme = THEMES[this.value.theme] ?? THEMES.dark;
    const key = `${this.value.backdrop}|${theme.dark ? 'd' : 'l'}|${this.value.glass}`;
    if (key === this.lastBackdropKey) return;
    this.lastBackdropKey = key;
    api.setBackdrop(this.value.backdrop, theme.dark, this.value.glass).catch(() => {
      /* Mica/Acrylic is a progressive enhancement; CSS fallbacks handle unsupported systems. */
    });
  }

  private scheduleSave(): void {
    if (this.saveTimer) clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => this.saveNow(), 200);
  }

  private saveNow(): void {
    if (this.saveTimer) {
      clearTimeout(this.saveTimer);
      this.saveTimer = null;
    }
    const plain = $state.snapshot(this.value) as Settings;
    api.saveSettings(plain).catch(() => {
      /* keep running with in-memory settings */
    });
  }
}

export const settingsStore = new SettingsStore();
