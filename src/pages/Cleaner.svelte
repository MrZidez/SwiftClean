<script lang="ts">
  import { onMount } from 'svelte';
  import { api, priv, toApiError } from '../lib/api';
  import { formatBytes, formatDuration } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { settingsStore } from '../lib/stores/settings.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { CleanCategory, CleanResult, CleanScan } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  let scan = $state<CleanScan | null>(null);
  let scanning = $state(false);
  let cleaning = $state(false);
  let selected = $state<Set<string>>(new Set());
  let expanded = $state<Set<string>>(new Set());
  let confirmOpen = $state(false);
  let result = $state<CleanResult | null>(null);
  let lastHelper = helperStore.active;

  function canUse(cat: CleanCategory): boolean {
    return cat.available && (!cat.needsAdmin || helperStore.active);
  }

  function selectable(cat: CleanCategory): boolean {
    return canUse(cat) && cat.sizeBytes > 0;
  }

  function defaultSelection(data: CleanScan): Set<string> {
    return new Set(data.categories.filter((c) => selectable(c)).map((c) => c.id));
  }

  async function runScan() {
    if (scanning) return;
    scanning = true;
    try {
      scan = await api.cleanerScan();
      const valid = new Set(scan.categories.filter((c) => selectable(c)).map((c) => c.id));
      const next = new Set<string>();
      for (const id of selected) if (valid.has(id)) next.add(id);
      // first scan or after elevation: pre-select everything selectable
      if (next.size === 0 && !scan.categories.some((c) => c.needsAdmin && selected.has(c.id))) {
        selected = defaultSelection(scan);
      } else if (next.size === 0) {
        selected = defaultSelection(scan);
      } else {
        selected = next;
      }
      if (!helperStore.active) {
        // keep user selection; admin categories were not selectable
      }
    } catch (e) {
      toastStore.fromError(e);
    } finally {
      scanning = false;
    }
  }

  onMount(() => {
    void runScan();
  });

  // Re-scan when elevation state changes so admin categories are measured accurately.
  $effect(() => {
    const active = helperStore.active;
    if (active !== lastHelper) {
      lastHelper = active;
      if (helperStore.starting) return;
      void runScan();
    }
  });

  const selectedCats = $derived((scan?.categories ?? []).filter((c) => selected.has(c.id) && selectable(c)));
  const selectedBytes = $derived(selectedCats.reduce((s, c) => s + c.sizeBytes, 0));
  const selectedFiles = $derived(selectedCats.reduce((s, c) => s + c.files, 0));

  function toggleCat(cat: CleanCategory) {
    if (!selectable(cat) || cleaning) return;
    const next = new Set(selected);
    if (next.has(cat.id)) next.delete(cat.id);
    else next.add(cat.id);
    selected = next;
    audio.sfx('click');
  }

  function selectAll() {
    if (!scan) return;
    selected = defaultSelection(scan);
    audio.sfx('click');
  }

  function selectNone() {
    selected = new Set();
    audio.sfx('click');
  }

  function toggleExpand(id: string) {
    const next = new Set(expanded);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    expanded = next;
  }

  function riskClass(risk: string): string {
    return risk === 'safe' ? 'ok' : risk === 'low' ? 'info' : 'warn';
  }

  function askClean() {
    if (selectedCats.length === 0) {
      toastStore.info(i18n.t('cleaner.nothingSelected'));
      return;
    }
    if (!helperStore.active) {
      toastStore.warn(i18n.t('err.no_helper'));
      return;
    }
    result = null;
    confirmOpen = true;
    audio.sfx('click');
  }

  async function doClean() {
    if (cleaning) return;
    cleaning = true;
    confirmOpen = false;
    try {
      const res = await helperStore.run(() => priv.cleanDelete(selectedCats.map((c) => c.id)));
      // The helper result uses snake_case-free camelCase thanks to serde rename_all.
      result = res;
      if (res.freedBytes > 0) {
        toastStore.ok(i18n.t('toast.cleanDone', { size: formatBytes(res.freedBytes) }));
        audio.sfx('success');
      } else {
        toastStore.info(i18n.t('cleaner.cleanNothing'));
      }
      await runScan();
    } catch (e) {
      const err = toApiError(e);
      helperStore.handleError(err);
      audio.sfx('error');
    } finally {
      cleaning = false;
    }
  }

  const scannedTime = $derived(scan ? new Date(scan.scannedAt).toLocaleTimeString(i18n.locale, { hour12: false }) : '');
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="sparkles" size={24} />{i18n.t('cleaner.title')}</h1>
      <p class="page-sub">{i18n.t('cleaner.sub')}</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void runScan(); }} disabled={scanning || cleaning}>
        {#if scanning}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {scan ? i18n.t('cleaner.rescan') : i18n.t('cleaner.scan')}
      </button>
      <button type="button" class="btn primary" onclick={askClean} disabled={scanning || cleaning || selectedCats.length === 0 || !helperStore.active}>
        {#if cleaning}<span class="spinner"></span>{:else}<Icon name="sparkles" size={15} />{/if}
        {i18n.t('cleaner.cleanSelected')}
      </button>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt />
  {/if}

  {#if result}
    <section class="card result-card">
      <div class="card-head">
        <div class="row gap">
          <span class="res-icon"><Icon name="check" size={18} /></span>
          <div>
            <h2 class="section-title">{i18n.t('cleaner.resultTitle')}</h2>
          </div>
        </div>
        <button type="button" class="icon-btn sm" onclick={() => (result = null)} aria-label={i18n.t('common.close')}><Icon name="x" size={15} /></button>
      </div>
      <div class="res-stats">
        <div class="res-stat"><span>{i18n.t('cleaner.resultFreed')}</span><strong>{formatBytes(result.freedBytes)}</strong></div>
        <div class="res-stat"><span>{i18n.t('cleaner.resultDeleted')}</span><strong>{result.deletedFiles}</strong></div>
        <div class="res-stat"><span>{i18n.t('cleaner.resultSkipped')}</span><strong>{result.skippedFiles}</strong></div>
        <div class="res-stat"><span>{i18n.t('cleaner.resultErrors')}</span><strong class={result.errors.length > 0 ? 'bad' : ''}>{result.errors.length}</strong></div>
      </div>
      {#if result.perCategory.length > 0}
        <div class="res-list">
          {#each result.perCategory as r (r.id)}
            <div class="res-row">
              <span class="grow ellipsis">{i18n.t(`cleaner.cat.${r.id}.name`)}</span>
              <span class="muted">{i18n.t('common.files', { n: r.deletedFiles })}</span>
              <strong>{formatBytes(r.freedBytes)}</strong>
            </div>
          {/each}
        </div>
      {/if}
      {#if result.errors.length > 0}
        <div class="notice warn" style="margin-top: 10px"><Icon name="alert" size={15} /><span>{result.errors[0]}{result.errors.length > 1 ? ` (+${result.errors.length - 1})` : ''}</span></div>
      {/if}
    </section>
  {/if}

  {#if scanning && !scan}
    <section class="card">
      <div class="empty">
        <span class="spinner lg"></span>
        <strong>{i18n.t('cleaner.scanning')}</strong>
        <p>{i18n.t('cleaner.scanningDesc')}</p>
      </div>
    </section>
  {:else if scan}
    <div class="summary-row">
      <div class="card summary-main">
        <div class="sum-label">{i18n.t('cleaner.totalFound')}</div>
        <div class="sum-value">{formatBytes(scan.totalBytes)}</div>
        <div class="sum-meta">{i18n.t('cleaner.totalFiles')}: {scan.totalFiles}</div>
      </div>
      <div class="card summary-main accent">
        <div class="sum-label">{i18n.t('common.selected')}</div>
        <div class="sum-value">{formatBytes(selectedBytes)}</div>
        <div class="sum-meta">{i18n.t('common.items', { n: selectedCats.length })} · {i18n.t('common.files', { n: selectedFiles })}</div>
      </div>
      <div class="card summary-side">
        <div class="row gap-sm">
          {#if scanning}<span class="spinner tiny"></span>{/if}
          <span class="muted">{i18n.t('cleaner.lastScan', { time: scannedTime, duration: formatDuration(scan.durationMs) })}</span>
        </div>
        <div class="row gap-sm wrap" style="margin-top: 10px">
          <button type="button" class="btn sm" onclick={selectAll} disabled={scanning || cleaning}>{i18n.t('cleaner.selectAll')}</button>
          <button type="button" class="btn sm ghost" onclick={selectNone} disabled={scanning || cleaning}>{i18n.t('cleaner.selectNone')}</button>
        </div>
      </div>
    </div>

    <section class="cats">
      {#each scan.categories as cat (cat.id)}
        {const usable = $derived(canUse(cat))}
        {const checked = $derived(selected.has(cat.id) && usable)}
        <div class="card cat {checked ? 'checked' : ''} {!usable || cat.sizeBytes === 0 ? 'disabled' : ''} {expanded.has(cat.id) ? 'expanded' : ''}">
          <div class="cat-row">
            <button
              type="button"
              class="check {checked ? 'on' : ''}"
              role="checkbox"
              aria-checked={checked}
              aria-label={i18n.t(`cleaner.cat.${cat.id}.name`)}
              disabled={!selectable(cat) || cleaning}
              onclick={() => toggleCat(cat)}
            >
              {#if checked}<Icon name="check" size={13} stroke={2.6} />{/if}
            </button>
            <div class="cat-icon"><Icon name={usable ? 'sparkles' : 'lock'} size={18} /></div>
            <div class="grow cat-info">
              <div class="cat-name-row">
                <span class="cat-name">{i18n.t(`cleaner.cat.${cat.id}.name`)}</span>
                <span class="badge {riskClass(cat.risk)}">{i18n.t(`cleaner.risk.${cat.risk}`)}</span>
                {#if cat.needsAdmin}
                  <span class="badge" title={i18n.t(usable ? 'cleaner.confirmAdmin' : 'cleaner.needsAdminTip')}>
                    <Icon name={usable ? 'shieldCheck' : 'lock'} size={11} />{i18n.t('common.adminBadge')}
                  </span>
                {/if}
                {#if !cat.available}
                  <span class="badge" title={i18n.t('cleaner.unavailableTip')}>{i18n.t('cleaner.unavailable')}</span>
                {/if}
              </div>
              <p class="cat-desc">{i18n.t(`cleaner.cat.${cat.id}.desc`)}</p>
              {#if !usable && cat.available}
                <p class="cat-warn"><Icon name="info" size={13} /> {i18n.t('cleaner.needsAdminTip')}</p>
              {/if}
            </div>
            <div class="cat-size">
              <strong>{formatBytes(cat.sizeBytes)}</strong>
              <span class="mute">{i18n.t('common.files', { n: cat.files })}</span>
            </div>
            {#if cat.items.length > 0}
              <button type="button" class="icon-btn sm" onclick={() => toggleExpand(cat.id)} aria-label={i18n.t('common.about')} aria-expanded={expanded.has(cat.id)}>
                <span class="chev {expanded.has(cat.id) ? 'open' : ''}"><Icon name="chevronRight" size={15} /></span>
              </button>
            {/if}
          </div>
          {#if expanded.has(cat.id) && cat.items.length > 0}
            <div class="cat-items">
              {#each cat.items.slice(0, 40) as item (item.root)}
                <div class="cat-item">
                  <span class="mono ellipsis grow" title={item.root}>{item.root}</span>
                  <span class="mute nowrap">{i18n.t('common.files', { n: item.files })}</span>
                  <span class="nowrap">{formatBytes(item.sizeBytes)}</span>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
    </section>
  {:else}
    <section class="card">
      <div class="empty">
        <div class="empty-icon"><Icon name="sparkles" size={24} /></div>
        <strong>{i18n.t('cleaner.empty')}</strong>
        <p>{i18n.t('cleaner.emptyDesc')}</p>
        <button type="button" class="btn primary" style="margin-top: 8px" onclick={() => void runScan()}>{i18n.t('cleaner.scan')}</button>
      </div>
    </section>
  {/if}

  <div class="notice info">
    <Icon name="shieldCheck" size={16} />
    <div>
      <strong>{i18n.t('cleaner.helpTitle')}</strong><br />
      {i18n.t('cleaner.helpBody')}
    </div>
  </div>

  <Modal
    open={confirmOpen}
    title={i18n.t('cleaner.confirmTitle')}
    subtitle={i18n.t('cleaner.cat.' + (selectedCats[0]?.id ?? 'user_temp') + '.name')}
    icon="sparkles"
    tone="accent"
    onClose={() => (confirmOpen = false)}
  >
    <p>{i18n.t('cleaner.confirmBody', { n: selectedCats.length, size: formatBytes(selectedBytes) })}</p>
    <div class="confirm-list">
      {#each selectedCats as c (c.id)}
        <div class="confirm-row">
          <span class="grow ellipsis">{i18n.t(`cleaner.cat.${c.id}.name`)}</span>
          <span class="muted">{formatBytes(c.sizeBytes)}</span>
        </div>
      {/each}
    </div>
    {#if settingsStore.value.restorePointBeforeClean}
      <div class="notice info"><Icon name="restore" size={15} /><span>{i18n.t('cleaner.confirmRestore')}</span></div>
    {/if}
    {#if helperStore.active && selectedCats.some((c) => c.needsAdmin)}
      <div class="notice warn"><Icon name="shield" size={15} /><span>{i18n.t('cleaner.confirmAdmin')}</span></div>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmOpen = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void doClean()}>
        <Icon name="sparkles" size={15} />{i18n.t('cleaner.confirmClean')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .result-card {
    border-color: rgba(var(--ok-rgb), 0.35);
  }
  .res-icon {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    background: rgba(var(--ok-rgb), 0.15);
    color: var(--ok);
  }
  .res-stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 10px;
  }
  .res-stat {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: rgba(var(--surface-strong-rgb), 0.4);
    border: 1px solid var(--border);
  }
  .res-stat span {
    font-size: 11.5px;
    color: var(--text-mute);
  }
  .res-stat strong {
    font-size: 17px;
    font-weight: 650;
  }
  .res-stat strong.bad {
    color: var(--danger);
  }
  .res-list {
    margin-top: 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .res-row {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 6px 10px;
    border-radius: 8px;
    font-size: 13px;
    background: rgba(var(--surface-strong-rgb), 0.25);
  }

  .summary-row {
    display: grid;
    grid-template-columns: minmax(200px, 1fr) minmax(200px, 1fr) minmax(240px, 1.3fr);
    gap: 14px;
  }
  @media (max-width: 980px) {
    .summary-row {
      grid-template-columns: 1fr 1fr;
    }
    .summary-side {
      grid-column: 1 / -1;
    }
  }
  .summary-main {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .sum-label {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .sum-value {
    font-family: var(--font-display);
    font-size: 29px;
    font-weight: 650;
    letter-spacing: -0.02em;
    line-height: 1.15;
  }
  .summary-main.accent .sum-value {
    color: var(--accent);
  }
  .sum-meta {
    font-size: 12.5px;
    color: var(--text-dim);
  }
  .summary-side {
    display: flex;
    flex-direction: column;
    justify-content: center;
    font-size: 12.5px;
  }
  .spinner.tiny {
    width: 12px;
    height: 12px;
    border-width: 2px;
  }

  .cats {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .cat {
    padding: 0;
    overflow: hidden;
    transition: border-color 0.16s ease, background 0.16s ease;
  }
  .cat.checked {
    border-color: rgba(var(--accent-rgb), 0.34);
  }
  .cat.disabled {
    opacity: 0.72;
  }
  .cat-row {
    display: flex;
    align-items: center;
    gap: 13px;
    padding: 13px 14px;
  }
  .check {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    border: 1.6px solid var(--border-strong);
    background: rgba(var(--surface-strong-rgb), 0.5);
    color: var(--accent-text);
    display: grid;
    place-items: center;
    cursor: pointer;
    flex: none;
    padding: 0;
    transition: background 0.14s ease, border-color 0.14s ease, transform 0.1s ease;
  }
  .check:hover:not(:disabled) {
    border-color: rgba(var(--accent-rgb), 0.65);
  }
  .check:active:not(:disabled) {
    transform: scale(0.92);
  }
  .check.on {
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    border-color: transparent;
  }
  .check:disabled {
    cursor: default;
    opacity: 0.55;
  }
  .cat-icon {
    width: 36px;
    height: 36px;
    border-radius: 11px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.12);
    border: 1px solid rgba(var(--accent-rgb), 0.2);
  }
  .cat-info {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .cat-name-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .cat-name {
    font-size: 14px;
    font-weight: 650;
  }
  .cat-desc {
    margin: 0;
    font-size: 12.5px;
    color: var(--text-dim);
    line-height: 1.45;
    max-width: 820px;
  }
  .cat-warn {
    margin: 2px 0 0;
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 12px;
    color: var(--warn);
  }
  .cat-size {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 1px;
    flex: none;
    min-width: 92px;
  }
  .cat-size strong {
    font-size: 15.5px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }
  .cat-size span {
    font-size: 11.5px;
  }
  .chev {
    display: grid;
    place-items: center;
    transition: transform 0.18s ease;
  }
  .chev.open {
    transform: rotate(90deg);
  }
  .cat-items {
    border-top: 1px solid var(--border);
    padding: 8px 14px 10px 49px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    background: rgba(0, 0, 0, 0.1);
  }
  :global(html[data-mode='light']) .cat-items {
    background: rgba(15, 23, 42, 0.025);
  }
  .cat-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 4px 0;
    font-size: 12px;
    color: var(--text-dim);
  }
  .confirm-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
    max-height: 200px;
    overflow-y: auto;
  }
  .confirm-row {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 12.5px;
  }
  @media (max-width: 720px) {
    .cat-row {
      flex-wrap: wrap;
    }
    .cat-size {
      align-items: flex-start;
      margin-left: 35px;
    }
  }
</style>
