import { api, toApiError } from '../api';
import type { ApiError } from '../types';
import { toastStore } from './toast.svelte';
import { i18n } from '../../i18n/i18n.svelte';

const HELPER_ERROR_CODES = new Set([
  'err.elevation_cancelled',
  'err.helper_exited',
  'err.helper_timeout',
  'err.helper_start_failed',
  'err.no_helper',
]);

class HelperStore {
  active = $state(false);
  starting = $state(false);
  private queue: Promise<void> = Promise.resolve();

  async refresh(): Promise<void> {
    try {
      const s = await api.helperStatus();
      this.active = s.active;
    } catch {
      this.active = false;
    }
  }

  async start(silent = false): Promise<boolean> {
    if (this.starting) return false;
    this.starting = true;
    try {
      const s = await api.helperStart();
      this.active = s.active;
      if (this.active && !silent) toastStore.ok(i18n.t('toast.helperStarted'));
      return this.active;
    } catch (e) {
      this.active = false;
      if (!silent) this.handleError(e);
      return false;
    } finally {
      this.starting = false;
    }
  }

  async stop(): Promise<void> {
    try {
      await api.helperStop();
    } catch {
      /* ignore */
    }
    this.active = false;
    toastStore.info(i18n.t('toast.helperStopped'));
  }

  /** Run a privileged operation; marks the session as inactive if the helper went away.
   *  Operations are serialized because the helper accepts one request at a time. */
  async run<T>(fn: () => Promise<T>): Promise<T> {
    const previous = this.queue;
    let release!: () => void;
    this.queue = new Promise<void>((resolve) => {
      release = resolve;
    });
    await previous;
    try {
      const result = await fn();
      if (!this.active) this.active = true;
      return result;
    } catch (e) {
      const err = toApiError(e);
      if (HELPER_ERROR_CODES.has(err.code)) {
        this.active = false;
        this.starting = false;
      }
      throw err;
    } finally {
      release();
    }
  }

  /** Runs a privileged operation, reporting failures through the shared error handler. */
  async runPrivileged<T>(fn: () => Promise<T>, successToast?: string): Promise<T | undefined> {
    try {
      const res = await this.run(fn);
      if (successToast) toastStore.ok(successToast);
      return res;
    } catch (e) {
      this.handleError(e);
      return undefined;
    }
  }

  handleError(e: unknown): ApiError {
    const err = toApiError(e);
    if (HELPER_ERROR_CODES.has(err.code)) this.active = false;
    const key = `err.${err.code.replace(/^err\./, '')}`;
    const text = i18n.tr(key, err.message || undefined);
    toastStore.error(text);
    return err;
  }
}

export const helperStore = new HelperStore();
