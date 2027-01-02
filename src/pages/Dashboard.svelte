<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { formatBytes, formatUptime, formatNumber } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { updaterStore } from '../lib/stores/updater.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import type { PageId } from '../lib/nav';
  import type { SystemOverview } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  let {
    onNavigate,
    onOpenUpdates,
    onStartHelper,
  }: { onNavigate: (p: PageId) => void; onOpenUpdates: () => void; onStartHelper: () => void } = $props();

  let overview = $state<SystemOverview | null>(null);
  let loading = $state(true);

  async function load() {
    loading = true;
    try {
      overview = await api.systemOverview();
    } catch (e) {
      toastStore.fromError(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load();
  });

  const deviceKey = $derived(
    overview
      ? overview.deviceType === 'desktop'
        ? 'dashboard.device.desktop'
        : overview.deviceType === 'laptopAc'
          ? 'dashboard.device.laptopAc'
          : 'dashboard.device.laptopBattery'
      : 'dashboard.device.desktop',
  );

  const ramPct = $derived(overview && overview.ramTotalBytes > 0 ? Math.round((overview.ramUsedBytes / overview.ramTotalBytes) * 100) : 0);

  function diskPct(total: number, free: number): number {
    if (total <= 0) return 0;
    return Math.min(100, Math.max(0, Math.round(((total - free) / total) * 100)));
  }

  function go(p: PageId) {
    audio.sfx('click');
    onNavigate(p);
  }

  const QUICK: { page: PageId; icon: string; title: string; desc: string; tone: string }[] = [
    { page: 'cleaner', icon: 'sparkles', title: 'dashboard.quick.clean', desc: 'dashboard.quick.cleanDesc', tone: 'cyan' },
    { page: 'disk', icon: 'disk', title: 'dashboard.quick.disk', desc: 'dashboard.quick.diskDesc', tone: 'violet' },
    { page: 'restore', icon: 'restore', title: 'dashboard.quick.restore', desc: 'dashboard.quick.restoreDesc', tone: 'green' },
    { page: 'presets', icon: 'presets', title: 'dashboard.quick.presets', desc: 'dashboard.quick.presetsDesc', tone: 'amber' },
    { page: 'power', icon: 'cpu', title: 'dashboard.quick.power', desc: 'dashboard.quick.powerDesc', tone: 'pink' },
    { page: 'startup', icon: 'rocket', title: 'dashboard.quick.startup', desc: 'dashboard.quick.startupDesc', tone: 'blue' },
  ];
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title">{i18n.t('dashboard.greeting', { user: overview?.username || 'there' })}</h1>
      <p class="page-sub">
        {#if overview}
          {i18n.t('dashboard.greetingSub', { host: overview.hostname })}
        {:else}
          {i18n.t('dashboard.sub')}
        {/if}
      </p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void load(); }} disabled={loading}>
        {#if loading}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {i18n.t('common.refresh')}
      </button>
    </div>
  </div>

  {#if updaterStore.info?.hasUpdate && !updaterStore.dismissed}
    <section class="update-banner">
      <span class="ub-icon"><Icon name="download" size={20} /></span>
      <div class="grow">
        <strong>{i18n.t('dashboard.updateTitle', { version: updaterStore.info.latestVersion ?? '' })}</strong>
        <p>{i18n.t('dashboard.updateDesc', { current: updaterStore.info.currentVersion })}</p>
      </div>
      <button type="button" class="btn primary" onclick={onOpenUpdates}>
        <Icon name="arrowRight" size={15} />{i18n.t('dashboard.updateButton')}
      </button>
    </section>
  {/if}

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt textKey="dashboard.helperDesc" button={false} />
    <div class="helper-row">
      <button type="button" class="btn primary" onclick={onStartHelper}>{i18n.t('dashboard.helperButton')}</button>
    </div>
  {/if}

  {#if overview}
    <div class="stat-grid">
      <div class="card stat">
        <div class="stat-head">
          <span class="stat-icon"><Icon name={overview.hasBattery ? 'laptop' : 'monitor'} size={17} /></span>
          <span class="stat-label">{i18n.t('dashboard.device')}</span>
        </div>
        <div class="stat-value ellipsis" title={overview.hostname}>{overview.hostname}</div>
        <div class="stat-meta">{i18n.t(deviceKey)} · {overview.username}</div>
        <div class="stat-foot">{i18n.t('dashboard.uptime')}: <strong>{formatUptime(overview.uptimeSecs)}</strong></div>
      </div>

      <div class="card stat">
        <div class="stat-head">
          <span class="stat-icon"><Icon name="window" size={17} /></span>
          <span class="stat-label">{i18n.t('dashboard.os')}</span>
        </div>
        <div class="stat-value ellipsis" title={overview.osName}>{overview.osName}</div>
        <div class="stat-meta">
          {#if overview.osDisplayVersion}{overview.osDisplayVersion} · {/if}Build {overview.osBuild}
        </div>
        <div class="stat-foot">{overview.cpuName ? '' : ''}</div>
      </div>

      <div class="card stat">
        <div class="stat-head">
          <span class="stat-icon"><Icon name="cpu" size={17} /></span>
          <span class="stat-label">{i18n.t('dashboard.cpu')}</span>
        </div>
        <div class="stat-value ellipsis" title={overview.cpuName}>{overview.cpuName || i18n.t('common.unknown')}</div>
        <div class="stat-meta">{i18n.t('dashboard.cores', { p: overview.coresPhysical, l: overview.coresLogical })}</div>
        <div class="stat-foot"></div>
      </div>

      <div class="card stat">
        <div class="stat-head">
          <span class="stat-icon"><Icon name="memory" size={17} /></span>
          <span class="stat-label">{i18n.t('dashboard.ram')}</span>
        </div>
        <div class="stat-value">{formatBytes(overview.ramUsedBytes)} <span class="of">/ {formatBytes(overview.ramTotalBytes)}</span></div>
        <div class="bar-line">
          <div class="progress-bar grow"><span style="width: {ramPct}%"></span></div>
          <span class="pct">{ramPct}%</span>
        </div>
        <div class="stat-foot">{i18n.t('dashboard.ramUsed', { used: formatBytes(overview.ramUsedBytes), total: formatBytes(overview.ramTotalBytes) })}</div>
      </div>

      {#if overview.hasBattery}
        <div class="card stat">
          <div class="stat-head">
            <span class="stat-icon"><Icon name="battery" size={17} /></span>
            <span class="stat-label">{i18n.t('dashboard.battery')}</span>
          </div>
          <div class="stat-value">{overview.batteryPercent != null ? `${overview.batteryPercent}%` : '—'}</div>
          <div class="bar-line">
            <div class="progress-bar grow"><span style="width: {overview.batteryPercent ?? 0}%"></span></div>
          </div>
          <div class="stat-foot">
            {#if overview.batteryCharging}
              {i18n.t('dashboard.batteryCharging', { pct: overview.batteryPercent ?? 0 })}
            {:else if overview.onAc}
              {i18n.t('dashboard.batteryAc', { pct: overview.batteryPercent ?? 0 })}
            {:else}
              {i18n.t('dashboard.batteryOnBattery', { pct: overview.batteryPercent ?? 0 })}
            {/if}
          </div>
        </div>
      {/if}

      <div class="card stat">
        <div class="stat-head">
          <span class="stat-icon"><Icon name="shieldCheck" size={17} /></span>
          <span class="stat-label">{i18n.t('settings.aboutVersion')}</span>
        </div>
        <div class="stat-value">SwiftClean {updaterStore.info?.currentVersion ?? ''}</div>
        <div class="stat-meta">{i18n.t('settings.aboutAuthor')}: MrZidez</div>
        <div class="stat-foot"><a href="https://github.com/MrZidez/SwiftClean" onclick={(e) => { e.preventDefault(); void api.openExternal('https://github.com/MrZidez/SwiftClean').catch(() => undefined); }}>github.com/MrZidez/SwiftClean</a></div>
      </div>
    </div>

    <section class="card">
      <div class="card-head">
        <div>
          <h2 class="section-title"><Icon name="disk" size={17} />{i18n.t('dashboard.disks')}</h2>
        </div>
      </div>
      <div class="disks">
        {#each overview.disks as d (d.mount)}
          {const pct = $derived(diskPct(d.totalBytes, d.freeBytes))}
          <div class="disk">
            <div class="disk-top">
              <div class="disk-name">
                <strong>{d.mount}</strong>
                {#if d.label}<span class="muted ellipsis">{d.label}</span>{/if}
              </div>
              <span class="badge {pct >= 80 ? 'warn' : ''} {pct >= 92 ? 'danger' : ''}">{i18n.t('dashboard.diskUsed', { pct })}</span>
            </div>
            <div class="progress-bar"><span style="width: {pct}%"></span></div>
            <div class="disk-foot muted">{i18n.t('dashboard.diskFree', { free: formatBytes(d.freeBytes), total: formatBytes(d.totalBytes) })}</div>
          </div>
        {/each}
      </div>
    </section>
  {:else if loading}
    <div class="card"><div class="empty"><span class="spinner lg"></span><p>{i18n.t('common.loading')}</p></div></div>
  {/if}

  <section>
    <div class="card-head" style="margin-bottom: 10px">
      <h2 class="section-title"><Icon name="sparkles" size={17} />{i18n.t('dashboard.quick')}</h2>
    </div>
    <div class="quick-grid">
      {#each QUICK as q (q.page)}
        <button type="button" class="card quick tone-{q.tone} hoverable" onclick={() => go(q.page)}>
          <span class="q-icon"><Icon name={q.icon} size={20} /></span>
          <span class="q-text">
            <strong>{i18n.t(q.title)}</strong>
            <span>{i18n.t(q.desc)}</span>
          </span>
          <Icon name="chevronRight" size={16} />
        </button>
      {/each}
    </div>
  </section>

  {#if overview}
    <p class="foot-note mute">
      {overview.osName} · {i18n.t('dashboard.cores', { p: formatNumber(overview.coresPhysical, i18n.locale), l: formatNumber(overview.coresLogical, i18n.locale) })} · {formatBytes(overview.ramTotalBytes)}
    </p>
  {/if}
</div>

<style>
  .update-banner {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 15px 17px;
    border-radius: var(--radius);
    border: 1px solid rgba(var(--accent-rgb), 0.4);
    background: linear-gradient(120deg, rgba(var(--accent-rgb), 0.18), rgba(var(--accent-2-rgb), 0.12) 60%, rgba(var(--surface-rgb), 0.6));
    backdrop-filter: blur(var(--glass-blur));
  }
  .ub-icon {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent-text);
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
  }
  .update-banner strong {
    display: block;
    font-size: 14.5px;
    font-weight: 650;
  }
  .update-banner p {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--text-dim);
  }
  .helper-row {
    display: flex;
    justify-content: flex-end;
    margin-top: -8px;
  }

  .stat-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 14px;
  }
  .stat {
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-height: 132px;
  }
  .stat-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .stat-icon {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    display: grid;
    place-items: center;
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.13);
    border: 1px solid rgba(var(--accent-rgb), 0.22);
    flex: none;
  }
  .stat-label {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-mute);
  }
  .stat-value {
    font-family: var(--font-display);
    font-size: 19px;
    font-weight: 650;
    letter-spacing: -0.015em;
    line-height: 1.2;
  }
  .stat-value .of {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-dim);
  }
  .stat-meta {
    font-size: 12.5px;
    color: var(--text-dim);
    overflow-wrap: anywhere;
  }
  .stat-foot {
    margin-top: auto;
    font-size: 12px;
    color: var(--text-mute);
    min-height: 1em;
  }
  .stat-foot strong {
    color: var(--text-dim);
    font-weight: 600;
  }
  .bar-line {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .pct {
    font-size: 12px;
    font-weight: 650;
    color: var(--text-dim);
    font-variant-numeric: tabular-nums;
    width: 34px;
    text-align: right;
  }

  .disks {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
    gap: 16px;
  }
  .disk {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 13px 14px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.35);
  }
  .disk-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .disk-name {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
    font-size: 13.5px;
  }
  .disk-foot {
    font-size: 12px;
  }

  .quick-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(290px, 1fr));
    gap: 12px;
  }
  .quick {
    display: flex;
    align-items: center;
    gap: 13px;
    text-align: left;
    cursor: pointer;
    color: var(--text);
    padding: 14px 15px;
    font-family: inherit;
  }
  .quick:hover {
    transform: translateY(-1px);
    border-color: rgba(var(--accent-rgb), 0.42);
  }
  .quick > :global(svg) {
    color: var(--text-mute);
    transition: transform 0.16s ease, color 0.16s ease;
  }
  .quick:hover > :global(svg) {
    color: var(--accent);
    transform: translateX(2px);
  }
  .q-icon {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent);
    background: rgba(var(--accent-rgb), 0.14);
    border: 1px solid rgba(var(--accent-rgb), 0.24);
  }
  .q-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    flex: 1;
  }
  .q-text strong {
    font-size: 13.5px;
    font-weight: 650;
  }
  .q-text span {
    font-size: 12px;
    color: var(--text-dim);
    line-height: 1.4;
  }
  .tone-violet .q-icon { color: #a78bfa; background: rgba(167, 139, 250, 0.14); border-color: rgba(167, 139, 250, 0.26); }
  .tone-green .q-icon { color: var(--ok); background: rgba(var(--ok-rgb), 0.13); border-color: rgba(var(--ok-rgb), 0.26); }
  .tone-amber .q-icon { color: var(--warn); background: rgba(var(--warn-rgb), 0.13); border-color: rgba(var(--warn-rgb), 0.26); }
  .tone-pink .q-icon { color: #f472b6; background: rgba(244, 114, 182, 0.13); border-color: rgba(244, 114, 182, 0.26); }
  .tone-blue .q-icon { color: var(--info); background: rgba(var(--info-rgb), 0.13); border-color: rgba(var(--info-rgb), 0.26); }
  .foot-note {
    font-size: 11.5px;
    text-align: center;
    margin: 0;
  }
</style>
