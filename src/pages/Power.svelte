<script lang="ts">
  import { onMount } from 'svelte';
  import { api, priv } from '../lib/api';
  import { formatBytes } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { PowerOverview } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  const GUID = {
    high: '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c',
    balanced: '381b4222-f694-41f0-9685-ff5bb260df2e',
    saver: 'a1841308-3541-4fab-bc81-f71556f20b4a',
  };

  let ov = $state<PowerOverview | null>(null);
  let loading = $state(true);
  let changed = $state(true); // user touched sliders
  let acVal = $state(100);
  let dcVal = $state(100);
  let working = $state<string | null>(null);
  let lastHelper = helperStore.active;

  async function load() {
    loading = true;
    try {
      const o = await api.powerOverview();
      ov = o;
      if (!changed) {
        acVal = o.coreParking.ac ?? 100;
        dcVal = o.coreParking.dc ?? 100;
      }
    } catch (e) {
      toastStore.fromError(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  $effect(() => {
    const active = helperStore.active;
    if (active !== lastHelper) {
      lastHelper = active;
      if (!helperStore.starting) void load();
    }
  });

  const deviceKey = $derived(
    ov
      ? ov.deviceType === 'desktop'
        ? 'power.device.desktop'
        : ov.deviceType === 'laptopAc'
          ? 'power.device.laptopAc'
          : 'power.device.laptopBattery'
      : 'power.device.desktop',
  );

  function findScheme(kind: 'high' | 'balanced' | 'saver'): string | null {
    if (!ov) return null;
    const s =
      ov.schemes.find((x) => x.guid.toLowerCase() === GUID[kind]) ??
      ov.schemes.find((x) =>
        kind === 'high'
          ? /high performance|высок/i.test(x.name)
          : kind === 'saver'
            ? /power saver|экономи/i.test(x.name)
            : /^balanced|сбаланс/i.test(x.name),
      );
    return s?.guid ?? null;
  }

  const suggestedGuid = $derived(
    ov ? (ov.deviceType === 'laptopBattery' ? findScheme('saver') ?? findScheme('balanced') : findScheme('high') ?? findScheme('balanced')) : null,
  );
  const suggestedName = $derived(ov?.schemes.find((s) => s.guid === suggestedGuid)?.name ?? '—');

  const parkingAdvice = $derived.by(() => {
    if (!ov) return '';
    if (ov.deviceType === 'desktop') return i18n.t('power.rec.parkingOff');
    if (ov.deviceType === 'laptopBattery') return i18n.t('power.rec.parkingBattery', { pct: 50 });
    return i18n.t('power.rec.parkingOn');
  });

  async function refreshAfter(fn: () => Promise<unknown>, toastKey?: string) {
    try {
      await helperStore.run(fn);
      if (toastKey) toastStore.ok(i18n.t(toastKey));
      audio.sfx('success');
      changed = false;
      await load();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    }
  }

  async function setScheme(guid: string) {
    if (working || !helperStore.active || ov?.activeScheme === guid) return;
    working = 'scheme:' + guid;
    await refreshAfter(() => priv.powerSetScheme(guid), 'toast.schemeChanged');
    working = null;
  }

  async function applyParking() {
    if (working || !helperStore.active) return;
    working = 'parking';
    await refreshAfter(() => priv.powerSetCoreParking(acVal, dcVal), 'toast.coreParkingSet');
    working = null;
  }

  async function resetParking() {
    if (working || !helperStore.active) return;
    working = 'reset';
    await refreshAfter(() => priv.powerResetCoreParking(), 'toast.coreParkingReset');
    working = null;
  }

  function onAc(e: Event) {
    acVal = Number((e.currentTarget as HTMLInputElement).value);
    changed = true;
  }
  function onDc(e: Event) {
    dcVal = Number((e.currentTarget as HTMLInputElement).value);
    changed = true;
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="cpu" size={24} />{i18n.t('power.title')}</h1>
      <p class="page-sub">{i18n.t('power.sub')}</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => void api.openExternal('ms-settings:powersleep').catch(() => undefined)}>
        <Icon name="external" size={15} />{i18n.t('power.openWindows')}
      </button>
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void load(); }} disabled={loading}>
        {#if loading}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {i18n.t('common.refresh')}
      </button>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt />
  {/if}

  {#if ov}
    <div class="top-grid">
      <section class="card device-card">
        <div class="row gap">
          <span class="dev-icon"><Icon name={ov.hasBattery ? 'laptop' : 'monitor'} size={22} /></span>
          <div class="grow">
            <div class="lbl">{i18n.t('power.device')}</div>
            <div class="dev-type">{i18n.t(deviceKey)}</div>
            <div class="muted small">{ov.cpuName || i18n.t('common.unknown')}</div>
          </div>
          {#if ov.hasBattery}
            <div class="batt">
              <div class="batt-val">{ov.batteryPercent != null ? `${ov.batteryPercent}%` : '—'}</div>
              <div class="batt-sub muted">
                {ov.batteryCharging
                  ? i18n.t('power.batteryCharging', { pct: ov.batteryPercent ?? 0 })
                  : i18n.t(ov.onAc ? 'dashboard.batteryAc' : 'dashboard.batteryOnBattery', { pct: ov.batteryPercent ?? 0 })}
              </div>
            </div>
          {/if}
        </div>
        <div class="chips">
          <span class="chip"><Icon name="cpu" size={13} />{i18n.t('power.cores', { p: ov.coresPhysical, l: ov.coresLogical })}</span>
          <span class="chip"><Icon name="memory" size={13} />{formatBytes(ov.ramTotalBytes)}</span>
          {#if ov.activeScheme}
            {const active = $derived(ov.schemes.find((s) => s.guid === ov?.activeScheme))}
            {#if active}
              <span class="chip accent"><Icon name="bolt" size={13} />{active.name}</span>
            {/if}
          {/if}
        </div>
      </section>

      <section class="card rec-card">
        <div class="rec-head">
          <span class="rec-icon"><Icon name="sparkles" size={19} /></span>
          <div>
            <h2 class="section-title">{i18n.t('power.recommend')}</h2>
            <p class="section-sub">{i18n.t('power.recommendDesc')}</p>
          </div>
        </div>
        <div class="rec-list">
          <div class="rec-row">
            <span class="rec-k">{i18n.t('power.rec.plan')}</span>
            <span class="rec-v"><strong>{suggestedName}</strong></span>
          </div>
          <div class="rec-row">
            <span class="rec-k">{i18n.t('power.rec.parking')}</span>
            <span class="rec-v">{parkingAdvice}</span>
          </div>
          <div class="rec-row">
            <span class="rec-k">{i18n.t('power.rec.background')}</span>
            <span class="rec-v">
              {#if ov.heavyStartup.length > 0}
                {i18n.t('power.rec.bgHigh', { names: ov.heavyStartup.join(', ') })}
              {:else}
                {i18n.t('power.rec.bgOk')}
              {/if}
            </span>
          </div>
        </div>
        <p class="rec-text muted">{i18n.t(`power.rec.${ov.deviceType}.text`)}</p>
      </section>
    </div>

    <div class="two-col">
      <section class="card">
        <div class="card-head">
          <div>
            <h2 class="section-title"><Icon name="bolt" size={17} />{i18n.t('power.schemes')}</h2>
            <p class="section-sub">{i18n.t('power.schemesDesc')}</p>
          </div>
        </div>
        <div class="schemes">
          {#each ov.schemes as s (s.guid)}
            {const isActive = $derived(s.guid === ov?.activeScheme)}
            {const isSuggested = $derived(s.guid === suggestedGuid)}
            <div class="scheme {isActive ? 'active' : ''}">
              <button
                type="button"
                class="radio {isActive ? 'on' : ''}"
                aria-label={s.name}
                aria-pressed={isActive}
                disabled={!helperStore.active || working !== null || isActive}
                onclick={() => void setScheme(s.guid)}
              >
                {#if isActive}<Icon name="check" size={12} stroke={2.6} />{/if}
              </button>
              <div class="grow" style="min-width: 0">
                <div class="scheme-name ellipsis">{s.name}</div>
                <div class="mono muted ellipsis" style="font-size: 10.5px">{s.guid}</div>
              </div>
              {#if isSuggested && !isActive}
                <span class="badge accent"><Icon name="star" size={11} />{i18n.t('presets.recommended')}</span>
              {/if}
              {#if isActive}
                <span class="badge ok"><Icon name="check" size={11} />{i18n.t('power.active')}</span>
              {:else}
                <button type="button" class="btn sm" onclick={() => void setScheme(s.guid)} disabled={!helperStore.active || working !== null}>
                  {#if working === 'scheme:' + s.guid}<span class="spinner" style="width: 12px; height: 12px"></span>{/if}
                  {i18n.t('power.setScheme')}
                </button>
              {/if}
            </div>
          {/each}
        </div>
      </section>

      <section class="card">
        <div class="card-head">
          <div>
            <h2 class="section-title"><Icon name="cpu" size={17} />{i18n.t('power.coreParking')}</h2>
            <p class="section-sub">{i18n.t('power.coreParkingDesc')}</p>
          </div>
        </div>

        <div class="parking">
          <div class="pk-head">
            <label class="field-label" for="cp-ac">{i18n.t('power.coreParkingAc')}</label>
            <span class="pk-val {acVal >= 100 ? 'off' : ''}">{acVal >= 100 ? i18n.t('power.coreParkingOff') : `${acVal}%`}</span>
          </div>
          <input id="cp-ac" class="range" type="range" min="5" max="100" step="5" value={acVal} style="--fill: {acVal}%" oninput={onAc} disabled={!helperStore.active || working !== null} />

          {#if ov.hasBattery}
            <div class="pk-head" style="margin-top: 8px">
              <label class="field-label" for="cp-dc">{i18n.t('power.coreParkingDc')}</label>
              <span class="pk-val {dcVal >= 100 ? 'off' : ''}">{dcVal >= 100 ? i18n.t('power.coreParkingOff') : `${dcVal}%`}</span>
            </div>
            <input id="cp-dc" class="range" type="range" min="5" max="100" step="5" value={dcVal} style="--fill: {dcVal}%" oninput={onDc} disabled={!helperStore.active || working !== null} />
          {/if}

          <div class="pk-info">
            {#if ov.coreParking.hasOriginal}
              <span class="badge info"><Icon name="shieldCheck" size={11} />{i18n.t('power.coreParkingSaved')}</span>
            {:else}
              <span class="badge">{i18n.t('power.coreParkingNone')}</span>
            {/if}
          </div>

          <div class="row gap-sm wrap" style="margin-top: 12px">
            <button type="button" class="btn primary" onclick={() => void applyParking()} disabled={!helperStore.active || working !== null || (!changed && ov.coreParking.ac === acVal && (ov.coreParking.dc ?? 100) === dcVal)}>
              {#if working === 'parking'}<span class="spinner"></span>{:else}<Icon name="check" size={15} />{/if}
              {i18n.t('power.save')}
            </button>
            <button type="button" class="btn" onclick={() => void resetParking()} disabled={!helperStore.active || working !== null || !ov.coreParking.hasOriginal}>
              {#if working === 'reset'}<span class="spinner"></span>{:else}<Icon name="restore" size={14} />{/if}
              {i18n.t('power.coreParkingReset')}
            </button>
          </div>
          <p class="mute small" style="margin: 9px 0 0">{i18n.t('power.saveHint')}</p>
        </div>
      </section>
    </div>
  {:else if loading}
    <section class="card"><div class="empty"><span class="spinner lg"></span><p>{i18n.t('common.loading')}</p></div></section>
  {/if}
</div>

<style>
  .top-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.25fr);
    gap: 14px;
  }
  @media (max-width: 1000px) {
    .top-grid,
    .two-col {
      grid-template-columns: 1fr !important;
    }
  }
  .lbl {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .small {
    font-size: 12px;
  }
  .device-card {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .dev-icon {
    width: 48px;
    height: 48px;
    border-radius: 14px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.13);
    border: 1px solid rgba(var(--accent-rgb), 0.26);
  }
  .dev-type {
    font-family: var(--font-display);
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.015em;
  }
  .batt {
    text-align: right;
    flex: none;
  }
  .batt-val {
    font-family: var(--font-display);
    font-size: 24px;
    font-weight: 650;
    line-height: 1.1;
  }
  .batt-sub {
    font-size: 12px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: auto;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.45);
    font-size: 12px;
    color: var(--text-dim);
  }
  .chip.accent {
    color: var(--accent);
    border-color: rgba(var(--accent-rgb), 0.35);
    background: rgba(var(--accent-rgb), 0.1);
  }

  .rec-card {
    border-color: rgba(var(--accent-rgb), 0.28);
  }
  .rec-head {
    display: flex;
    gap: 11px;
    margin-bottom: 12px;
  }
  .rec-icon {
    width: 36px;
    height: 36px;
    border-radius: 11px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent-text);
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
  }
  .rec-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rec-row {
    display: grid;
    grid-template-columns: 150px 1fr;
    gap: 10px;
    padding: 7px 10px;
    border-radius: 9px;
    background: rgba(var(--surface-strong-rgb), 0.35);
    font-size: 12.8px;
  }
  .rec-k {
    color: var(--text-mute);
    font-weight: 600;
  }
  .rec-v {
    color: var(--text);
    line-height: 1.45;
  }
  .rec-text {
    margin: 11px 0 0;
    font-size: 12.5px;
    line-height: 1.5;
  }

  .two-col {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 14px;
    align-items: start;
  }
  .schemes {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .scheme {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.3);
    transition: border-color 0.15s ease, background 0.15s ease;
  }
  .scheme.active {
    border-color: rgba(var(--accent-rgb), 0.42);
    background: rgba(var(--accent-rgb), 0.08);
  }
  .scheme-name {
    font-weight: 650;
    font-size: 13.5px;
  }
  .radio {
    width: 21px;
    height: 21px;
    border-radius: 50%;
    border: 1.6px solid var(--border-strong);
    background: rgba(var(--surface-strong-rgb), 0.5);
    color: var(--accent-text);
    display: grid;
    place-items: center;
    padding: 0;
    flex: none;
    cursor: pointer;
  }
  .radio.on {
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    border-color: transparent;
  }
  .radio:disabled {
    cursor: default;
    opacity: 0.85;
  }

  .pk-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    margin-bottom: 2px;
  }
  .pk-head .field-label {
    margin: 0;
  }
  .pk-val {
    font-size: 13px;
    font-weight: 650;
    color: var(--accent);
    font-variant-numeric: tabular-nums;
  }
  .pk-val.off {
    color: var(--ok);
  }
  .pk-info {
    margin-top: 10px;
  }
</style>
