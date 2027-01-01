<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import type { UnlistenFn } from '@tauri-apps/api/event';
  import Icon from './Icon.svelte';
  import { isTauri } from '../api';
  import { i18n } from '../../i18n/i18n.svelte';
  import { helperStore } from '../stores/helper.svelte';
  import { updaterStore } from '../stores/updater.svelte';
  import { audio } from '../stores/audio.svelte';
  import type { AppInfo } from '../types';
  import logoUrl from '../../../assets/branding/logo.svg';

  let {
    appInfo,
    consoleOpen,
    onToggleConsole,
    onOpenUpdates,
  }: {
    appInfo: AppInfo | null;
    consoleOpen: boolean;
    onToggleConsole: () => void;
    onOpenUpdates: () => void;
  } = $props();

  let maximized = $state(false);
  const win = isTauri ? getCurrentWindow() : null;

  $effect(() => {
    if (!win) return;
    let un: UnlistenFn | null = null;
    let disposed = false;
    void win
      .onResized(async () => {
        if (win) maximized = await win.isMaximized();
      })
      .then((fn) => {
        if (disposed) fn();
        else un = fn;
      });
    void win.isMaximized().then((v) => (maximized = v));
    return () => {
      disposed = true;
      un?.();
    };
  });

  function minimize() {
    void win?.minimize();
  }
  function toggleMax() {
    void win?.toggleMaximize();
  }
  function close() {
    void win?.close();
  }

  function adminClick() {
    audio.sfx('click');
    if (helperStore.starting) return;
    if (helperStore.active) void helperStore.stop();
    else void helperStore.start();
  }

  const adminTitle = $derived(
    helperStore.active
      ? i18n.t('titlebar.adminOnTip')
      : helperStore.starting
        ? i18n.t('titlebar.adminStarting')
        : i18n.t('titlebar.adminOffTip'),
  );
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="tb-left" data-tauri-drag-region>
    <img class="tb-logo" src={logoUrl} alt="" draggable="false" data-tauri-drag-region />
    <span class="tb-name" data-tauri-drag-region>SwiftClean</span>
    <span class="tb-ver">v{appInfo?.version ?? '0.1.0'}</span>
  </div>

  <div class="tb-drag grow" data-tauri-drag-region></div>

  <div class="tb-right">
    {#if updaterStore.info?.hasUpdate && !updaterStore.dismissed}
      <button type="button" class="pill update" onclick={onOpenUpdates} title={i18n.t('titlebar.updateTip')}>
        <Icon name="download" size={14} />
        <span>{i18n.t('titlebar.updateAvailable')}</span>
        <span class="ver">{updaterStore.info.latestVersion}</span>
      </button>
    {/if}

    <button
      type="button"
      class="pill admin"
      class:on={helperStore.active}
      class:busy={helperStore.starting}
      onclick={adminClick}
      title={adminTitle}
      aria-label={adminTitle}
    >
      {#if helperStore.starting}
        <span class="spinner tiny"></span>
      {:else}
        <Icon name={helperStore.active ? 'shieldCheck' : 'shield'} size={15} />
      {/if}
      <span class="pill-label">
        {helperStore.starting
          ? i18n.t('titlebar.adminStarting')
          : helperStore.active
            ? i18n.t('titlebar.adminOn')
            : i18n.t('titlebar.adminOff')}
      </span>
    </button>

    <button
      type="button"
      class="icon-btn tb-console"
      class:active={consoleOpen}
      onclick={onToggleConsole}
      title={i18n.t('titlebar.consoleTip')}
      aria-label={i18n.t('titlebar.consoleTip')}
      aria-pressed={consoleOpen}
    >
      <Icon name="terminal" size={17} />
    </button>

    <div class="tb-sep"></div>

    <button type="button" class="win-btn" onclick={minimize} title={i18n.t('titlebar.minimize')} aria-label={i18n.t('titlebar.minimize')}>
      <Icon name="minimize" size={15} />
    </button>
    <button
      type="button"
      class="win-btn"
      onclick={toggleMax}
      title={maximized ? i18n.t('titlebar.restore') : i18n.t('titlebar.maximize')}
      aria-label={maximized ? i18n.t('titlebar.restore') : i18n.t('titlebar.maximize')}
    >
      <Icon name={maximized ? 'restoreWin' : 'maximize'} size={13} />
    </button>
    <button type="button" class="win-btn close" onclick={close} title={i18n.t('titlebar.close')} aria-label={i18n.t('titlebar.close')}>
      <Icon name="x" size={15} />
    </button>
  </div>
</header>

<style>
  .titlebar {
    height: var(--topbar-h);
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 0 0 14px;
    background: rgba(var(--surface-rgb), var(--topbar-a));
    backdrop-filter: blur(var(--glass-blur)) saturate(140%);
    border-bottom: 1px solid var(--border);
    position: relative;
    z-index: 20;
  }
  .tb-left {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: none;
  }
  .tb-logo {
    width: 26px;
    height: 26px;
    border-radius: 8px;
    pointer-events: none;
  }
  .tb-name {
    font-family: var(--font-display);
    font-size: 14px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }
  .tb-ver {
    font-size: 10.5px;
    font-weight: 650;
    color: var(--text-mute);
    padding: 2px 6px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.5);
    font-variant-numeric: tabular-nums;
  }
  .tb-drag {
    height: 100%;
    min-width: 20px;
  }
  .tb-right {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    flex: none;
  }
  .pill {
    height: 28px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.5);
    color: var(--text-dim);
    font-size: 11.5px;
    font-weight: 650;
    cursor: pointer;
    white-space: nowrap;
    transition:
      border-color 0.15s ease,
      background 0.15s ease,
      color 0.15s ease;
  }
  .pill:hover {
    color: var(--text);
    border-color: var(--border-strong);
  }
  .pill.admin.on {
    color: var(--ok);
    border-color: rgba(var(--ok-rgb), 0.4);
    background: rgba(var(--ok-rgb), 0.12);
  }
  .pill.admin.busy {
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.4);
  }
  .pill.update {
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.4);
    background: rgba(var(--accent-rgb), 0.12);
  }
  .pill.update .ver {
    opacity: 0.75;
    font-variant-numeric: tabular-nums;
  }
  .spinner.tiny {
    width: 12px;
    height: 12px;
    border-width: 2px;
  }
  .tb-console.active {
    background: rgba(var(--accent-rgb), 0.16);
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.3);
  }
  .tb-sep {
    width: 1px;
    height: 18px;
    background: var(--border-strong);
    margin: 0 4px;
  }
  .win-btn {
    width: 42px;
    height: 34px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-dim);
    cursor: pointer;
    transition:
      background 0.12s ease,
      color 0.12s ease;
  }
  .win-btn:hover {
    background: rgba(255, 255, 255, 0.09);
    color: var(--text);
  }
  .win-btn.close:hover {
    background: #e81123;
    color: #fff;
  }
  @media (max-width: 1080px) {
    .pill-label {
      display: none;
    }
    .pill.admin {
      padding: 0 8px;
    }
  }
</style>
