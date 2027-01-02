<script lang="ts">
  import { onMount } from 'svelte';
  import { api, priv } from '../lib/api';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { StartupItem, StartupKind, StartupScan } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Toggle from '../lib/components/Toggle.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  type Filter = 'all' | StartupKind;
  const FILTERS: Filter[] = ['all', 'run', 'startupFolder', 'service', 'task'];
  const KIND_ICON: Record<StartupKind, string> = { run: 'window', startupFolder: 'folder', service: 'settings', task: 'clock' };

  let scan = $state<StartupScan | null>(null);
  let loading = $state(false);
  let filter = $state<Filter>('all');
  let search = $state('');
  let busyId = $state<string | null>(null);
  let delayTarget = $state<StartupItem | null>(null);
  let delaySeconds = $state(30);

  async function load() {
    loading = true;
    try {
      scan = await api.startupScan();
    } catch (e) {
      toastStore.fromError(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  const counts = $derived.by(() => {
    const c: Record<string, number> = { all: scan?.items.length ?? 0, run: 0, startupFolder: 0, service: 0, task: 0 };
    for (const it of scan?.items ?? []) c[it.kind] = (c[it.kind] ?? 0) + 1;
    return c;
  });

  const items = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return (scan?.items ?? [])
      .filter((it) => filter === 'all' || it.kind === filter)
      .filter((it) => !q || it.name.toLowerCase().includes(q) || it.command.toLowerCase().includes(q) || it.location.toLowerCase().includes(q) || (it.publisher ?? '').toLowerCase().includes(q))
      .slice()
      .sort((a, b) => (a.enabled === b.enabled ? 0 : a.enabled ? -1 : 1));
  });

  async function toggleItem(it: StartupItem, next: boolean) {
    if (busyId || !helperStore.active) {
      if (!helperStore.active) toastStore.warn(i18n.t('err.no_helper'));
      return;
    }
    busyId = it.id;
    try {
      await helperStore.run(() => priv.startupSetEnabled(it.id, next));
      toastStore.ok(i18n.t('toast.startupChanged'));
      audio.sfx('success');
      await load();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      busyId = null;
    }
  }

  function openDelay(it: StartupItem) {
    delayTarget = it;
    delaySeconds = it.delaySeconds ?? 30;
    audio.sfx('click');
  }

  function clampDelay() {
    const n = Math.round(Number(delaySeconds));
    delaySeconds = Number.isFinite(n) ? Math.min(600, Math.max(5, n)) : 30;
  }

  async function setDelay() {
    const it = delayTarget;
    if (!it || busyId) return;
    clampDelay();
    if (!helperStore.active) {
      toastStore.warn(i18n.t('err.no_helper'));
      return;
    }
    const seconds = delaySeconds;
    delayTarget = null;
    busyId = it.id;
    try {
      await helperStore.run(() => priv.startupDelay(it.id, seconds));
      toastStore.ok(i18n.t('toast.startupDelaySet', { seconds }));
      audio.sfx('success');
      await load();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      busyId = null;
    }
  }

  async function undelay(it: StartupItem) {
    if (busyId || !helperStore.active) return;
    busyId = it.id;
    try {
      await helperStore.run(() => priv.startupUndelay(it.id));
      toastStore.ok(i18n.t('toast.startupUndelayed'));
      audio.sfx('success');
      await load();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      busyId = null;
    }
  }

  function impactClass(impact: string): string {
    return impact === 'high' ? 'danger' : impact === 'medium' ? 'warn' : 'ok';
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="rocket" size={24} />{i18n.t('startup.title')}</h1>
      <p class="page-sub">{i18n.t('startup.sub')}</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void load(); }} disabled={loading}>
        {#if loading}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {i18n.t('startup.scan')}
      </button>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt textKey="startup.needHelper" />
  {/if}

  <section class="card flush">
    <div class="toolbar">
      <div class="tabs">
        {#each FILTERS as f (f)}
          <button type="button" class="tab {filter === f ? 'active' : ''}" onclick={() => { filter = f; audio.sfx('click'); }}>
            {i18n.t(`startup.filter.${f}`)}
            <span class="tab-count">{counts[f] ?? 0}</span>
          </button>
        {/each}
      </div>
      <div class="grow"></div>
      <div class="search-box">
        <Icon name="search" size={15} />
        <input class="input" type="text" bind:value={search} placeholder={i18n.t('startup.search')} />
      </div>
    </div>

    {#if loading && !scan}
      <div class="empty"><span class="spinner lg"></span><p>{i18n.t('startup.scanning')}</p></div>
    {:else if items.length === 0}
      <EmptyState icon="rocket" title={i18n.t('startup.empty')} desc={i18n.t('startup.emptyDesc')} />
    {:else}
      <div class="table-wrap">
        <table class="table">
          <thead>
            <tr>
              <th style="width: 54px">{i18n.t('startup.col.state')}</th>
              <th>{i18n.t('startup.col.name')}</th>
              <th style="width: 140px">{i18n.t('startup.col.kind')}</th>
              <th style="width: 92px">{i18n.t('startup.col.impact')}</th>
              <th style="width: 190px"></th>
            </tr>
          </thead>
          <tbody>
            {#each items as it (it.id)}
              <tr class="{!it.enabled ? 'off' : ''} {busyId === it.id ? 'busy' : ''}">
                <td>
                  <Toggle checked={it.enabled} disabled={busyId !== null || !helperStore.active} label={i18n.t('startup.toggleTitle')} onChange={(next) => toggleItem(it, next)} />
                </td>
                <td>
                  <div class="row gap-sm wrap">
                    <span class="it-name">{it.name || '—'}</span>
                    {#if it.missingTarget}<span class="badge danger" title={it.command}>{i18n.t('startup.missing')}</span>{/if}
                    {#if it.delayed}<span class="badge info"><Icon name="clock" size={11} />{i18n.t('startup.delayed', { s: it.delaySeconds ?? 0 })}</span>{/if}
                    {#if !it.enabled}<span class="badge">{i18n.t('common.disabled')}</span>{/if}
                  </div>
                  <div class="mono muted it-cmd ellipsis" title={it.command}>{it.command || '—'}</div>
                  <div class="it-loc ellipsis muted" title={it.location}>{it.location}{it.publisher ? ` · ${it.publisher}` : ''}</div>
                </td>
                <td>
                  <span class="kind-badge"><Icon name={KIND_ICON[it.kind]} size={13} />{i18n.t(`startup.kind.${it.kind}`)}</span>
                </td>
                <td>
                  <span class="badge {impactClass(it.impact)}">{i18n.t(`startup.impact.${it.impact}`)}</span>
                </td>
                <td>
                  <div class="row gap-sm" style="justify-content: flex-end">
                    {#if it.kind === 'run' || it.kind === 'startupFolder'}
                      {#if it.delayed}
                        <button type="button" class="btn sm" onclick={() => void undelay(it)} disabled={busyId !== null || !helperStore.active}>
                          <Icon name="x" size={13} />{i18n.t('startup.undelay')}
                        </button>
                      {:else}
                        <button type="button" class="btn sm" onclick={() => openDelay(it)} disabled={busyId !== null || !helperStore.active || !it.enabled}>
                          <Icon name="clock" size={13} />{i18n.t('startup.delay')}
                        </button>
                      {/if}
                    {/if}
                  </div>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>

  <div class="notice info"><Icon name="info" size={16} /><span>{i18n.t('startup.hint')}</span></div>

  <Modal
    open={delayTarget !== null}
    title={delayTarget ? i18n.t('startup.delayTitle', { name: delayTarget.name || delayTarget.command }) : ''}
    subtitle={i18n.t('startup.delayDesc')}
    icon="clock"
    size="sm"
    onClose={() => (delayTarget = null)}
  >
    <div>
      <label class="field-label" for="delay-sec">{i18n.t('startup.delaySeconds')}</label>
      <input id="delay-sec" class="input" type="number" min="5" max="600" step="5" bind:value={delaySeconds} onblur={clampDelay} onkeydown={(e) => { if (e.key === 'Enter') void setDelay(); }} />
    </div>
    {#if delayTarget}
      <div class="notice"><Icon name="terminal" size={15} /><span class="mono" style="font-size: 11.5px">{delayTarget.command}</span></div>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (delayTarget = null)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void setDelay()}>
        <Icon name="clock" size={15} />{i18n.t('startup.delayApply')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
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
  .search-box {
    position: relative;
    width: min(260px, 100%);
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
  tr.off .it-name,
  tr.off .it-cmd {
    opacity: 0.62;
  }
  tr.busy {
    opacity: 0.75;
  }
  .it-name {
    font-weight: 650;
    font-size: 13.5px;
    overflow-wrap: anywhere;
  }
  .it-cmd {
    font-size: 11.5px;
    max-width: 560px;
    margin-top: 1px;
  }
  .it-loc {
    font-size: 11.5px;
    max-width: 560px;
  }
  .kind-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-dim);
    white-space: nowrap;
  }
  .table td {
    vertical-align: middle;
  }
</style>
