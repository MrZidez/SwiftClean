import type { LangCode } from '../lib/types';
import { LANG_CODES } from '../lib/types';

import en from './locales/en.json';
import ru from './locales/ru.json';
import zh from './locales/zh.json';
import es from './locales/es.json';
import de from './locales/de.json';
import fr from './locales/fr.json';
import pt from './locales/pt.json';
import ja from './locales/ja.json';
import ko from './locales/ko.json';
import tr from './locales/tr.json';

const MESSAGES: Record<LangCode, Record<string, string>> = { en, ru, zh, es, de, fr, pt, ja, ko, tr };

const flagModules = import.meta.glob('../../assets/flags/*.svg', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>;

export const FLAGS: Record<LangCode, string> = LANG_CODES.reduce(
  (acc, code) => {
    const key = Object.keys(flagModules).find((k) => k.endsWith(`/${code}.svg`));
    acc[code] = key ? flagModules[key] : '';
    return acc;
  },
  {} as Record<LangCode, string>,
);

export interface LangMeta {
  code: LangCode;
  native: string;
  english: string;
  bcp47: string;
}

export const LANG_META: LangMeta[] = [
  { code: 'en', native: 'English', english: 'English', bcp47: 'en-US' },
  { code: 'ru', native: 'Русский', english: 'Russian', bcp47: 'ru-RU' },
  { code: 'zh', native: '简体中文', english: 'Chinese (Simplified)', bcp47: 'zh-CN' },
  { code: 'es', native: 'Español', english: 'Spanish', bcp47: 'es-ES' },
  { code: 'de', native: 'Deutsch', english: 'German', bcp47: 'de-DE' },
  { code: 'fr', native: 'Français', english: 'French', bcp47: 'fr-FR' },
  { code: 'pt', native: 'Português', english: 'Portuguese', bcp47: 'pt-BR' },
  { code: 'ja', native: '日本語', english: 'Japanese', bcp47: 'ja-JP' },
  { code: 'ko', native: '한국어', english: 'Korean', bcp47: 'ko-KR' },
  { code: 'tr', native: 'Türkçe', english: 'Turkish', bcp47: 'tr-TR' },
];

const BCP47: Record<LangCode, string> = LANG_META.reduce(
  (acc, m) => {
    acc[m.code] = m.bcp47;
    return acc;
  },
  {} as Record<LangCode, string>,
);

class I18nStore {
  locale = $state<LangCode>('en');

  setLocale(code: LangCode): void {
    if (!LANG_CODES.includes(code)) code = 'en';
    this.locale = code;
    if (typeof document !== 'undefined') document.documentElement.lang = BCP47[code];
  }

  has(key: string): boolean {
    return key in MESSAGES[this.locale] || key in MESSAGES.en;
  }

  t(key: string, params?: Record<string, string | number>): string {
    let s = MESSAGES[this.locale][key] ?? MESSAGES.en[key] ?? key;
    if (params) {
      for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
    }
    return s;
  }

  /** Translate a free-form code coming from the backend, falling back to the backend message. */
  tr(code: string, fallback?: string, params?: Record<string, string | number>): string {
    const key = code || '';
    const msg = MESSAGES[this.locale][key] ?? MESSAGES.en[key];
    if (msg !== undefined) {
      let s = msg;
      if (params) for (const [k, v] of Object.entries(params)) s = s.replaceAll(`{${k}}`, String(v));
      return s;
    }
    return fallback && fallback.length > 0 ? fallback : key;
  }

  meta(code: LangCode): LangMeta {
    return LANG_META.find((m) => m.code === code) ?? LANG_META[0];
  }
}

export const i18n = new I18nStore();
export { BCP47 };
