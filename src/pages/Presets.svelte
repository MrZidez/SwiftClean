<script lang="ts">
  import { onMount } from 'svelte';
  import { api, priv } from '../lib/api';
  import { formatDate } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { DeviceType, PresetApplyResult, PresetBackup, PresetTweakResult } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  interface PresetDef {
    id: string;
    icon: string;
    tone: string;
    tweaks: string[];
  }

  const PRESETS: PresetDef[] = [
    {
      id: 'gaming',
      icon: 'bolt',
      tone: 'magenta',
      tweaks: ['power_high', 'game_mode_on', 'gamedvr_off', 'notifications_off', 'menu_delay_fast', 'core_parking_off'],
    },
    {
      id: 'battery',
      icon: 'battery',
      tone: 'green',
      tweaks: ['power_saver', 'transparency_off', 'background_apps_off'],
    },
    {
      id: 'balanced',
      icon: 'presets',
      tone: 'blue',
      tweaks: ['power_balanced', 'game_mode_on', 'gamedvr_on', 'notifications_on', 'transparency_on', 'background_apps_on', 'menu_delay_default', 'core_parking_reset'],
    },
    {
      id: 'basic',
      icon: 'shield',
      tone: 'gray',
      tweaks: ['power_balanced', 'notifications_on', 'transparency_on', 'menu_delay_default', 'core_parking_reset'],
    },
  ];

  let backups = $state<PresetBackup[]>([]);
  let loading = $state(false);
  let applying = $state<string | null>(null);
  let reverting = $state<string | null>(null);
  let confirmApply = $state<PresetDef | null>(null);
  let confirmRevert = $state<PresetBackup | null>(null);
  let lastResult = $state<PresetApplyResult | null>(null);
  let resultPreset = $state<string>('');
  let deviceType = $state<DeviceType>('desktop');
  let lastHelper = helperStore.active;

  async function loadBackups() {
    if (!helperStore.active) {
      backups = [];
      return;
    }
    loading = true;
    try {
      const res = await helperStore.run(() => priv.presetBackups());
      backups = res.backups ?? [];
    } catch (e) {
      helperStore.handleError(e);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void loadBackups();
    api.systemOverview().then((o) => (deviceType = o.deviceType)).catch(() => undefined);
  });

  $effect(() => {
    const active = helperStore.active;
    if (active !== lastHelper) {
      lastHelper = active;
      if (!helperStore.starting) void loadBackups();
    }
  });

  const recommended = $derived(deviceType === 'desktop' ? 'gaming' : deviceType === 'laptopAc' ? 'balanced' : 'battery');

  function activeBackupFor(id: string): PresetBackup | null {
    const list = backups.filter((b) => b.preset === id && b.revertedAt === null);
    return list.length > 0 ? list[list.length - 1] : null;
  }

  function askApply(p: PresetDef) {
    confirmApply = p;
    audio.sfx('click');
  }

  async function applyPreset() {
    const p = confirmApply;
    if (!p || applying) return;
    confirmApply = null;
    applying = p.id;
    lastResult = null;
    try {
      const res = await helperStore.run(() => priv.presetApply(p.id));
      lastResult = res;
      resultPreset = p.id;
      const okCount = res.results.filter((r) => r.ok).length;
      if (okCount === res.results.length) {
        toastStore.ok(i18n.t('toast.presetApplied', { preset: i18n.t(`presets.preset.${p.id}.name`) }));
        audio.sfx('success');
      } else {
        toastStore.warn(i18n.t('presets.resultOk', { ok: okCount, n: res.results.length }));
        audio.sfx('notify');
      }
      await loadBackups();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      applying = null;
    }
  }

  async function revert() {
    const b = confirmRevert;
    if (!b || reverting) return;
    confirmRevert = null;
    reverting = b.id;
    try {
      await helperStore.run(() => priv.presetRevert(b.id));
      toastStore.ok(i18n.t('toast.presetReverted'));
      audio.sfx('success');
      await loadBackups();
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      reverting = null;
    }
  }

  function tweaksFor(presetId: string): string[] {
    return PRESETS.find((p) => p.id === presetId)?.tweaks ?? [];
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="presets" size={24} />{i18n.t('presets.title')}</h1>
      <p class="page-sub">{i18n.t('presets.sub')}</p>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt textKey="presets.adminNote" />
  {/if}

  <div class="preset-grid">
    {#each PRESETS as p (p.id)}
      {@const activeBackup = activeBackupFor(p.id)}
      <section class="card preset tone-{p.tone}" class:applied={activeBackup !== null}>
        <div class="preset-top">
          <span class="p-icon"><Icon name={p.icon} size={22} /></span>
          <div class="grow">
            <h2 class="p-name">{i18n.t(`presets.preset.${p.id}.name`)}</h2>
            <div class="row gap-sm wrap">
              {#if p.id === recommended}
                <span class="badge accent"><Icon name="star" size={11} />{i18n.t('presets.recommended')}</span>
              {/if}
              {#if activeBackup}
                <span class="badge ok"><Icon name="check" size={11} />{i18n.t('presets.active', { date: formatDate(activeBackup.createdAt, i18n.locale) })}</span>
              {/if}
            </div>
          </div>
        </div>
        <p class="p-desc">{i18n.t(`presets.preset.${p.id}.desc`)}</p>
        <div class="p-tweaks">
          <div class="p-tweaks-label">{i18n.t('presets.tweaks')}</div>
          <ul>
            {#each p.tweaks as t (t)}
              <li><Icon name="check" size={12} /><span>{i18n.t(`tweak.${t}`)}</span></li>
            {/each}
          </ul>
        </div>
        <div class="p-foot">
          <button type="button" class="btn primary block" onclick={() => askApply(p)} disabled={applying !== null || !helperStore.active}>
            {#if applying === p.id}<span class="spinner"></span>{:else}<Icon name="bolt" size={15} />{/if}
            {applying === p.id ? i18n.t('presets.applying') : i18n.t('presets.apply')}
          </button>
        </div>
      </section>
    {/each}
  </div>

  {#if lastResult}
    {@const okCount = lastResult.results.filter((r) => r.ok).length}
    <section class="card result-card" class:has-warn={okCount < lastResult.results.length}>
      <div class="card-head">
        <div>
          <h2 class="section-title">
            <Icon name={okCount === lastResult.results.length ? 'check' : 'alert'} size={17} />
            {i18n.t('presets.result')} · {i18n.t(`presets.preset.${resultPreset}.name`)}
          </h2>
          <p class="section-sub">{i18n.t('presets.resultOk', { ok: okCount, n: lastResult.results.length })} · {formatDate(lastResult.createdAt, i18n.locale)}</p>
        </div>
        <button type="button" class="icon-btn sm" onclick={() => (lastResult = null)} aria-label={i18n.t('common.close')}><Icon name="x" size={15} /></button>
      </div>
      {#if okCount < lastResult.results.length}
        <div class="mute" style="font-size: 12px; margin-bottom: 6px">{i18n.t('presets.failedTitle')}</div>
      {/if}
      <div class="result-list">
        {#each lastResult.results as r (r.tweakId)}
          <div class="result-row" class:fail={!r.ok}>
            <span class="r-icon"><Icon name={r.ok ? 'check' : 'x'} size={13} /></span>
            <span class="grow">{i18n.t(`tweak.${r.tweakId}`)}</span>
            {#if r.detail}<span class="mono muted r-detail ellipsis" title={r.detail}>{r.detail}</span>{/if}
          </div>
        {/each}
      </div>
    </section>
  {/if}

  <section class="card flush">
    <div class="backup-head">
      <div>
        <h2 class="section-title"><Icon name="restore" size={17} />{i18n.t('presets.backups')}</h2>
        <p class="section-sub">{i18n.t('presets.backupsDesc')}</p>
      </div>
      <button type="button" class="btn sm" onclick={() => { audio.sfx('click'); void loadBackups(); }} disabled={loading || !helperStore.active}>
        {#if loading}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="refresh" size={13} />{/if}
        {i18n.t('common.refresh')}
      </button>
    </div>

    {#if backups.length === 0}
      <div class="empty" style="padding: 26px 20px">
        <div class="empty-icon"><Icon name="restore" size={22} /></div>
        <strong>{i18n.t('presets.backupsEmpty')}</strong>
      </div>
    {:else}
      <div class="table-wrap">
        <table class="table">
          <thead>
            <tr>
              <th>{i18n.t('common.name')}</th>
              <th style="width: 180px">{i18n.t('common.status')}</th>
              <th style="width: 110px">{i18n.t('common.total')}</th>
              <th style="width: 150px"></th>
            </tr>
          </thead>
          <tbody>
            {#each [...backups].reverse() as b (b.id)}
              <tr class:reverted-row={b.revertedAt !== null}>
                <td>
                  <div class="b-name">{i18n.t(`presets.preset.${b.preset}.name`)}</div>
                  <div class="mute mono" style="font-size: 11px">{b.id}</div>
                </td>
                <td>
                  {#if b.revertedAt}
                    <span class="badge">{i18n.t('presets.reverted', { date: formatDate(b.revertedAt, i18n.locale) })}</span>
                  {:else}
                    <span class="badge ok"><Icon name="check" size={11} />{i18n.t('presets.active', { date: formatDate(b.createdAt, i18n.locale) })}</span>
                  {/if}
                </td>
                <td class="muted">{i18n.t('common.items', { n: b.tweakIds.length })}</td>
                <td>
                  <div class="row" style="justify-content: flex-end">
                    <button type="button" class="btn sm" onclick={() => { confirmRevert = b; audio.sfx('click'); }} disabled={b.revertedAt !== null || reverting !== null}>
                      {#if reverting === b.id}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="restore" size={13} />{/if}
                      {i18n.t('presets.revert')}
                    </button>
                  </div>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>

  <div class="notice info"><Icon name="info" size={16} /><span>{i18n.t('presets.coreParkingNote')}</span></div>

  <Modal
    open={confirmApply !== null}
    title={confirmApply ? i18n.t('presets.confirmTitle', { preset: i18n.t(`presets.preset.${confirmApply.id}.name`) }) : ''}
    icon={confirmApply?.icon ?? 'bolt'}
    onClose={() => (confirmApply = null)}
  >
    {#if confirmApply}
      <p>{i18n.t('presets.confirmBody', { n: confirmApply.tweaks.length })}</p>
      <ul class="modal-list">
        {#each confirmApply.tweaks as t (t)}
          <li><Icon name="check" size={13} /><span>{i18n.t(`tweak.${t}`)}</span></li>
        {/each}
      </ul>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmApply = null)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void applyPreset()}>
        <Icon name="bolt" size={15} />{i18n.t('presets.apply')}
      </button>
    {/snippet}
  </Modal>

  <Modal
    open={confirmRevert !== null}
    title={i18n.t('presets.revertTitle')}
    icon="restore"
    tone="warn"
    onClose={() => (confirmRevert = null)}
  >
    {#if confirmRevert}
      <p>{i18n.t('presets.revertBody', { n: confirmRevert.tweakIds.length, preset: i18n.t(`presets.preset.${confirmRevert.preset}.name`), date: formatDate(confirmRevert.createdAt, i18n.locale) })}</p>
    {/if}
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (confirmRevert = null)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void revert()}>
        <Icon name="restore" size={15} />{i18n.t('presets.revertConfirm')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(255px, 1fr));
    gap: 14px;
    align-items: stretch;
  }
  .preset {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 17px;
    overflow: hidden;
  }
  .preset::before {
    content: '';
    position: absolute;
    inset: 0 0 auto 0;
    height: 3px;
    background: linear-gradient(90deg, var(--tone, var(--accent)), transparent 85%);
    opacity: 0.85;
  }
  .preset.applied {
    border-color: rgba(var(--ok-rgb), 0.4);
  }
  .tone-magenta { --tone: #ff4fd8; --tone-rgb: 255, 79, 216; }
  .tone-green { --tone: #34d399; --tone-rgb: 52, 211, 153; }
  .tone-blue { --tone: #38bdf8; --tone-rgb: 56, 189, 248; }
  .tone-gray { --tone: #a3adc2; --tone-rgb: 163, 173, 194; }
  .preset-top {
    display: flex;
    gap: 12px;
    align-items: flex-start;
  }
  .p-icon {
    width: 44px;
    height: 44px;
    border-radius: 13px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--tone);
    background: rgba(var(--tone-rgb), 0.13);
    border: 1px solid rgba(var(--tone-rgb), 0.28);
  }
  .p-name {
    margin: 0 0 5px;
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 650;
    letter-spacing: -0.015em;
  }
  .p-desc {
    margin: 0;
    font-size: 12.8px;
    color: var(--text-dim);
    line-height: 1.5;
    flex: 1;
  }
  .p-tweaks {
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.32);
  }
  .p-tweaks-label {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-mute);
    margin-bottom: 6px;
  }
  .p-tweaks ul,
  .modal-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .p-tweaks li,
  .modal-list li {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    font-size: 12.2px;
    color: var(--text-dim);
    line-height: 1.4;
  }
  .p-tweaks li :global(svg),
  .modal-list li :global(svg) {
    margin-top: 2px;
    color: var(--tone, var(--accent));
  }
  .p-foot {
    margin-top: auto;
  }

  .result-card.has-warn {
    border-color: rgba(var(--warn-rgb), 0.35);
  }
  .result-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .result-row {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 6px 10px;
    border-radius: 8px;
    background: rgba(var(--surface-strong-rgb), 0.3);
    font-size: 12.5px;
  }
  .r-icon {
    width: 20px;
    height: 20px;
    border-radius: 6px;
    display: grid;
    place-items: center;
    flex: none;
    background: rgba(var(--ok-rgb), 0.15);
    color: var(--ok);
  }
  .result-row.fail .r-icon {
    background: rgba(var(--danger-rgb), 0.15);
    color: var(--danger);
  }
  .r-detail {
    max-width: 45%;
    font-size: 11px;
  }
  .backup-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 15px 16px;
    border-bottom: 1px solid var(--border);
  }
  .b-name {
    font-weight: 650;
    font-size: 13.5px;
  }
  .reverted-row {
    opacity: 0.62;
  }
</style>
