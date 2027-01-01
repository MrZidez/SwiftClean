<script lang="ts">
  import { onMount } from 'svelte';
  import { priv, toApiError } from '../lib/api';
  import { formatDate } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { RestoreData, RestorePoint } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  let data = $state<RestoreData | null>(null);
  let loading = $state(false);
  let working = $state<string | null>(null);
  let createOpen = $state(false);
  let description = $state('');
  let deleteOpen = $state(false);
  let applyTarget = $state<RestorePoint | null>(null);
  let lastHelper = helperStore.active;

  async function load() {
    if (!helperStore.active) {
      data = null;
      return;
    }
    loading = true;
    try {
      data = await helperStore.run(() => priv.restoreList());
    } catch (e) {
      helperStore.handleError(e);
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

  async function run(key: string, fn: () => Promise<RestoreData>, toastMsg?: string) {
    if (working) return;
    working = key;
    try {
      data = await helperStore.run(fn);
      if (toastMsg) toastStore.ok(toastMsg);
      audio.sfx('success');
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      working = null;
    }
  }

  async function enable() {
    await run('enable', () => priv.restoreEnable(), i18n.t('toast.protectionEnabled'));
  }

  function openCreate() {
    description = '';
    createOpen = true;
    audio.sfx('click');
  }

  async function create() {
    const d = description.trim();
    if (!d) {
      toastStore.warn(i18n.t('restore.needDesc'));
      return;
    }
    createOpen = false;
    await run('create', () => priv.restoreCreate(d), i18n.t('toast.pointCreated'));
  }

  async function deleteAll() {
    deleteOpen = false;
    await run('delete', () => priv.restoreDeleteAll(), i18n.t('toast.shadowsDeleted'));
  }

  async function apply() {
    const target = applyTarget;
    if (!target) return;
    applyTarget = null;
    working = 'apply';
    try {
      await helperStore.run(() => priv.restoreApply(target.sequence));
      toastStore.info(i18n.t('toast.restoreStarted'));
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      working = null;
    }
  }

  async function openUi() {
    try {
      await helperStore.run(() => priv.restoreOpenUi());
    } catch (e) {
      helperStore.handleError(e);
    }
  }

  function typeLabel(n: number): string {
    const map: Record<number, string> = {
      0: 'install',
      1: 'uninstall',
      6: 'restore',
      12: 'modify',
      13: 'cancel',
      100: 'boot',
      101: 'scheduled',
    };
    const names: Record<string, string> = {
      install: i18n.t('restore.typeLabel', { n: 0 }),
      uninstall: i18n.t('restore.typeLabel', { n: 1 }),
      restore: i18n.t('restore.typeLabel', { n: 6 }),
      modify: i18n.t('restore.typeLabel', { n: 12 }),
      cancel: i18n.t('restore.typeLabel', { n: 13 }),
      boot: i18n.t('restore.typeLabel', { n: 100 }),
      scheduled: i18n.t('restore.typeLabel', { n: 101 }),
    };
    return names[map[n]] ?? i18n.t('restore.typeLabel', { n });
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="restore" size={24} />{i18n.t('restore.title')}</h1>
      <p class="page-sub">{i18n.t('restore.sub')}</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void load(); }} disabled={loading || !helperStore.active}>
        {#if loading}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {i18n.t('common.refresh')}
      </button>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt />
  {/if}

  {#if data}
    <div class="cards-row">
      <section class="card status-card" class:on={data.protectionEnabled}>
        <div class="row gap">
          <span class="st-icon" class:on={data.protectionEnabled}>
            <Icon name={data.protectionEnabled ? 'shieldCheck' : 'shield'} size={21} />
          </span>
          <div class="grow">
            <div class="st-label">{i18n.t('restore.status')}</div>
            <div class="st-value">
              {data.protectionEnabled
                ? i18n.t('restore.protectionOn', { drive: data.systemDrive })
                : i18n.t('restore.protectionOff', { drive: data.systemDrive })}
            </div>
            <div class="muted st-sub">{i18n.t('restore.systemDrive', { drive: data.systemDrive })}</div>
          </div>
          {#if data.protectionEnabled}
            <span class="badge ok"><Icon name="check" size={11} />{i18n.t('common.status')}</span>
          {:else}
            <button type="button" class="btn primary" onclick={() => void enable()} disabled={working !== null}>
              {#if working === 'enable'}<span class="spinner"></span>{:else}<Icon name="shieldCheck" size={15} />{/if}
              {i18n.t('restore.enable')}
            </button>
          {/if}
        </div>
      </section>

      <section class="card actions-card">
        <button type="button" class="btn primary lg" onclick={openCreate} disabled={working !== null}>
          {#if working === 'create'}<span class="spinner"></span>{:else}<Icon name="plus" size={16} />{/if}
          {i18n.t('restore.create')}
        </button>
        <button type="button" class="btn lg" onclick={() => void openUi()} disabled={working !== null}>
          <Icon name="external" size={15} />{i18n.t('restore.openUi')}
        </button>
      </section>
    </div>

    {#if !data.protectionEnabled}
      <div class="notice warn"><Icon name="alert" size={16} /><span>{i18n.t('restore.disabledNotice')}</span></div>
    {/if}

    <section class="card flush">
      <div class="table-toolbar">
        <div>
          <h2 class="section-title"><Icon name="clock" size={17} />{i18n.t('restore.points')}</h2>
          <div class="muted" style="font-size: 12px; margin-top: 2px">{i18n.t('restore.pointsCount', { n: data.points.length })}</div>
        </div>
        <div class="grow"></div>
        {#if data.points.length > 0}
          <button type="button" class="btn sm danger" onclick={() => { deleteOpen = true; audio.sfx('click'); }} disabled={working !== null}>
            {#if working === 'delete'}<span class="spinner" style="width: 12px; height: 12px"></span>{:else}<Icon name="trash" size={13} />{/if}
            {i18n.t('restore.deleteAll')}
          </button>
        {/if}
      </div>

      {#if data.points.length === 0}
        <EmptyState icon="restore" title={i18n.t('restore.empty')} desc={i18n.t('restore.emptyDesc')} />
      {:else}
        <div class="table-wrap">
          <table class="table">
            <thead>
              <tr>
                <th style="width: 90px">{i18n.t('restore.col.seq')}</th>
                <th style="width: 185px">{i18n.t('restore.col.date')}</th>
                <th>{i18n.t('restore.col.desc')}</th>
                <th style="width: 130px">{i18n.t('restore.col.type')}</th>
                <th style="width: 190px"></th>
              </tr>
            </thead>
            <tbody>
              {#each data.points as p (p.sequence)}
                <tr>
                  <td class="mono muted">#{p.sequence}</td>
                  <td class="nowrap">{formatDate(p.createdAt, i18n.locale)}</td>
                  <td class="desc-cell">{p.description || '—'}</td>
                  <td><span class="badge">{typeLabel(p.type)}</span></td>
                  <td>
                    <div class="row gap-sm" style="justify-content: flex-end">
                      <button type="button" class="btn sm primary" onclick={() => { applyTarget = p; audio.sfx('click'); }} disabled={working !== null}>
                        <Icon name="restore" size={13} />{i18n.t('restore.apply')}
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

    <div class="notice info"><Icon name="info" size={16} /><span>{i18n.t('restore.hint')} {i18n.t('restore.rebootNote')}</span></div>
  {:else if helperStore.active && loading}
    <section class="card"><div class="empty"><span class="spinner lg"></span><p>{i18n.t('common.loading')}</p></div></section>
  {:else if !helperStore.active}
    <section class="card">
      <EmptyState icon="restore" title={i18n.t('restore.title')} desc={i18n.t('restore.hint')} />
    </section>
  {/if}

  <Modal open={createOpen} title={i18n.t('restore.createTitle')} subtitle={i18n.t('restore.createDesc')} icon="plus" onClose={() => (createOpen = false)}>
    <div>
      <label class="field-label" for="rp-desc">{i18n.t('restore.descLabel')}</label>
      <input id="rp-desc" class="input" type="text" bind:value={description} placeholder={i18n.t('restore.descPlaceholder')} maxlength="120" onkeydown={(e) => { if (e.key === 'Enter') void create(); }} />
    </div>
    <div class="notice info"><Icon name="info" size={15} /><span>{i18n.t('restore.rebootNote')}</span></div>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (createOpen = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn primary" onclick={() => void create()} disabled={!description.trim()}>
        <Icon name="plus" size={15} />{i18n.t('common.create')}
      </button>
    {/snippet}
  </Modal>

  <Modal open={deleteOpen} title={i18n.t('restore.deleteAllTitle')} icon="trash" tone="danger" onClose={() => (deleteOpen = false)}>
    <p>{i18n.t('restore.deleteAllBody')}</p>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (deleteOpen = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={() => void deleteAll()}>
        <Icon name="trash" size={15} />{i18n.t('restore.deleteAllConfirm')}
      </button>
    {/snippet}
  </Modal>

  <Modal
    open={applyTarget !== null}
    title={i18n.t('restore.applyTitle')}
    subtitle={applyTarget ? `#${applyTarget.sequence}` : ''}
    icon="restore"
    tone="warn"
    onClose={() => (applyTarget = null)}
  >
    {#if applyTarget}
      <p>{i18n.t('restore.applyBody', { desc: applyTarget.description || `#${applyTarget.sequence}`, date: formatDate(applyTarget.createdAt, i18n.locale) })}</p>
    {/if}
    <div class="notice warn"><Icon name="alert" size={15} /><span>{i18n.t('restore.rebootNote')}</span></div>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (applyTarget = null)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={() => void apply()}>
        <Icon name="restore" size={15} />{i18n.t('restore.applyConfirm')}
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .cards-row {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(280px, 1fr);
    gap: 14px;
  }
  @media (max-width: 900px) {
    .cards-row {
      grid-template-columns: 1fr;
    }
  }
  .status-card {
    border-color: var(--border);
  }
  .status-card.on {
    border-color: rgba(var(--ok-rgb), 0.32);
  }
  .st-icon {
    width: 46px;
    height: 46px;
    border-radius: 14px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--warn);
    background: rgba(var(--warn-rgb), 0.13);
    border: 1px solid rgba(var(--warn-rgb), 0.28);
  }
  .st-icon.on {
    color: var(--ok);
    background: rgba(var(--ok-rgb), 0.13);
    border-color: rgba(var(--ok-rgb), 0.28);
  }
  .st-label {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .st-value {
    font-size: 15px;
    font-weight: 650;
    margin-top: 1px;
  }
  .st-sub {
    font-size: 12px;
    margin-top: 2px;
  }
  .actions-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    justify-content: center;
  }
  .table-toolbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--border);
  }
  .desc-cell {
    font-weight: 550;
  }
</style>
