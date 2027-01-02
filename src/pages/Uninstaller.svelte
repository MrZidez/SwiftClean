<script lang="ts">
  import { onMount } from 'svelte';
  import { api, priv } from '../lib/api';
  import { formatBytes, formatDateShort } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { InstalledApp, LeftoverCandidate } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  let apps = $state<InstalledApp[]>([]);
  let loading = $state(true);
  let search = $state('');
  let hideSystem = $state(true);
  let selectedId = $state<string | null>(null);
  let uninstalling = $state(false);
  let runNote = $state<string | null>(null);
  let leftoverLoading = $state(false);
  let leftovers = $state<LeftoverCandidate[] | null>(null);
  let leftoverSel = $state<Set<string>>(new Set());
  let leftoverFor = $state<string | null>(null);
  let confirmUninstall = $state<InstalledApp | null>(null);
  let confirmLeftover = $state(false);
  let deletingLeftovers = $state(false);

  async function loadApps() {
    loading = true;
    try {
      apps = await api.uninstallList();
      if (selectedId && !apps.some((a) => a.id === selectedId)) selectedId = null;
    } catch (e) {
      toastStore.fromError(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void loadApps();
  });

  const filtered = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return apps
      .filter((a) => (!hideSystem || !a.systemComponent))
      .filter((a) => !q || a.name.toLowerCase().includes(q) || a.publisher.toLowerCase().includes(q) || a.version.toLowerCase().includes(q))
      .slice()
      .sort((a, b) => a.name.localeCompare(b.name));
  });

  const selected = $derived(apps.find((a) => a.id === selectedId) ?? null);
  const shownLeftovers = $derived(leftovers && leftoverFor === selectedId ? leftovers : null);

  function pick(a: InstalledApp) {
    selectedId = a.id;
    runNote = null;
    leftovers = null;
    leftoverSel = new Set();
    leftoverFor = null;
    audio.sfx('click');
  }

  function askUninstall(a: InstalledApp) {
    if (!helperStore.active) {
      toastStore.warn(i18n.t('err.no_helper'));
      return;
    }
    confirmUninstall = a;
    audio.sfx('click');
  }

  async function runUninstall() {
    const app = confirmUninstall;
    if (!app || uninstalling) return;
    confirmUninstall = null;
    uninstalling = true;
    runNote = i18n.t('uninstall.running');
    leftovers = null;
    try {
      const res = await helperStore.run(() => priv.uninstallRun(app.id));
      if (res.timedOut) {
        runNote = i18n.t('uninstall.timedOut', { min: 15 });
        toastStore.warn(runNote);
      } else if (res.exitCode != null) {
        runNote = i18n.t('uninstall.done', { code: res.exitCode });
        toastStore.ok(i18n.t('uninstall.finished'));
      } else if (res.launched) {
        runNote = i18n.t('uninstall.finished');
      }
      audio.sfx(res.exitCode === 0 || res.exitCode == null ? 'success' : 'notify');
      await loadApps();
    } catch (e) {
      helperStore.handleError(e);
      runNote = null;
      audio.sfx('error');
    } finally {
      uninstalling = false;
    }
  }

  async function findLeftovers() {
    const app = selected;
    if (!app || leftoverLoading) return;
    if (!helperStore.active) {
      toastStore.warn(i18n.t('err.no_helper'));
      return;
    }
    leftoverLoading = true;
    leftovers = null;
    leftoverFor = app.id;
    try {
      const res = await helperStore.run(() => priv.uninstallLeftovers(app.id));
      leftovers = res.candidates ?? [];
      leftoverSel = new Set(leftovers.map((c) => c.path));
      if (leftovers.length > 0) audio.sfx('notify');
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      leftoverLoading = false;
    }
  }

  function toggleLeftover(p: string) {
    const next = new Set(leftoverSel);
    if (next.has(p)) next.delete(p);
    else next.add(p);
    leftoverSel = next;
    audio.sfx('toggle');
  }

  const leftoverBytes = $derived((shownLeftovers ?? []).filter((c) => leftoverSel.has(c.path)).reduce((s, c) => s + c.sizeBytes, 0));

  async function deleteLeftovers() {
    const app = selected;
    if (!app || deletingLeftovers) return;
    confirmLeftover = false;
    deletingLeftovers = true;
    try {
      const res = await helperStore.run(() => priv.uninstallDeleteLeftovers(app.id, [...leftoverSel]));
      toastStore.ok(i18n.t('toast.leftoversDeleted', { size: formatBytes(res.freedBytes) }));
      audio.sfx('success');
      leftovers = (leftovers ?? []).filter((c) => !leftoverSel.has(c.path));
      leftoverSel = new Set();
      if (leftovers.length === 0) leftoverSel = new Set();
      await loadApps();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      deletingLeftovers = false;
    }
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="trash" size={24} />{i18n.t('uninstall.title')}</h1>
      <p class="page-sub">{i18n.t('uninstall.sub')}</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void loadApps(); }} disabled={loading}>
        {#if loading}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {i18n.t('common.refresh')}
      </button>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt textKey="uninstall.needHelper" />
  {/if}

  <div class="layout">
    <section class="card flush">
      <div class="toolbar">
        <div class="search-box grow">
          <Icon name="search" size={15} />
          <input class="input" type="text" bind:value={search} placeholder={i18n.t('uninstall.search')} />
        </div>
        <label class="sys-toggle" title={i18n.t('uninstall.systemComponent')}>
          <input type="checkbox" bind:checked={hideSystem} />
          <span>{i18n.t('uninstall.hideSystem')}</span>
        </label>
        <span class="badge">{i18n.t('uninstall.count', { n: filtered.length })}</span>
      </div>

      {#if loading && apps.length === 0}
        <div class="empty"><span class="spinner lg"></span><p>{i18n.t('common.loading')}</p></div>
      {:else if apps.length === 0}
        <EmptyState icon="box" title={i18n.t('uninstall.empty')} desc={i18n.t('uninstall.emptyDesc')} />
      {:else if filtered.length === 0}
        <EmptyState icon="search" title={i18n.t('uninstall.noMatch')} />
      {:else}
        <div class="table-wrap list-wrap">
          <table class="table app-table">
            <thead>
              <tr>
                <th>{i18n.t('uninstall.col.name')}</th>
                <th style="width: 100px">{i18n.t('uninstall.col.version')}</th>
                <th style="width: 100px">{i18n.t('uninstall.col.size')}</th>
              </tr>
            </thead>
            <tbody>
              {#each filtered as a (a.id)}
                <tr class="{a.id === selectedId ? 'selected' : ''}" onclick={() => pick(a)} tabindex="0" onkeydown={(e) => { if (e.key === 'Enter') pick(a); }}>
                  <td>
                    <div class="app-name ellipsis" title={a.name}>{a.name}</div>
                    <div class="app-pub ellipsis muted">{a.publisher || '—'}{a.systemComponent ? ` · ${i18n.t('uninstall.systemComponent')}` : ''}</div>
                  </td>
                  <td class="mono muted">{a.version || '—'}</td>
                  <td class="muted nowrap">{a.sizeBytes != null ? formatBytes(a.sizeBytes) : i18n.t('uninstall.sizeUnknown')}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>

    <aside class="detail-col">
      {#if selected}
        <section class="card detail-card">
          <div class="det-head">
            <span class="det-icon"><Icon name="box" size={20} /></span>
            <div class="grow" style="min-width: 0">
              <h2 class="det-name">{selected.name}</h2>
              <div class="muted" style="font-size: 12.5px">{selected.publisher || '—'}</div>
            </div>
          </div>
          <dl class="kv det-kv">
            <dt>{i18n.t('uninstall.col.version')}</dt>
            <dd>{selected.version || '—'}</dd>
            <dt>{i18n.t('uninstall.col.date')}</dt>
            <dd>{selected.installDate ? formatDateShort(selected.installDate, i18n.locale) : '—'}</dd>
            <dt>{i18n.t('uninstall.col.size')}</dt>
            <dd>{selected.sizeBytes != null ? formatBytes(selected.sizeBytes) : i18n.t('uninstall.sizeUnknown')}</dd>
            <dt>{i18n.t('disk.root')}</dt>
            <dd class="mono" style="font-size: 11px">{selected.installLocation || '—'}</dd>
            <dt>{i18n.t('startup.cmdLabel')}</dt>
            <dd class="mono" style="font-size: 11px">{selected.uninstallString || '—'}</dd>
          </dl>
          <div class="row gap-sm wrap" style="margin-top: 12px">
            <button type="button" class="btn danger" onclick={() => askUninstall(selected)} disabled={uninstalling || !selected.uninstallString}>
              {#if uninstalling}<span class="spinner"></span>{:else}<Icon name="trash" size={14} />{/if}
              {i18n.t('uninstall.uninstall')}
            </button>
            <button type="button" class="btn" onclick={() => void findLeftovers()} disabled={leftoverLoading || uninstalling}>
              {#if leftoverLoading}<span class="spinner"></span>{:else}<Icon name="search" size={14} />{/if}
              {i18n.t('uninstall.leftovers')}
            </button>
          </div>
          {#if runNote}
            <div class="notice info" style="margin-top: 11px">
              {#if uninstalling}<span class="spinner" style="width: 14px; height: 14px"></span>{:else}<Icon name="info" size={15} />{/if}
              <span>{runNote}</span>
            </div>
          {/if}
        </section>

        <section class="card">
          <div class="card-head">
            <div>
              <h2 class="section-title"><Icon name="folderOpen" size={17} />{i18n.t('uninstall.leftoverTitle')}</h2>
              <p class="section-sub">{i18n.t('uninstall.leftoverDesc', { name: selected.name })}</p>
            </div>
          </div>

          {#if leftoverLoading}
            <div class="empty" style="padding: 22px"><span class="spinner lg"></span><p>{i18n.t('uninstall.leftoverScan')}</p></div>
          {:else if shownLeftovers === null}
            <div class="empty" style="padding: 20px 12px">
              <div class="empty-icon" style="width: 42px; height: 42px; border-radius: 13px"><Icon name="folder" size={20} /></div>
              <p>{i18n.t('uninstall.leftoverDesc', { name: selected.name })}</p>
            </div>
          {:else if shownLeftovers.length === 0}
            <div class="empty" style="padding: 22px 12px">
              <div class="empty-icon" style="width: 42px; height: 42px; border-radius: 13px"><Icon name="check" size={20} /></div>
              <strong>{i18n.t('uninstall.leftoverNone')}</strong>
              <p>{i18n.t('uninstall.leftoverNoneDesc', { name: selected.name })}</p>
            </div>
          {:else}
            <div class="leftovers">
              {#each shownLeftovers as c (c.path)}
                {const on = $derived(leftoverSel.has(c.path))}
                <div class="lo-row {on ? 'on' : ''}">
                  <button type="button" class="check sm {on ? 'on' : ''}" role="checkbox" aria-checked={on} aria-label={c.path} onclick={() => toggleLeftover(c.path)}>
                    {#if on}<Icon name="check" size={12} stroke={2.6} />{/if}
                  </button>
                  <div class="grow" style="min-width: 0">
                    <div class="mono ellipsis" style="font-size: 11.5px" title={c.path}>{c.path}</div>
                    <div class="muted" style="font-size: 11.5px">{i18n.t(c.reason)} · {i18n.t('common.files', { n: c.files })}</div>
                  </div>
                  <span class="nowrap" style="font-size: 12px; font-weight: 600">{formatBytes(c.sizeBytes)}</span>
                </div>
              {/each}
            </div>
            <div class="row gap-sm wrap" style="margin-top: 11px">
              <button type="button" class="btn danger sm" onclick={() => { confirmLeftover = true; audio.sfx('click'); }} disabled={leftoverSel.size === 0 || deletingLeftovers}>
                {#if deletingLeftovers}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="trash" size={13} />{/if}
                {i18n.t('uninstall.leftoverDelete', { n: leftoverSel.size })}
              </button>
              <span class="muted" style="font-size: 12px">{formatBytes(leftoverBytes)}</span>
            </div>
          {/if}
        </section>
      {:else}
        <section class="card">
          <EmptyState icon="box" title={i18n.t('uninstall.selectHint')} desc={i18n.t('uninstall.uwpNote')} />
        </section>
      {/if}
    </aside>
  </div>

  <Modal
    open={confirmUninstall !== null}
    title={confirmUninstall ? i18n.t('uninstall.confirmTitle', { name: confirmUninstall.name }) : ''}
    icon="trash"
    tone="danger"
    onClose={() => (confirmUninstall = null)}
  >
    {#if confirmUninstall}
      <p>{i18n.t('uninstall.confirmBody', { cmd: confirmUninstall.uninstallString })}</p>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmUninstall = null)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={() => void runUninstall()}>
        <Icon name="trash" size={15} />{i18n.t('uninstall.confirmBtn')}
      </button>
    {/snippet}
  </Modal>

  <Modal open={confirmLeftover} title={i18n.t('uninstall.leftoverDeleteTitle')} icon="trash" tone="danger" onClose={() => (confirmLeftover = false)}>
    <p>{i18n.t('uninstall.leftoverDeleteBody', { n: leftoverSel.size, size: formatBytes(leftoverBytes) })}</p>
    <div class="confirm-list">
      {#each [...leftoverSel].slice(0, 8) as p (p)}
        <div class="mono ellipsis">{p}</div>
      {/each}
    </div>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmLeftover = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={() => void deleteLeftovers()}>
        <Icon name="trash" size={15} />{i18n.t('common.delete')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .layout {
    display: grid;
    grid-template-columns: minmax(0, 1.45fr) minmax(320px, 1fr);
    gap: 14px;
    align-items: start;
  }
  @media (max-width: 1060px) {
    .layout {
      grid-template-columns: 1fr;
    }
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .search-box {
    position: relative;
    min-width: 200px;
  }
  .search-box :global(svg) {
    position: absolute;
    left: 10px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--text-mute);
    pointer-events: none;
  }
  .search-box .input {
    padding-left: 32px;
    height: 34px;
  }
  .sys-toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-dim);
    cursor: pointer;
    white-space: nowrap;
  }
  .sys-toggle input {
    accent-color: var(--accent);
  }
  .list-wrap {
    max-height: calc(100vh - 300px);
    min-height: 260px;
    overflow-y: auto;
  }
  .app-table tbody tr {
    cursor: pointer;
  }
  .app-table tbody tr.selected {
    background: rgba(var(--accent-rgb), 0.1);
    box-shadow: inset 3px 0 0 var(--accent);
  }
  .app-table td {
    padding: 8px 12px;
  }
  .app-name {
    font-weight: 600;
    font-size: 13px;
    max-width: 380px;
  }
  .app-pub {
    font-size: 11.5px;
    max-width: 380px;
  }
  .detail-col {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  .det-icon {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.13);
    border: 1px solid rgba(var(--accent-rgb), 0.24);
  }
  .det-head {
    display: flex;
    gap: 11px;
    align-items: center;
    margin-bottom: 12px;
  }
  .det-name {
    margin: 0;
    font-family: var(--font-display);
    font-size: 17px;
    font-weight: 650;
    letter-spacing: -0.01em;
    overflow-wrap: anywhere;
  }
  .det-kv {
    grid-template-columns: 100px 1fr;
    gap: 5px 12px;
    font-size: 12.3px;
  }
  .leftovers {
    display: flex;
    flex-direction: column;
    gap: 5px;
    max-height: 250px;
    overflow-y: auto;
  }
  .lo-row {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 9px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.3);
  }
  .lo-row.on {
    border-color: rgba(var(--accent-rgb), 0.35);
  }
  .confirm-list {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
    font-size: 11.5px;
    max-height: 170px;
    overflow-y: auto;
  }
</style>
