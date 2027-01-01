import type { ApiError, Toast } from '../types';
import { i18n } from '../../i18n/i18n.svelte';

class ToastStore {
  items = $state<Toast[]>([]);
  private seq = 0;

  push(kind: Toast['kind'], text: string, ttl = 4200): number {
    const id = ++this.seq;
    this.items = [...this.items, { id, kind, text }];
    if (ttl > 0) setTimeout(() => this.dismiss(id), ttl);
    return id;
  }

  ok(text: string): void {
    this.push('success', text);
  }

  info(text: string): void {
    this.push('info', text);
  }

  warn(text: string): void {
    this.push('warn', text, 5200);
  }

  error(text: string): void {
    this.push('error', text, 6000);
  }

  fromError(err: unknown): void {
    const e = (err ?? {}) as Partial<ApiError>;
    const code = e.code || 'err.failed';
    const text = i18n.tr(code, e.message || undefined);
    this.push('error', text, 6000);
  }

  dismiss(id: number): void {
    this.items = this.items.filter((t) => t.id !== id);
  }
}

export const toastStore = new ToastStore();
