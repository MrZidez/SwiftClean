import { api, onUpdaterProgress, toApiError } from '../api';
import type { UpdateInfo } from '../types';
import { toastStore } from './toast.svelte';
import { audio } from './audio.svelte';
import { i18n } from '../../i18n/i18n.svelte';

class UpdaterStore {
  checking = $state(false);
  info = $state<UpdateInfo | null>(null);
  dismissed = $state(false);
  installing = $state(false);
  phase = $state<'idle' | 'download' | 'verify' | 'apply'>('idle');
  downloaded = $state(0);
  total = $state(0);
  error = $state<string | null>(null);

  async check(silent = false): Promise<UpdateInfo | null> {
    if (this.checking) return this.info;
    this.checking = true;
    this.error = null;
    try {
      const info = await api.updaterCheck();
      this.info = info;
      if (info.hasUpdate) this.dismissed = false;
      if (!silent) {
        if (info.error) {
          toastStore.error(`${i18n.t('updates.failed')}: ${info.error}`);
        } else if (info.hasUpdate) {
          toastStore.info(i18n.t('updates.available', { version: info.latestVersion ?? '' }));
          audio.sfx('notify');
        } else {
          toastStore.ok(i18n.t('updates.upToDate'));
        }
      }
      return info;
    } catch (e) {
      const err = toApiError(e);
      this.error = err.message ?? err.code;
      if (!silent) toastStore.fromError(err);
      return null;
    } finally {
      this.checking = false;
    }
  }

  async install(): Promise<void> {
    const info = this.info;
    if (!info?.portableUrl || !info.portableName) {
      toastStore.error(i18n.t('updates.noAssets'));
      return;
    }
    if (this.installing) return;
    this.installing = true;
    this.error = null;
    this.phase = 'download';
    this.downloaded = 0;
    this.total = 0;

    let unlisten: (() => void) | null = null;
    try {
      unlisten = await onUpdaterProgress((p) => {
        this.phase = p.phase;
        this.downloaded = p.downloaded;
        this.total = p.total;
      });
    } catch {
      /* progress is optional */
    }

    try {
      const zipPath = await api.updaterDownload(info.portableUrl, info.portableName);
      this.phase = 'verify';
      await api.updaterInstall(zipPath);
      // The backend relaunches SwiftClean and exits the current process on success.
      toastStore.ok(i18n.t('updates.restarting'));
    } catch (e) {
      const err = toApiError(e);
      this.error = err.message ?? err.code;
      toastStore.fromError(err);
      this.installing = false;
      this.phase = 'idle';
    } finally {
      unlisten?.();
    }
  }
}

export const updaterStore = new UpdaterStore();
