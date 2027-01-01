import { api } from '../api';
import { applyTheme, THEMES } from '../themes';
import type { LangCode, Settings } from '../types';
import { LANG_CODES } from '../types';
import { i18n } from '../../i18n/i18n.svelte';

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

    this.value = { ...DEFAULT_SETTINGS, ...(stored ?? {}), language };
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
