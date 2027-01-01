import type { BackdropMode, Settings, ThemeId } from './types';

import bgDark from '../../assets/backgrounds/dark.webp';
import bgLight from '../../assets/backgrounds/light.webp';
import bgCyberpunk from '../../assets/backgrounds/cyberpunk.webp';
import bgMinimal from '../../assets/backgrounds/minimal.webp';
import bgAnime from '../../assets/backgrounds/anime-neon.webp';

export interface ThemeDef {
  id: ThemeId;
  nameKey: string;
  descKey: string;
  dark: boolean;
  accent: string;
  accent2: string;
  bg: string;
  dimColor: string; // rgb triplet used for the background veil
  surfaceRgb: string;
  surfaceStrongRgb: string;
  text: string;
  textDim: string;
  textMute: string;
  border: string;
  borderStrong: string;
  bgImage: string;
  defaultDim: number;
  radius: number;
  shadow: string;
  backdrop: BackdropMode;
}

export const THEMES: Record<ThemeId, ThemeDef> = {
  dark: {
    id: 'dark',
    nameKey: 'settings.themeName.dark',
    descKey: 'settings.themeDesc.dark',
    dark: true,
    accent: '#22d3ee',
    accent2: '#8b5cf6',
    bg: '#070912',
    dimColor: '5, 8, 20',
    surfaceRgb: '15, 19, 34',
    surfaceStrongRgb: '23, 29, 50',
    text: '#eef2ff',
    textDim: '#a8b2d1',
    textMute: '#6e7998',
    border: 'rgba(255, 255, 255, 0.085)',
    borderStrong: 'rgba(255, 255, 255, 0.16)',
    bgImage: bgDark,
    defaultDim: 42,
    radius: 16,
    shadow: '0 18px 44px rgba(0, 0, 0, 0.44)',
    backdrop: 'mica',
  },
  light: {
    id: 'light',
    nameKey: 'settings.themeName.light',
    descKey: 'settings.themeDesc.light',
    dark: false,
    accent: '#2563eb',
    accent2: '#7c3aed',
    bg: '#eef2fb',
    dimColor: '244, 247, 254',
    surfaceRgb: '255, 255, 255',
    surfaceStrongRgb: '255, 255, 255',
    text: '#0f172a',
    textDim: '#46556e',
    textMute: '#7a889f',
    border: 'rgba(15, 23, 42, 0.09)',
    borderStrong: 'rgba(15, 23, 42, 0.18)',
    bgImage: bgLight,
    defaultDim: 22,
    radius: 16,
    shadow: '0 18px 44px rgba(30, 41, 90, 0.14)',
    backdrop: 'mica',
  },
  cyberpunk: {
    id: 'cyberpunk',
    nameKey: 'settings.themeName.cyberpunk',
    descKey: 'settings.themeDesc.cyberpunk',
    dark: true,
    accent: '#ff2bd6',
    accent2: '#00f0ff',
    bg: '#06030f',
    dimColor: '6, 2, 16',
    surfaceRgb: '16, 9, 34',
    surfaceStrongRgb: '27, 14, 54',
    text: '#fbf4ff',
    textDim: '#c7aeea',
    textMute: '#8b72b6',
    border: 'rgba(0, 240, 255, 0.16)',
    borderStrong: 'rgba(255, 43, 214, 0.38)',
    bgImage: bgCyberpunk,
    defaultDim: 36,
    radius: 12,
    shadow: '0 20px 50px rgba(0, 0, 0, 0.55)',
    backdrop: 'acrylic',
  },
  minimal: {
    id: 'minimal',
    nameKey: 'settings.themeName.minimal',
    descKey: 'settings.themeDesc.minimal',
    dark: true,
    accent: '#e2e5ec',
    accent2: '#8b93a7',
    bg: '#101113',
    dimColor: '12, 13, 15',
    surfaceRgb: '24, 25, 28',
    surfaceStrongRgb: '32, 33, 37',
    text: '#f3f4f6',
    textDim: '#b3b6be',
    textMute: '#7b7f88',
    border: 'rgba(255, 255, 255, 0.075)',
    borderStrong: 'rgba(255, 255, 255, 0.16)',
    bgImage: bgMinimal,
    defaultDim: 46,
    radius: 8,
    shadow: '0 12px 30px rgba(0, 0, 0, 0.35)',
    backdrop: 'solid',
  },
  anime: {
    id: 'anime',
    nameKey: 'settings.themeName.anime',
    descKey: 'settings.themeDesc.anime',
    dark: true,
    accent: '#ff6fb5',
    accent2: '#8b7bff',
    bg: '#0b0718',
    dimColor: '10, 4, 26',
    surfaceRgb: '23, 13, 46',
    surfaceStrongRgb: '35, 19, 68',
    text: '#fff2fb',
    textDim: '#dcb8ea',
    textMute: '#a082bf',
    border: 'rgba(255, 111, 181, 0.18)',
    borderStrong: 'rgba(255, 111, 181, 0.42)',
    bgImage: bgAnime,
    defaultDim: 28,
    radius: 20,
    shadow: '0 20px 50px rgba(8, 2, 24, 0.55)',
    backdrop: 'acrylic',
  },
};

export const THEME_IDS: ThemeId[] = ['dark', 'light', 'cyberpunk', 'minimal', 'anime'];

export const ACCENT_SWATCHES: string[] = [
  '#22d3ee',
  '#3b82f6',
  '#6366f1',
  '#8b5cf6',
  '#a855f7',
  '#ec4899',
  '#f43f5e',
  '#f97316',
  '#f59e0b',
  '#eab308',
  '#22c55e',
  '#10b981',
  '#14b8a6',
  '#e2e5ec',
];

function clamp(n: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, n));
}

export function hexToRgb(hex: string): [number, number, number] {
  let h = hex.replace('#', '').trim();
  if (h.length === 3) h = h.split('').map((c) => c + c).join('');
  const n = Number.parseInt(h, 16);
  if (Number.isNaN(n) || h.length !== 6) return [34, 211, 238];
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function rgbToHex(r: number, g: number, b: number): string {
  const c = (v: number) => clamp(Math.round(v), 0, 255).toString(16).padStart(2, '0');
  return `#${c(r)}${c(g)}${c(b)}`;
}

export function rgbToHsl(r: number, g: number, b: number): [number, number, number] {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  let h = 0;
  const l = (max + min) / 2;
  const d = max - min;
  if (d !== 0) {
    const s = d / (1 - Math.abs(2 * l - 1));
    if (max === r) h = ((g - b) / d) % 6;
    else if (max === g) h = (b - r) / d + 2;
    else h = (r - g) / d + 4;
    h *= 60;
    if (h < 0) h += 360;
    return [h, s, l];
  }
  return [0, 0, l];
}

export function hslToHex(h: number, s: number, l: number): string {
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const hp = (((h % 360) + 360) % 360) / 60;
  const x = c * (1 - Math.abs((hp % 2) - 1));
  let r = 0, g = 0, b = 0;
  if (hp < 1) [r, g, b] = [c, x, 0];
  else if (hp < 2) [r, g, b] = [x, c, 0];
  else if (hp < 3) [r, g, b] = [0, c, x];
  else if (hp < 4) [r, g, b] = [0, x, c];
  else if (hp < 5) [r, g, b] = [x, 0, c];
  else [r, g, b] = [c, 0, x];
  const m = l - c / 2;
  return rgbToHex((r + m) * 255, (g + m) * 255, (b + m) * 255);
}

function luminance(hex: string): number {
  const [r, g, b] = hexToRgb(hex).map((v) => {
    const s = v / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** Apply a theme + user customisation to the document root as CSS variables. */
export function applyTheme(settings: Settings): ThemeDef {
  const theme = THEMES[settings.theme] ?? THEMES.dark;
  const root = document.documentElement;
  const style = root.style;

  const accent = /^#[0-9a-fA-F]{6}$/.test(settings.accent ?? '') ? (settings.accent as string) : theme.accent;
  const [ar, ag, ab] = hexToRgb(accent);
  const accentRgb = `${ar}, ${ag}, ${ab}`;
  const accentText = luminance(accent) > 0.45 ? '#0a0c14' : '#ffffff';

  // secondary accent derived from the theme, harmonised with a custom accent if present
  let accent2 = theme.accent2;
  if (settings.accent) {
    const [h, s, l] = rgbToHsl(ar, ag, ab);
    accent2 = hslToHex(h + 48, clamp(s * 0.95, 0.35, 0.95), clamp(l + 0.06, 0.45, 0.72));
  }
  const [a2r, a2g, a2b] = hexToRgb(accent2);

  const g = clamp(settings.glass, 0, 100) / 100;
  const radius = clamp(settings.radius, 0, 32);
  const dim = clamp(settings.backgroundDim, 0, 92) / 100;
  const hasImage = settings.background === 'theme' && !!theme.bgImage;
  const imgDim = hasImage ? dim : 0;

  const set = (k: string, v: string) => style.setProperty(k, v);

  root.dataset.theme = theme.id;
  root.dataset.mode = theme.dark ? 'dark' : 'light';
  root.dataset.backdrop = settings.backdrop;
  style.colorScheme = theme.dark ? 'dark' : 'light';

  set('--bg', theme.bg);
  set('--text', theme.text);
  set('--text-dim', theme.textDim);
  set('--text-mute', theme.textMute);
  set('--border', theme.border);
  set('--border-strong', theme.borderStrong);
  set('--surface-rgb', theme.surfaceRgb);
  set('--surface-strong-rgb', theme.surfaceStrongRgb);
  set('--dim-color', theme.dimColor);
  set('--accent', accent);
  set('--accent-rgb', accentRgb);
  set('--accent-2', accent2);
  set('--accent-2-rgb', `${a2r}, ${a2g}, ${a2b}`);
  set('--accent-text', accentText);
  set('--shadow', theme.shadow);
  set('--bg-image', hasImage ? `url("${theme.bgImage}")` : 'none');
  set('--bg-dim', String(imgDim.toFixed(3)));
  set('--radius', `${radius}px`);
  set('--radius-sm', `${Math.round(radius * 0.6)}px`);
  set('--radius-lg', `${Math.round(radius * 1.3)}px`);

  // glass transparency: 0 = almost solid cards, 100 = very translucent
  set('--surface-a', (0.46 + 0.4 * g).toFixed(3));
  set('--surface-2-a', (0.56 + 0.34 * g).toFixed(3));
  set('--sidebar-a', (0.4 + 0.42 * g).toFixed(3));
  set('--topbar-a', (0.34 + 0.36 * g).toFixed(3));
  set('--dock-a', (0.62 + 0.28 * g).toFixed(3));
  set('--glass-blur', `${Math.round(10 + 22 * g)}px`);
  set('--input-a', (0.5 + 0.3 * g).toFixed(3));
  set('--hover-a', theme.dark ? '0.07' : '0.05');

  return theme;
}
