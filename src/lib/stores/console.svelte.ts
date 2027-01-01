import { api, onLog } from '../api';
import type { ConsoleEntry, LogEvent } from '../types';
import type { UnlistenFn } from '@tauri-apps/api/event';

const MAX_ENTRIES = 800;

class ConsoleStore {
  entries = $state<ConsoleEntry[]>([]);
  private seq = 0;
  private unlisten: UnlistenFn | null = null;

  async init(): Promise<void> {
    if (this.unlisten) return;
    try {
      this.unlisten = await onLog((e) => this.pushEvent(e));
    } catch {
      /* running outside Tauri */
    }
  }

  pushEvent(e: LogEvent): void {
    this.push({
      ts: e.ts || Date.now(),
      source: e.source || 'app',
      level: e.level || 'info',
      code: e.code || '',
      message: e.message || e.code || '',
      detail: e.detail,
    });
  }

  push(entry: Omit<ConsoleEntry, 'id'>): ConsoleEntry {
    const full: ConsoleEntry = { id: ++this.seq, ...entry };
    const next = [...this.entries, full];
    this.entries = next.length > MAX_ENTRIES ? next.slice(next.length - MAX_ENTRIES) : next;
    return full;
  }

  /** Log a UI-side action (persisted to the action log file by the backend). */
  ui(level: LogEvent['level'], code: string, message = '', detail?: string): void {
    const e: LogEvent = { ts: Date.now(), source: 'ui', level, code, message: message || code, detail };
    this.pushEvent(e);
    api.logUi(e).catch(() => {
      /* logging must never break the UI */
    });
  }

  clear(): void {
    this.entries = [];
  }

  dump(): string {
    return this.entries
      .map((e) => {
        const t = new Date(e.ts).toISOString();
        const detail = e.detail ? ` | ${e.detail}` : '';
        return `[${t}] [${e.level.toUpperCase()}] [${e.source}] ${e.code}: ${e.message}${detail}`;
      })
      .join('\n');
  }
}

export const consoleStore = new ConsoleStore();
