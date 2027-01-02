<script lang="ts">
  import { onMount } from 'svelte';
  import { priv } from '../lib/api';
  import { formatDate } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { TelemetryStatus, UwpApp, UwpRemoveResult } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  type Tab = 'apps' | 'telemetry';

  let tab = $state<Tab>('apps');
  let apps = $state<UwpApp[]>([]);
  let appsLoaded = $state(false);
  let loadingApps = $state(false);
  let removing = $state(false);
  let filter = $state('');
  let selected = $state<Set<string>>(new Set());
  let confirmRemove = $state(false);
  let removeResults = $state<UwpRemoveResult[] | null>(null);

  let telemetry = $state<TelemetryStatus | null>(null);
  let telemetryBusy = $state(false);
  let confirmTelemetry = $state<'apply' | 'restore' | null>(null);

  let lastHelper = helperStore.active;

  async function loadApps() {
    if (!helperStore.active) return;
    loadingApps = true;
    try {
      const res = await helperStore.run(() => priv.debloatList());
      apps = res.apps ?? [];
      appsLoaded = true;
      selected = new Set();
    } catch (e) {
      helperStore.handleError(e);
    } finally {
      loadingApps = false;
    }
  }

  async function loadTelemetry() {
    if (!helperStore.active) return;
    const res = await helperStore.runPrivileged(() => priv.telemetryStatus());
    if (res) telemetry = res;
  }

  async function loadAll() {
    await loadApps();
    await loadTelemetry();
  }

  onMount(() => {
    void loadAll();
  });

  $effect(() => {
    const active = helperStore.active;
    if (active !== lastHelper) {
      lastHelper = active;
      if (!helperStore.starting) void loadAll();
    }
  });

  const CLS_ORDER: Record<string, number> = { recommended: 0, optional: 1, protected: 2 };

  const filtered = $derived.by(() => {
    const q = filter.trim().toLowerCase();
    return apps
      .filter((a) => !q || a.name.toLowerCase().includes(q) || a.publisher.toLowerCase().includes(q) || a.fullName.toLowerCase().includes(q))
      .slice()
      .sort((a, b) => (CLS_ORDER[a.cls] ?? 9) - (CLS_ORDER[b.cls] ?? 9) || a.name.localeCompare(b.name));
  });

  const selectableCount = $derived(apps.filter((a) => a.cls !== 'protected').length);
  const counts = $derived({
    recommended: apps.filter((a) => a.cls === 'recommended').length,
    optional: apps.filter((a) => a.cls === 'optional').length,
    protected: apps.filter((a) => a.cls === 'protected').length,
  });

  function toggle(app: UwpApp) {
    if (app.cls === 'protected') return;
    const next = new Set(selected);
    if (next.has(app.name)) next.delete(app.name);
    else next.add(app.name);
    selected = next;
    audio.sfx('toggle');
  }

  function selectClass(cls: 'recommended' | 'optional') {
    const next = new Set(selected);
    for (const a of apps) if (a.cls === cls) next.add(a.name);
    if (cls === 'recommended') for (const a of apps) if (a.cls === 'optional') next.delete(a.name);
    selected = next;
    audio.sfx('click');
  }

  function clearSel() {
    selected = new Set();
    audio.sfx('click');
  }

  async function removeSelected() {
    if (removing) return;
    confirmRemove = false;
    removing = true;
    removeResults = null;
    try {
      const res = await helperStore.run(() => priv.debloatRemove([...selected]));
      removeResults = res.results ?? [];
      const ok = removeResults.filter((r) => r.ok).length;
      const failed = removeResults.length - ok;
      if (failed === 0) {
        toastStore.ok(i18n.t('debloat.results', { ok, failed }));
        audio.sfx('success');
      } else {
        toastStore.warn(i18n.t('debloat.results', { ok, failed }));
        audio.sfx('notify');
      }
      await loadApps();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      removing = false;
    }
  }

  async function applyTelemetry(disable: boolean) {
    if (telemetryBusy) return;
    confirmTelemetry = null;
    telemetryBusy = true;
    try {
      await helperStore.run(() => priv.telemetryApply(disable));
      toastStore.ok(i18n.t(disable ? 'toast.telemetryApplied' : 'toast.telemetryRestored'));
      audio.sfx('success');
      await loadTelemetry();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      telemetryBusy = false;
    }
  }

  const telemetrySummary = $derived.by(() => {
    if (!telemetry) return { key: 'debloat.telemetryDefault', cls: '', applied: 0 };
    const applied = telemetry.tweaks.filter((t) => t.state === 'applied').length;
    const def = telemetry.tweaks.filter((t) => t.state === 'default').length;
    if (telemetry.tweaks.length === 0) return { key: 'debloat.telemetryDefault', cls: '', applied: 0 };
    if (applied === telemetry.tweaks.length) return { key: 'debloat.telemetryDisabled', cls: 'ok', applied };
    if (def === telemetry.tweaks.length) return { key: 'debloat.telemetryDefault', cls: '', applied };
    return { key: 'debloat.telemetryCustom', cls: 'warn', applied };
  });

  const STATE_BADGE: Record<string, string> = { applied: 'ok', default: '', custom: 'warn', unknown: 'danger' };

  function clsBadge(c: string): string {
    return c === 'recommended' ? 'warn' : c === 'optional' ? 'info' : 'danger';
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="box" size={24} />{i18n.t('debloat.title')}</h1>
      <p class="page-sub">{i18n.t('debloat.sub')}</p>
    </div>
    <div class="head-actions">
      <div class="tabs">
        <button type="button" class="tab {tab === 'apps' ? 'active' : ''}" onclick={() => { tab = 'apps'; audio.sfx('click'); }}>
          <Icon name="box" size={15} />{i18n.t('debloat.tab.apps')}
        </button>
        <button type="button" class="tab {tab === 'telemetry' ? 'active' : ''}" onclick={() => { tab = 'telemetry'; audio.sfx('click'); }}>
          <Icon name="eye" size={15} />{i18n.t('debloat.tab.telemetry')}
        </button>
      </div>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt />
  {/if}

  {#if tab === 'apps'}
    <section class="card flush">
      <div class="toolbar">
        <div class="search-box">
          <Icon name="search" size={15} />
          <input class="input" type="text" bind:value={filter} placeholder={i18n.t('debloat.filter')} disabled={!appsLoaded} />
        </div>
        <div class="grow"></div>
        {#if appsLoaded}
          <div class="class-chips">
            <button type="button" class="class-chip" onclick={() => selectClass('recommended')} title={i18n.t('debloat.cls.recommendedTip')}>
              <span class="dot rec"></span>{i18n.t('debloat.cls.recommended')} <strong>{counts.recommended}</strong>
            </button>
            <button type="button" class="class-chip" onclick={() => selectClass('optional')} title={i18n.t('debloat.cls.optionalTip')}>
              <span class="dot opt"></span>{i18n.t('debloat.cls.optional')} <strong>{counts.optional}</strong>
            </button>
            <span class="class-chip static" title={i18n.t('debloat.cls.protectedTip')}>
              <span class="dot prot"></span>{i18n.t('debloat.cls.protected')} <strong>{counts.protected}</strong>
            </span>
          </div>
        {/if}
        {#if selected.size > 0}
          <button type="button" class="btn sm ghost" onclick={clearSel}>{i18n.t('disk.clearSel')}</button>
        {/if}
        <button type="button" class="btn sm danger" onclick={() => { confirmRemove = true; audio.sfx('click'); }} disabled={selected.size === 0 || removing}>
          {#if removing}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="trash" size={13} />{/if}
          {i18n.t('debloat.removeSelected', { n: selected.size })}
        </button>
        <button type="button" class="btn sm" onclick={() => { audio.sfx('click'); void loadApps(); }} disabled={loadingApps || !helperStore.active}>
          {#if loadingApps}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="refresh" size={13} />{/if}
          {i18n.t('debloat.scan')}
        </button>
      </div>

      {#if removeResults && removeResults.length > 0}
        <div class="inner-results">
          <div class="row between">
            <strong>{i18n.t('debloat.results', { ok: removeResults.filter((r) => r.ok).length, failed: removeResults.filter((r) => !r.ok).length })}</strong>
            <button type="button" class="icon-btn sm" onclick={() => (removeResults = null)} aria-label={i18n.t('common.close')}><Icon name="x" size={14} /></button>
          </div>
          {#each removeResults.filter((r) => !r.ok) as r (r.name)}
            <div class="fail-line"><Icon name="alert" size={13} /><span class="mono">{r.name}</span><span class="muted">{r.detail ?? ''}</span></div>
          {/each}
        </div>
      {/if}

      {#if loadingApps && !appsLoaded}
        <div class="empty"><span class="spinner lg"></span><p>{i18n.t('debloat.scanning')}</p></div>
      {:else if !appsLoaded}
        <EmptyState icon="box" title={i18n.t('debloat.empty')} desc={i18n.t('debloat.emptyDesc')}>
          {#if helperStore.active}
            <button type="button" class="btn primary" style="margin-top: 8px" onclick={() => void loadApps()}>{i18n.t('debloat.scan')}</button>
          {/if}
        </EmptyState>
      {:else if filtered.length === 0}
        <EmptyState icon="search" title={i18n.t('debloat.noMatch')} />
      {:else}
        <div class="table-wrap">
          <table class="table">
            <thead>
              <tr>
                <th style="width: 40px"></th>
                <th>{i18n.t('debloat.col.name')}</th>
                <th>{i18n.t('debloat.col.publisher')}</th>
                <th style="width: 105px">{i18n.t('common.version')}</th>
                <th style="width: 130px">{i18n.t('debloat.col.class')}</th>
              </tr>
            </thead>
            <tbody>
              {#each filtered as app (`${app.name}|${app.fullName}`)}
                {const isSel = $derived(selected.has(app.name))}
                {const prot = $derived(app.cls === 'protected')}
                <tr class="{isSel ? 'selected' : ''} {prot ? 'protected-row' : ''}">
                  <td>
                    {#if prot}
                      <span class="lock" title={i18n.t('debloat.cls.protectedTip')}><Icon name="lock" size={14} /></span>
                    {:else}
                      <button type="button" class="check sm {isSel ? 'on' : ''}" role="checkbox" aria-checked={isSel} aria-label={app.name} onclick={() => toggle(app)}>
                        {#if isSel}<Icon name="check" size={12} stroke={2.6} />{/if}
                      </button>
                    {/if}
                  </td>
                  <td>
                    <div class="app-name">{app.name}</div>
                    <div class="mono muted ellipsis app-full" title={app.fullName}>{app.fullName}</div>
                  </td>
                  <td class="muted">{app.publisher || '—'}</td>
                  <td class="mono muted">{app.version || '—'}</td>
                  <td><span class="badge {clsBadge(app.cls)}" title={i18n.t(`debloat.cls.${app.cls}Tip`)}>{i18n.t(`debloat.cls.${app.cls}`)}</span></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
    <p class="mute small-note">{i18n.t('debloat.appsDesc')} {i18n.t('common.total')}: {selectableCount} / {apps.length}</p>
  {:else}
    <section class="card telemetry-head">
      <div class="row gap">
        <span class="tm-icon {telemetrySummary.cls === 'ok' ? 'on' : ''}"><Icon name={telemetrySummary.cls === 'ok' ? 'shieldCheck' : 'eye'} size={22} /></span>
        <div class="grow">
          <h2 class="section-title">{i18n.t('debloat.tab.telemetry')}</h2>
          <p class="section-sub" style="max-width: 760px">{i18n.t('debloat.telemetryDesc')}</p>
          <div class="row gap-sm wrap" style="margin-top: 8px">
            <span class="badge {telemetrySummary.cls}">{i18n.t(telemetrySummary.key)}</span>
            {#if telemetry?.hasBackup && telemetry.backupAt}
              <span class="badge info"><Icon name="restore" size={11} />{i18n.t('debloat.telemetryAppliedAt', { date: formatDate(telemetry.backupAt, i18n.locale) })}</span>
            {:else}
              <span class="badge">{i18n.t('debloat.telemetryNoBackup')}</span>
            {/if}
          </div>
        </div>
        <div class="row gap-sm wrap">
          <button type="button" class="btn" onclick={() => { confirmTelemetry = 'restore'; audio.sfx('click'); }} disabled={!helperStore.active || telemetryBusy || !telemetry}>
            {#if telemetryBusy}<span class="spinner"></span>{:else}<Icon name="restore" size={14} />{/if}
            {i18n.t('debloat.telemetryRestore')}
          </button>
          <button type="button" class="btn primary" onclick={() => { confirmTelemetry = 'apply'; audio.sfx('click'); }} disabled={!helperStore.active || telemetryBusy || !telemetry}>
            {#if telemetryBusy}<span class="spinner"></span>{:else}<Icon name="shieldCheck" size={15} />{/if}
            {i18n.t('debloat.telemetryApply')}
          </button>
        </div>
      </div>
    </section>

    {#if telemetry}
      <div class="tg-list">
        {#each telemetry.tweaks as t (t.id)}
          <div class="card tg-item">
            <div class="tg-main">
              <div class="row gap-sm wrap">
                <strong class="tg-title">{i18n.t(t.titleKey)}</strong>
                <span class="badge {STATE_BADGE[t.state] ?? ''}">{i18n.t(`debloat.state.${t.state}`)}</span>
              </div>
              <p class="tg-desc">{i18n.t(t.descKey)}</p>
            </div>
            <div class="tg-val">
              <div class="tg-val-lbl">{i18n.t('debloat.current', { value: '' }).replace(/[:\s]+$/, '')}</div>
              {#if t.current}
                <div class="mono tg-val-v ellipsis" title={t.current}>{t.current}</div>
              {:else}
                <div class="muted tg-val-v">{i18n.t('debloat.currentMissing')}</div>
              {/if}
            </div>
          </div>
        {/each}
      </div>
      <div class="notice info"><Icon name="info" size={16} /><span>{i18n.t('debloat.telemetryNoBackup')}</span></div>
    {:else if helperStore.active}
      <section class="card"><div class="empty"><span class="spinner lg"></span><p>{i18n.t('common.loading')}</p></div></section>
    {/if}
  {/if}

  <Modal open={confirmRemove} title={i18n.t('debloat.removeTitle', { n: selected.size })} icon="trash" tone="danger" onClose={() => (confirmRemove = false)}>
    <p>{i18n.t('debloat.removeBody')}</p>
    <div class="confirm-list">
      {#each [...selected].slice(0, 12) as n (n)}
        <div class="ellipsis">{n}</div>
      {/each}
      {#if selected.size > 12}<div class="mute">+{selected.size - 12}</div>{/if}
    </div>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmRemove = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={() => void removeSelected()}>
        <Icon name="trash" size={15} />{i18n.t('debloat.removeConfirm')}
      </button>
    {/snippet}
  </Modal>

  <Modal
    open={confirmTelemetry !== null}
    title={confirmTelemetry === 'apply' ? i18n.t('debloat.telemetryApplyTitle') : i18n.t('debloat.telemetryRestore')}
    subtitle={confirmTelemetry === 'apply' ? i18n.t('debloat.tab.telemetry') : ''}
    icon={confirmTelemetry === 'apply' ? 'shieldCheck' : 'restore'}
    tone={confirmTelemetry === 'apply' ? 'accent' : 'warn'}
    onClose={() => (confirmTelemetry = null)}
  >
    <p>{i18n.t(confirmTelemetry === 'apply' ? 'debloat.telemetryApplyBody' : 'debloat.telemetryRestoreBody')}</p>
    {#if confirmTelemetry === 'apply' && telemetry}
      <ul class="modal-list">
        {#each telemetry.tweaks as t (t.id)}
          <li><Icon name="check" size={13} /><span>{i18n.t(t.titleKey)}</span></li>
        {/each}
      </ul>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmTelemetry = null)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void applyTelemetry(confirmTelemetry === 'apply')}>
        <Icon name={confirmTelemetry === 'apply' ? 'shieldCheck' : 'restore'} size={15} />
        {i18n.t(confirmTelemetry === 'apply' ? 'debloat.telemetryApply' : 'debloat.telemetryRestore')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .search-box {
    position: relative;
    width: min(300px, 100%);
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
  .class-chips {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .class-chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.4);
    color: var(--text-dim);
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
    transition: border-color 0.14s ease, color 0.14s ease;
  }
  .class-chip:hover:not(.static) {
    border-color: rgba(var(--accent-rgb), 0.5);
    color: var(--text);
  }
  .class-chip.static {
    cursor: default;
  }
  .class-chip strong {
    color: var(--text);
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex: none;
  }
  .dot.rec { background: var(--warn); }
  .dot.opt { background: var(--info); }
  .dot.prot { background: var(--danger); }
  .inner-results {
    padding: 10px 14px;
    border-bottom: 1px solid var(--border);
    background: rgba(var(--warn-rgb), 0.06);
    display: flex;
    flex-direction: column;
    gap: 5px;
    font-size: 12.5px;
  }
  .fail-line {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--warn);
    flex-wrap: wrap;
  }
  .app-name {
    font-weight: 600;
    font-size: 13px;
    overflow-wrap: anywhere;
  }
  .app-full {
    font-size: 10.5px;
    max-width: 460px;
  }
  tr.selected {
    background: rgba(var(--accent-rgb), 0.08);
  }
  tr.protected-row {
    opacity: 0.68;
  }
  .lock {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    color: var(--text-mute);
  }
  .small-note {
    font-size: 12px;
    margin: 0;
  }
  .telemetry-head .tm-icon {
    width: 46px;
    height: 46px;
    border-radius: 14px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--info);
    background: rgba(var(--info-rgb), 0.13);
    border: 1px solid rgba(var(--info-rgb), 0.28);
  }
  .telemetry-head .tm-icon.on {
    color: var(--ok);
    background: rgba(var(--ok-rgb), 0.13);
    border-color: rgba(var(--ok-rgb), 0.28);
  }
  .tg-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(380px, 1fr));
    gap: 12px;
  }
  @media (max-width: 820px) {
    .tg-list {
      grid-template-columns: 1fr;
    }
  }
  .tg-item {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .tg-title {
    font-size: 14px;
    font-weight: 650;
  }
  .tg-desc {
    margin: 6px 0 0;
    font-size: 12.5px;
    color: var(--text-dim);
    line-height: 1.5;
  }
  .tg-val {
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
  }
  .tg-val-lbl {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--text-mute);
    margin-bottom: 3px;
  }
  .tg-val-v {
    font-size: 12px;
    font-weight: 600;
  }
  .confirm-list {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
    font-size: 12px;
    max-height: 180px;
    overflow-y: auto;
  }
  .modal-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .modal-list li {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 12.8px;
    color: var(--text-dim);
  }
  .modal-list li :global(svg) {
    color: var(--accent);
    margin-top: 2px;
  }
</style>
