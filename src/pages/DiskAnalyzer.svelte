<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import type { UnlistenFn } from '@tauri-apps/api/event';
  import { api, onDiskProgress, priv, toApiError } from '../lib/api';
  import { basename, dirname, formatBytes, formatDate, formatDuration } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { DiskClass, DiskDeleteResult, DiskEntry, DiskInfo, DiskProgress, DiskReport } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  type Tab = 'folders' | 'files' | 'old';

  let path = $state('C:\\');
  let drives = $state<DiskInfo[]>([]);
  let report = $state<DiskReport | null>(null);
  let scanning = $state(false);
  let progress = $state<DiskProgress | null>(null);
  let tab = $state<Tab>('folders');
  let selected = $state<Set<string>>(new Set());
  let confirmOpen = $state(false);
  let deleting = $state(false);
  let delResult = $state<DiskDeleteResult | null>(null);
  let scanId = '';
  let unlisten: UnlistenFn | null = null;

  const OLD_DAYS = 180;
  const OLD_SIZE = 100 * 1024 * 1024;

  onMount(async () => {
    try {
      unlisten = await onDiskProgress((p) => {
        if (p.scanId === scanId) progress = p;
      });
    } catch {
      /* not in Tauri */
    }
    try {
      const ov = await api.systemOverview();
      drives = ov.disks;
      if (drives.length > 0 && !path) path = drives[0].mount;
    } catch {
      /* ignore */
    }
  });

  onDestroy(() => {
    unlisten?.();
  });

  async function runScan(target?: string) {
    if (scanning) return;
    const p = (target ?? path).trim();
    if (!p) {
      toastStore.warn(i18n.t('err.invalid_path'));
      return;
    }
    path = p;
    scanning = true;
    delResult = null;
    selected = new Set();
    progress = null;
    scanId = `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
    audio.sfx('click');
    try {
      const r = await api.diskScan(p, scanId);
      report = r;
      if (r.topFolders.length > 0 || r.topFiles.length > 0) tab = 'folders';
      audio.sfx('success');
    } catch (e) {
      toastStore.fromError(e);
      audio.sfx('error');
    } finally {
      scanning = false;
      progress = null;
    }
  }

  function useDrive(mount: string) {
    path = mount;
    audio.sfx('click');
    void runScan(mount);
  }

  const rows = $derived.by<DiskEntry[]>(() => {
    if (!report) return [];
    if (tab === 'folders') return report.topFolders;
    if (tab === 'files') return report.topFiles;
    return report.oldLarge;
  });

  function clsBadge(c: DiskClass): string {
    return c === 'safe' ? 'ok' : c === 'review' ? 'info' : 'danger';
  }

  function toggleRow(e: DiskEntry) {
    if (e.cls !== 'safe') return;
    const next = new Set(selected);
    if (next.has(e.path)) next.delete(e.path);
    else next.add(e.path);
    selected = next;
    audio.sfx('toggle');
  }

  function selectAllSafe() {
    if (!report) return;
    const all = new Map<string, DiskEntry>();
    for (const e of [...report.topFolders, ...report.topFiles, ...report.oldLarge]) if (e.cls === 'safe') all.set(e.path, e);
    selected = new Set(all.keys());
    audio.sfx('click');
  }

  function clearSel() {
    selected = new Set();
    audio.sfx('click');
  }

  const selectedSize = $derived.by(() => {
    if (!report) return 0;
    const seen = new Set<string>();
    let s = 0;
    for (const e of [...report.topFolders, ...report.topFiles, ...report.oldLarge]) {
      if (e.cls === 'safe' && selected.has(e.path) && !seen.has(e.path)) {
        seen.add(e.path);
        s += e.sizeBytes;
      }
    }
    return s;
  });

  async function reveal(p: string) {
    try {
      await api.revealPath(p);
    } catch (e) {
      toastStore.fromError(e);
    }
  }

  function askDelete() {
    if (selected.size === 0) return;
    if (!helperStore.active) {
      toastStore.warn(i18n.t('err.no_helper'));
      return;
    }
    confirmOpen = true;
    audio.sfx('click');
  }

  async function doDelete() {
    if (deleting) return;
    deleting = true;
    confirmOpen = false;
    try {
      const res = await helperStore.run(() => priv.diskDeleteSafe([...selected]));
      delResult = res;
      toastStore.ok(i18n.t('toast.diskDeleted', { size: formatBytes(res.freedBytes) }));
      audio.sfx(res.failed.length > 0 ? 'notify' : 'success');
      await runScan(report?.root ?? path);
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      deleting = false;
    }
  }

  function tabCount(t: Tab): number {
    if (!report) return 0;
    return t === 'folders' ? report.topFolders.length : t === 'files' ? report.topFiles.length : report.oldLarge.length;
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="disk" size={24} />{i18n.t('disk.title')}</h1>
      <p class="page-sub">{i18n.t('disk.sub')}</p>
    </div>
  </div>

  <section class="card scan-card">
    <label class="field-label" for="disk-path">{i18n.t('disk.pathLabel')}</label>
    <div class="scan-row">
      <div class="path-input">
        <Icon name="folder" size={16} />
        <input
          id="disk-path"
          class="input mono"
          type="text"
          bind:value={path}
          placeholder={i18n.t('disk.pathPlaceholder')}
          spellcheck="false"
          autocomplete="off"
          onkeydown={(e) => { if (e.key === 'Enter') void runScan(); }}
          disabled={scanning}
        />
      </div>
      <button type="button" class="btn primary" onclick={() => void runScan()} disabled={scanning}>
        {#if scanning}<span class="spinner"></span>{:else}<Icon name="search" size={15} />{/if}
        {scanning ? i18n.t('disk.scanning') : i18n.t('disk.scan')}
      </button>
    </div>
    {#if drives.length > 0}
      <div class="drives">
        {#each drives as d (d.mount)}
          <button type="button" class="drive-chip {path.toLowerCase() === d.mount.toLowerCase() ? 'active' : ''}" onclick={() => useDrive(d.mount)} disabled={scanning}>
            <strong>{d.mount}</strong>
            <span>{formatBytes(d.freeBytes)} / {formatBytes(d.totalBytes)}</span>
          </button>
        {/each}
      </div>
    {/if}
  </section>

  {#if scanning}
    <section class="card scan-progress">
      <div class="row gap">
        <span class="spinner lg"></span>
        <div class="grow">
          <strong>{i18n.t('disk.scanning')}</strong>
          <div class="muted" style="font-size: 12.5px">
            {progress ? `${i18n.t('disk.scanningFiles', { n: progress.files })} · ${formatBytes(progress.bytes)}` : i18n.t('common.loading')}
          </div>
        </div>
        <span class="mono ellipsis current-path" title={progress?.current ?? ''}>{progress?.current ?? ''}</span>
      </div>
      <div class="progress-bar" style="margin-top: 12px"><span class="indeterminate"></span></div>
    </section>
  {/if}

  {#if delResult && (delResult.removed.length > 0 || delResult.failed.length > 0)}
    <div class="notice {delResult.failed.length === 0 ? 'info' : 'warn'}">
      <Icon name={delResult.failed.length > 0 ? 'alert' : 'check'} size={16} />
      <div>
        <strong>{formatBytes(delResult.freedBytes)}</strong> · {i18n.t('common.files', { n: delResult.deletedFiles })}
        {#if delResult.failed.length > 0}
          <div class="mono" style="margin-top: 4px; font-size: 11.5px">{delResult.failed.slice(0, 4).join(' · ')}</div>
        {/if}
      </div>
    </div>
  {/if}

  {#if report}
    <div class="rep-stats">
      <div class="card rep-stat">
        <span class="rs-icon"><Icon name="folderOpen" size={17} /></span>
        <div>
          <div class="rs-label">{i18n.t('disk.total')}</div>
          <div class="rs-value">{formatBytes(report.totalBytes)}</div>
        </div>
      </div>
      <div class="card rep-stat">
        <span class="rs-icon"><Icon name="file" size={17} /></span>
        <div>
          <div class="rs-label">{i18n.t('disk.files')}</div>
          <div class="rs-value">{report.totalFiles.toLocaleString(i18n.locale)}</div>
        </div>
      </div>
      <div class="card rep-stat">
        <span class="rs-icon"><Icon name="clock" size={17} /></span>
        <div>
          <div class="rs-label">{i18n.t('disk.duration')}</div>
          <div class="rs-value">{formatDuration(report.durationMs)}</div>
        </div>
      </div>
      <div class="card rep-stat grow-stat">
        <span class="rs-icon"><Icon name="folder" size={17} /></span>
        <div class="grow" style="min-width: 0">
          <div class="rs-label">{i18n.t('disk.root')}</div>
          <div class="rs-value mono ellipsis" title={report.root}>{report.root}</div>
        </div>
      </div>
    </div>

    <section class="card flush">
      <div class="table-toolbar">
        <div class="tabs">
          {#each ['folders', 'files', 'old'] as t (t)}
            <button type="button" class="tab {tab === t ? 'active' : ''}" onclick={() => { tab = t as Tab; audio.sfx('click'); }}>
              {i18n.t(`disk.tabs.${t}`)}
              <span class="tab-count">{tabCount(t as Tab)}</span>
            </button>
          {/each}
        </div>
        <div class="grow"></div>
        <button type="button" class="btn sm" onclick={selectAllSafe} disabled={selected.size > 0 && selected.size === 0} title={i18n.t('disk.class.safeTip')}>
          <Icon name="check" size={13} />{i18n.t('disk.selectSafe')}
        </button>
        {#if selected.size > 0}
          <button type="button" class="btn sm ghost" onclick={clearSel}>{i18n.t('disk.clearSel')}</button>
          <button type="button" class="btn sm danger" onclick={askDelete} disabled={deleting}>
            {#if deleting}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="trash" size={13} />{/if}
            {i18n.t('disk.deleteSelected', { n: selected.size })}
          </button>
        {/if}
      </div>

      {#if report.truncated}
        <div class="inner-note"><Icon name="info" size={14} /><span>{i18n.t('disk.truncated')}</span></div>
      {/if}
      {#if tab === 'old'}
        <div class="inner-note"><Icon name="clock" size={14} /><span>{i18n.t('disk.oldDesc', { size: formatBytes(OLD_SIZE), days: OLD_DAYS })}</span></div>
      {/if}

      {#if rows.length === 0}
        <EmptyState icon="search" title={i18n.t('common.none')} desc={tab === 'old' ? i18n.t('disk.oldDesc', { size: formatBytes(OLD_SIZE), days: OLD_DAYS }) : i18n.t('disk.empty')} />
      {:else}
        <div class="table-wrap">
          <table class="table entries">
            <thead>
              <tr>
                <th style="width: 40px"></th>
                <th>{i18n.t('disk.col.name')}</th>
                <th style="width: 110px">{i18n.t('disk.col.size')}</th>
                <th style="width: 90px">{i18n.t('disk.col.files')}</th>
                <th style="width: 150px">{i18n.t('disk.col.modified')}</th>
                <th style="width: 110px">{i18n.t('disk.col.class')}</th>
                <th>{i18n.t('disk.col.hint')}</th>
                <th style="width: 46px"></th>
              </tr>
            </thead>
            <tbody>
              {#each rows as e (e.path)}
                {const isSel = $derived(selected.has(e.path))}
                {const isSafe = $derived(e.cls === 'safe')}
                <tr class="{isSel ? 'selected' : ''} {isSafe ? 'safe-row' : ''}">
                  <td>
                    {#if isSafe}
                      <button type="button" class="check sm {isSel ? 'on' : ''}" role="checkbox" aria-checked={isSel} aria-label={e.name} onclick={() => toggleRow(e)}>
                        {#if isSel}<Icon name="check" size={12} stroke={2.6} />{/if}
                      </button>
                    {:else}
                      <span class="lock" title={i18n.t(`disk.class.${e.cls}Tip`)}><Icon name={e.cls === 'protected' ? 'lock' : 'eye'} size={14} /></span>
                    {/if}
                  </td>
                  <td class="name-cell">
                    <div class="row gap-sm">
                      <span class="entry-icon"><Icon name={e.isDir ? 'folder' : 'file'} size={15} /></span>
                      <div class="grow" style="min-width: 0">
                        <div class="entry-name ellipsis" title={e.name}>{e.name || basename(e.path)}</div>
                        <div class="entry-path mono ellipsis" title={e.path}>{dirname(e.path)}</div>
                      </div>
                    </div>
                  </td>
                  <td class="num"><strong>{formatBytes(e.sizeBytes)}</strong></td>
                  <td class="num muted">{e.files.toLocaleString(i18n.locale)}</td>
                  <td class="muted nowrap">{formatDate(e.modified, i18n.locale)}</td>
                  <td><span class="badge {clsBadge(e.cls)}" title={i18n.t(`disk.class.${e.cls}Tip`)}>{i18n.t(`disk.class.${e.cls}`)}</span></td>
                  <td class="hint-cell muted">{i18n.t(e.hintKey)}</td>
                  <td>
                    <button type="button" class="icon-btn sm" onclick={() => void reveal(e.path)} title={i18n.t('disk.reveal')} aria-label={i18n.t('disk.reveal')}>
                      <Icon name="external" size={15} />
                    </button>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>

    {#if !helperStore.active && selected.size > 0}
      <AdminPrompt textKey="helper.adminRequired" button={false} />
    {/if}

    <div class="notice info"><Icon name="shieldCheck" size={16} /><span>{i18n.t('disk.note')}</span></div>
  {:else if !scanning}
    <section class="card">
      <EmptyState icon="disk" title={i18n.t('disk.empty')} desc={i18n.t('disk.emptyDesc')} />
    </section>
    <div class="notice info"><Icon name="shieldCheck" size={16} /><span>{i18n.t('disk.note')}</span></div>
  {/if}

  <Modal
    open={confirmOpen}
    title={i18n.t('disk.deleteTitle')}
    icon="trash"
    tone="danger"
    onClose={() => (confirmOpen = false)}
  >
    <p>{i18n.t('disk.deleteBody', { n: selected.size, size: formatBytes(selectedSize) })}</p>
    <div class="confirm-list">
      {#each [...selected].slice(0, 8) as p (p)}
        <div class="mono ellipsis">{p}</div>
      {/each}
      {#if selected.size > 8}
        <div class="mute">+{selected.size - 8}</div>
      {/if}
    </div>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmOpen = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={() => void doDelete()}>
        <Icon name="trash" size={15} />{i18n.t('disk.deleteConfirm')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .scan-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .scan-row {
    display: flex;
    gap: 10px;
  }
  .path-input {
    position: relative;
    flex: 1;
    min-width: 0;
  }
  .path-input :global(svg) {
    position: absolute;
    left: 11px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--text-mute);
    pointer-events: none;
  }
  .path-input .input {
    padding-left: 34px;
    height: 38px;
  }
  .drives {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .drive-chip {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 30px;
    padding: 0 11px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.45);
    color: var(--text-dim);
    font-size: 12px;
    cursor: pointer;
    transition: border-color 0.14s ease, background 0.14s ease, color 0.14s ease;
  }
  .drive-chip strong {
    color: var(--text);
  }
  .drive-chip:hover:not(:disabled) {
    border-color: rgba(var(--accent-rgb), 0.5);
  }
  .drive-chip.active {
    border-color: rgba(var(--accent-rgb), 0.55);
    background: rgba(var(--accent-rgb), 0.12);
    color: var(--text);
  }

  .scan-progress .current-path {
    max-width: 42%;
    color: var(--text-mute);
    font-size: 11.5px;
    text-align: right;
  }
  .progress-bar .indeterminate {
    width: 38%;
    animation: indet 1.2s ease-in-out infinite;
  }
  @keyframes indet {
    0% { transform: translateX(-110%); }
    100% { transform: translateX(275%); }
  }

  .rep-stats {
    display: grid;
    grid-template-columns: repeat(3, minmax(150px, 1fr)) minmax(220px, 2fr);
    gap: 12px;
  }
  @media (max-width: 1040px) {
    .rep-stats {
      grid-template-columns: repeat(2, 1fr);
    }
  }
  .rep-stat {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 13px 14px;
    min-width: 0;
  }
  .rs-icon {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.12);
    border: 1px solid rgba(var(--accent-rgb), 0.2);
  }
  .rs-label {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .rs-value {
    font-family: var(--font-display);
    font-size: 17px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }

  .table-toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 11px 14px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .tab-count {
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 999px;
    background: rgba(140, 150, 180, 0.2);
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
  }
  .tab.active .tab-count {
    background: rgba(var(--accent-rgb), 0.24);
    color: var(--accent);
  }
  .inner-note {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 8px 14px;
    font-size: 12px;
    color: var(--text-dim);
    border-bottom: 1px solid var(--border);
    background: rgba(var(--accent-rgb), 0.05);
  }
  .entries td {
    padding: 9px 10px;
  }
  .entries tbody tr.selected {
    background: rgba(var(--accent-rgb), 0.08);
  }
  .check.sm {
    width: 20px;
    height: 20px;
    border-radius: 6px;
  }
  .lock {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    color: var(--text-mute);
  }
  .name-cell {
    max-width: 340px;
  }
  .entry-icon {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--text-dim);
    background: rgba(var(--surface-strong-rgb), 0.6);
    border: 1px solid var(--border);
  }
  .safe-row .entry-icon {
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.1);
    border-color: rgba(var(--accent-rgb), 0.2);
  }
  .entry-name {
    font-weight: 600;
    font-size: 13px;
  }
  .entry-path {
    font-size: 11px;
    color: var(--text-mute);
  }
  .num {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .hint-cell {
    font-size: 12px;
    min-width: 170px;
  }
  .confirm-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
    font-size: 11.5px;
    max-height: 170px;
    overflow-y: auto;
  }
</style>
