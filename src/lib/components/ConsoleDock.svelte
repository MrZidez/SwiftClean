<script lang="ts">
  import { tick } from 'svelte';
  import { consoleStore } from '../stores/console.svelte';
  import { settingsStore } from '../stores/settings.svelte';
  import { toastStore } from '../stores/toast.svelte';
  import { api, isTauri } from '../api';
  import { i18n, BCP47 } from '../../i18n/i18n.svelte';
  import type { ConsoleEntry } from '../types';
  import Icon from './Icon.svelte';

  let height = $state(settingsStore.value.consoleHeight);
  let autoScroll = $state(true);
  let expanded = $state<Set<number>>(new Set());
  let dragging = $state(false);
  let bodyEl: HTMLDivElement | undefined = $state();
  let startY = 0;
  let startH = 0;

  const LEVEL_ICON: Record<string, string> = {
    info: 'info',
    warn: 'alert',
    error: 'alert',
    cmd: 'terminal',
    success: 'check',
  };

  $effect(() => {
    void consoleStore.entries.length;
    if (autoScroll) {
      void tick().then(() => {
        if (bodyEl) bodyEl.scrollTop = bodyEl.scrollHeight;
      });
    }
  });

  function onScroll() {
    if (!bodyEl) return;
    const nearBottom = bodyEl.scrollHeight - bodyEl.scrollTop - bodyEl.clientHeight < 30;
    if (nearBottom !== autoScroll) autoScroll = nearBottom;
  }

  function toggleDetail(id: number) {
    const next = new Set(expanded);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    expanded = next;
  }

  function formatTime(ts: number): string {
    try {
      return new Date(ts).toLocaleTimeString(BCP47[i18n.locale], { hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit' });
    } catch {
      return new Date(ts).toLocaleTimeString();
    }
  }

  function sourceLabel(e: ConsoleEntry): string {
    return i18n.t(`console.source.${e.source}`);
  }

  function message(e: ConsoleEntry): string {
    return i18n.tr(e.code, e.message || e.code);
  }

  async function copyAll() {
    const text = consoleStore.dump();
    try {
      await navigator.clipboard.writeText(text);
      toastStore.ok(i18n.t('toast.copied'));
    } catch {
      const ta = document.createElement('textarea');
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      try {
        document.execCommand('copy');
        toastStore.ok(i18n.t('toast.copied'));
      } catch {
        toastStore.error(i18n.t('toast.copyFailed'));
      }
      ta.remove();
    }
  }

  function openLogs() {
    const dir = settingsStore.value && (window as unknown as { __scLogDir?: string }).__scLogDir;
    if (dir) void api.openExternal(dir).catch(() => undefined);
  }

  function startDrag(e: PointerEvent) {
    dragging = true;
    startY = e.clientY;
    startH = height;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function onDrag(e: PointerEvent) {
    if (!dragging) return;
    height = Math.min(460, Math.max(130, startH + (startY - e.clientY)));
  }

  function endDrag() {
    if (!dragging) return;
    dragging = false;
    settingsStore.update({ consoleHeight: height });
  }
</script>

<svelte:window onpointermove={onDrag} onpointerup={endDrag} />

<section class="dock" style="height: {height}px" aria-label={i18n.t('console.title')}>
  <div class="resize" role="separator" aria-orientation="horizontal" onpointerdown={startDrag}></div>
  <header class="dock-head">
    <span class="dock-title"><Icon name="terminal" size={15} /> {i18n.t('console.title')}</span>
    <span class="dock-count">{i18n.t('console.lines', { n: consoleStore.entries.length })}</span>
    <span class="grow"></span>
    {#if !autoScroll}
      <button type="button" class="btn sm ghost" onclick={() => { autoScroll = true; if (bodyEl) bodyEl.scrollTop = bodyEl.scrollHeight; }}>
        <Icon name="arrowUp" size={13} /> {i18n.t('console.jumpLatest')}
      </button>
    {/if}
    <button type="button" class="btn sm ghost" onclick={copyAll} title={i18n.t('console.copy')}>
      <Icon name="copy" size={14} /> {i18n.t('console.copy')}
    </button>
    <button type="button" class="btn sm ghost" onclick={() => void api.openExternal('logs').catch(() => undefined)} title={i18n.t('console.openLogs')} hidden={!isTauri}>
      <Icon name="folderOpen" size={14} /> {i18n.t('console.openLogs')}
    </button>
    <button type="button" class="btn sm ghost" onclick={() => consoleStore.clear()} title={i18n.t('console.clear')}>
      <Icon name="trash" size={14} /> {i18n.t('console.clear')}
    </button>
    <button type="button" class="icon-btn sm" onclick={() => settingsStore.update({ consoleOpen: false })} aria-label={i18n.t('console.close')} title={i18n.t('console.close')}>
      <Icon name="chevronDown" size={16} />
    </button>
  </header>

  <div class="dock-body" bind:this={bodyEl} onscroll={onScroll}>
    {#if consoleStore.entries.length === 0}
      <div class="dock-empty">
        <Icon name="terminal" size={18} />
        <span>{i18n.t('console.empty')}</span>
      </div>
    {:else}
      {#each consoleStore.entries as e (e.id)}
        <div class="line level-{e.level}">
          <span class="ts">{formatTime(e.ts)}</span>
          <span class="src src-{e.source}">{sourceLabel(e)}</span>
          <span class="lvl"><Icon name={LEVEL_ICON[e.level] ?? 'info'} size={13} /></span>
          <span class="msg">{message(e)}</span>
          {#if e.detail}
            <button
              type="button"
              class="detail-toggle {expanded.has(e.id) ? 'open' : ''}"
              onclick={() => toggleDetail(e.id)}
              aria-label={i18n.t('console.rawDetail')}
              title={i18n.t('console.rawDetail')}
            >
              <Icon name="chevronRight" size={13} />
            </button>
          {/if}
          {#if e.detail && expanded.has(e.id)}
            <pre class="detail">{e.detail}</pre>
          {/if}
        </div>
      {/each}
    {/if}
  </div>
</section>

<style>
  .dock {
    position: relative;
    flex: none;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: rgba(var(--surface-rgb), var(--dock-a));
    backdrop-filter: blur(var(--glass-blur)) saturate(140%);
    border-top: 1px solid var(--border-strong);
    z-index: 15;
    animation: dock-in 0.2s ease both;
  }
  @keyframes dock-in {
    from {
      opacity: 0;
      transform: translateY(12px);
    }
  }
  .resize {
    position: absolute;
    left: 0;
    right: 0;
    top: -4px;
    height: 8px;
    cursor: ns-resize;
    z-index: 2;
  }
  .resize:hover {
    background: linear-gradient(transparent 3px, rgba(var(--accent-rgb), 0.5) 3px, rgba(var(--accent-rgb), 0.5) 5px, transparent 5px);
  }
  .dock-head {
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 38px;
    padding: 0 10px 0 14px;
    border-bottom: 1px solid var(--border);
  }
  .dock-title {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-dim);
  }
  .dock-title :global(svg) {
    color: var(--accent);
  }
  .dock-count {
    font-size: 11px;
    color: var(--text-mute);
    font-variant-numeric: tabular-nums;
  }
  .dock-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 8px 10px 12px;
    font-family: var(--mono);
    font-size: 11.8px;
    line-height: 1.55;
    user-select: text;
  }
  .dock-empty {
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    color: var(--text-mute);
    font-family: var(--font);
    font-size: 12.5px;
  }
  .line {
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 1.5px 4px;
    border-radius: 6px;
    flex-wrap: wrap;
  }
  .line:hover {
    background: rgba(255, 255, 255, 0.035);
  }
  .ts {
    color: var(--text-mute);
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .src {
    flex: none;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    padding: 1px 5px;
    border-radius: 5px;
    border: 1px solid var(--border);
    color: var(--text-dim);
    font-family: var(--font);
  }
  .src-helper {
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.35);
    background: rgba(var(--accent-rgb), 0.1);
  }
  .lvl {
    flex: none;
    display: inline-flex;
    align-self: center;
    color: var(--info);
  }
  .level-warn .lvl {
    color: var(--warn);
  }
  .level-error .lvl {
    color: var(--danger);
  }
  .level-cmd .lvl {
    color: var(--accent);
  }
  .level-success .lvl {
    color: var(--ok);
  }
  .msg {
    color: var(--text-dim);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .level-error .msg {
    color: #ffb3bf;
  }
  .level-success .msg {
    color: var(--text);
  }
  .level-warn .msg {
    color: #f5d78a;
  }
  :global(html[data-mode='light']) .level-error .msg {
    color: #9f1239;
  }
  :global(html[data-mode='light']) .level-warn .msg {
    color: #7a5300;
  }
  .detail-toggle {
    display: inline-flex;
    align-items: center;
    align-self: center;
    background: none;
    border: 0;
    color: var(--text-mute);
    cursor: pointer;
    padding: 2px;
    border-radius: 4px;
    transition:
      transform 0.15s ease,
      color 0.15s ease;
  }
  .detail-toggle:hover {
    color: var(--text);
  }
  .detail-toggle.open {
    transform: rotate(90deg);
  }
  .detail {
    flex-basis: 100%;
    margin: 2px 0 4px 14px;
    padding: 8px 10px;
    border-left: 2px solid rgba(var(--accent-rgb), 0.4);
    background: rgba(0, 0, 0, 0.22);
    border-radius: 0 8px 8px 0;
    color: var(--text-dim);
    font-family: var(--mono);
    font-size: 11.3px;
    white-space: pre-wrap;
    word-break: break-word;
    max-height: 160px;
    overflow: auto;
  }
  :global(html[data-mode='light']) .detail {
    background: rgba(15, 23, 42, 0.05);
  }
</style>
