<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { api, isTauri } from './lib/api';
  import { formatBytes } from './lib/format';
  import { i18n } from './i18n/i18n.svelte';
  import { settingsStore } from './lib/stores/settings.svelte';
  import { consoleStore } from './lib/stores/console.svelte';
  import { helperStore } from './lib/stores/helper.svelte';
  import { updaterStore } from './lib/stores/updater.svelte';
  import { audio } from './lib/stores/audio.svelte';
  import type { PageId } from './lib/nav';
  import type { AppInfo } from './lib/types';

  import TitleBar from './lib/components/TitleBar.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import ConsoleDock from './lib/components/ConsoleDock.svelte';
  import Toasts from './lib/components/Toasts.svelte';
  import Icon from './lib/components/Icon.svelte';
  import Modal from './lib/components/Modal.svelte';
  import logoUrl from '../assets/branding/logo.svg';

  import Dashboard from './pages/Dashboard.svelte';
  import Cleaner from './pages/Cleaner.svelte';
  import DiskAnalyzer from './pages/DiskAnalyzer.svelte';
  import RestorePoints from './pages/RestorePoints.svelte';
  import Presets from './pages/Presets.svelte';
  import Power from './pages/Power.svelte';
  import Debloater from './pages/Debloater.svelte';
  import Uninstaller from './pages/Uninstaller.svelte';
  import Startup from './pages/Startup.svelte';
  import License from './pages/License.svelte';
  import Settings from './pages/Settings.svelte';

  let page = $state<PageId>('dashboard');
  let appInfo = $state<AppInfo | null>(null);
  let updateOpen = $state(false);
  let ready = $state(false);
  let updateTimer: number | undefined;

  onDestroy(() => {
    if (updateTimer !== undefined) window.clearTimeout(updateTimer);
  });

  function navigate(p: PageId) {
    if (page === p) return;
    page = p;
    document.querySelector('.content')?.scrollTo({ top: 0 });
  }

  function toggleConsole() {
    audio.sfx('click');
    settingsStore.update({ consoleOpen: !settingsStore.value.consoleOpen });
  }

  function openUpdates() {
    updateOpen = true;
    audio.sfx('click');
  }

  async function startHelper() {
    audio.sfx('click');
    await helperStore.start();
  }

  onMount(() => {
    void (async () => {
      await settingsStore.load();
      audio.init(settingsStore.value);
      ready = true;

      void consoleStore.init();
      helperStore.refresh();

      try {
        appInfo = await api.appInfo();
        (window as unknown as { __scLogDir?: string }).__scLogDir = appInfo.logDir;
      } catch {
        /* ignore */
      }

      if (settingsStore.value.musicAutoplay) {
        void audio.play();
      }

      if (isTauri) {
        consoleStore.ui('info', 'log.app.started', i18n.t('app.name'));
      }

      if (settingsStore.value.autoCheckUpdates) {
        updateTimer = window.setTimeout(() => {
          void updaterStore.check(true).then((info) => {
            if (info?.hasUpdate) {
              audio.sfx('notify');
              consoleStore.ui('success', 'log.update.available', info.latestVersion ?? '');
            }
          });
        }, 1800);
      }
    })();
  });

  $effect(() => {
    document.documentElement.dataset.reducedMotion = settingsStore.value.reducedMotion ? '1' : '0';
  });

  // Global keyboard shortcuts: Ctrl+` toggles the console, F1 opens Settings.
  function onKey(e: KeyboardEvent) {
    if (e.ctrlKey && (e.key === '`' || e.code === 'Backquote')) {
      e.preventDefault();
      toggleConsole();
    }
  }

</script>

<svelte:window onkeydown={onKey} />

{#if !ready}
  <div class="boot">
    <img src={logoUrl} alt="SwiftClean" draggable="false" />
    <div class="boot-name">SwiftClean</div>
    <span class="spinner lg"></span>
  </div>
{:else}
  <div class="app">
    <div class="bg-layer" aria-hidden="true"></div>

    <div class="app-frame">
      <TitleBar {appInfo} consoleOpen={settingsStore.value.consoleOpen} onToggleConsole={toggleConsole} onOpenUpdates={openUpdates} />

      <div class="app-body">
        <Sidebar {page} onNavigate={navigate} />

        <main class="content" id="main-content">
          {#if page === 'dashboard'}
            <Dashboard onNavigate={navigate} onOpenUpdates={openUpdates} onStartHelper={startHelper} />
          {:else if page === 'cleaner'}
            <Cleaner />
          {:else if page === 'disk'}
            <DiskAnalyzer />
          {:else if page === 'restore'}
            <RestorePoints />
          {:else if page === 'presets'}
            <Presets />
          {:else if page === 'power'}
            <Power />
          {:else if page === 'debloater'}
            <Debloater />
          {:else if page === 'uninstaller'}
            <Uninstaller />
          {:else if page === 'startup'}
            <Startup />
          {:else if page === 'license'}
            <License />
          {:else if page === 'settings'}
            <Settings {appInfo} onOpenUpdates={openUpdates} />
          {/if}
        </main>
      </div>

      {#if settingsStore.value.consoleOpen}
        <ConsoleDock />
      {/if}
    </div>
  </div>

  <Toasts />

  <!-- ============================================================ Update dialog -->
  <Modal
    open={updateOpen}
    title={updaterStore.info?.hasUpdate
      ? i18n.t('updates.installTitle', { version: updaterStore.info.latestVersion ?? '' })
      : i18n.t('updates.title')}
    subtitle={i18n.t('updates.current') + ': ' + (appInfo?.version ?? updaterStore.info?.currentVersion ?? '—')}
    icon="download"
    size="md"
    closable={!updaterStore.installing}
    onClose={() => (updateOpen = false)}
  >
    {#if updaterStore.installing}
      <div class="upd-progress">
        <div class="row between">
          <strong>
            {#if updaterStore.phase === 'download'}
              {i18n.t('updates.downloading', { done: formatBytes(updaterStore.downloaded), total: formatBytes(updaterStore.total) })}
            {:else if updaterStore.phase === 'verify'}
              {i18n.t('updates.verifying')}
            {:else}
              {i18n.t('updates.applying')}
            {/if}
          </strong>
          <span class="muted">{updaterStore.total > 0 ? Math.min(100, Math.round((updaterStore.downloaded / updaterStore.total) * 100)) : 0}%</span>
        </div>
        <div class="progress-bar"><span style="width: {updaterStore.total > 0 ? Math.min(100, (updaterStore.downloaded / updaterStore.total) * 100) : 8}%"></span></div>
        <p class="muted" style="font-size: 12.5px; margin: 0">{i18n.t('updates.installBody')}</p>
      </div>
    {:else if updaterStore.info?.hasUpdate}
      <div class="upd-meta">
        <div class="upd-meta-item">
          <span>{i18n.t('updates.latest')}</span>
          <strong class="accent-text">v{updaterStore.info.latestVersion}</strong>
        </div>
        {#if updaterStore.info.publishedAt}
          <div class="upd-meta-item">
            <span>{i18n.t('updates.published')}</span>
            <strong>{new Date(updaterStore.info.publishedAt).toLocaleDateString(i18n.locale, { dateStyle: 'medium' })}</strong>
          </div>
        {/if}
        <div class="upd-meta-item">
          <span>{i18n.t('updates.current')}</span>
          <strong>v{updaterStore.info.currentVersion}</strong>
        </div>
      </div>
      {#if updaterStore.info.notes}
        <div>
          <div class="field-label">{i18n.t('updates.notes')}</div>
          <pre class="code-block">{updaterStore.info.notes}</pre>
        </div>
      {/if}
      {#if !updaterStore.info.portableUrl}
        <div class="notice warn"><Icon name="alert" size={15} /><span>{i18n.t('updates.noAssets')}</span></div>
      {:else}
        <p style="margin: 0">{i18n.t('updates.installBody')}</p>
        <div class="notice info"><Icon name="shieldCheck" size={15} /><span>{i18n.t('updates.installNote')}</span></div>
      {/if}
      {#if updaterStore.error}
        <div class="notice danger"><Icon name="alert" size={15} /><span>{updaterStore.error}</span></div>
      {/if}
    {:else}
      <div class="upd-check">
        {#if updaterStore.checking}
          <span class="spinner lg"></span>
          <strong>{i18n.t('updates.checking')}</strong>
        {:else if updaterStore.info?.error}
          <span class="upd-icon err"><Icon name="alert" size={24} /></span>
          <strong>{i18n.t('updates.failed')}</strong>
          <p class="muted">{updaterStore.info.error}</p>
        {:else if updaterStore.info}
          <span class="upd-icon ok"><Icon name="check" size={24} /></span>
          <strong>{i18n.t('updates.upToDate')}</strong>
          <p class="muted">SwiftClean {updaterStore.info.currentVersion}</p>
        {:else}
          <span class="upd-icon"><Icon name="download" size={24} /></span>
          <p class="muted">{i18n.t('settings.updatesDesc')}</p>
        {/if}
      </div>
    {/if}
    {#snippet footer()}
      {#if updaterStore.installing}
        <span class="muted upd-foot-note">{i18n.t('updates.applying')}</span>
      {:else if updaterStore.info?.hasUpdate}
        {#if updaterStore.info.releaseUrl}
          <button type="button" class="btn ghost" onclick={() => void api.openExternal(updaterStore.info?.releaseUrl ?? '').catch(() => undefined)}>
            <Icon name="external" size={14} />{i18n.t('updates.viewRelease')}
          </button>
        {/if}
        <span class="grow"></span>
        <button type="button" class="btn" onclick={() => { updaterStore.dismissed = true; updateOpen = false; }}>{i18n.t('updates.dismiss')}</button>
        <button type="button" class="btn primary" onclick={() => void updaterStore.install()} disabled={!updaterStore.info?.portableUrl}>
          <Icon name="download" size={15} />{i18n.t('updates.install')}
        </button>
      {:else}
        <button type="button" class="btn ghost" onclick={() => (updateOpen = false)}>{i18n.t('common.close')}</button>
        <span class="grow"></span>
        <button type="button" class="btn primary" onclick={() => void updaterStore.check(false)} disabled={updaterStore.checking}>
          {#if updaterStore.checking}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
          {i18n.t('updates.checkNow')}
        </button>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  .boot {
    height: 100vh;
    width: 100vw;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    background: radial-gradient(900px 600px at 50% 30%, #121a36, #060810 70%);
    color: #eef2ff;
  }
  .boot img {
    width: 78px;
    height: 78px;
    border-radius: 22px;
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.5);
  }
  .boot-name {
    font-family: var(--font-display);
    font-size: 20px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }

  .upd-foot-note {
    font-size: 12.5px;
    margin-right: auto;
    align-self: center;
  }

  .upd-meta {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
    gap: 8px;
  }
  .upd-meta-item {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 9px 11px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
  }
  .upd-meta-item span {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .upd-meta-item strong {
    font-size: 14px;
    font-weight: 650;
  }
  .upd-progress {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .upd-check {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 16px 8px 10px;
    text-align: center;
  }
  .upd-check p {
    margin: 0;
    max-width: 420px;
    font-size: 13px;
  }
  .upd-icon {
    width: 52px;
    height: 52px;
    border-radius: 16px;
    display: grid;
    place-items: center;
    background: rgba(var(--accent-rgb), 0.13);
    color: var(--accent);
    border: 1px solid rgba(var(--accent-rgb), 0.26);
  }
  .upd-icon.ok {
    background: rgba(var(--ok-rgb), 0.13);
    color: var(--ok);
    border-color: rgba(var(--ok-rgb), 0.28);
  }
  .upd-icon.err {
    background: rgba(var(--danger-rgb), 0.13);
    color: var(--danger);
    border-color: rgba(var(--danger-rgb), 0.3);
  }
</style>
