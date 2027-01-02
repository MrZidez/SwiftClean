<script lang="ts">
  import { onMount } from 'svelte';
  import { priv } from '../lib/api';
  import { formatDate } from '../lib/format';
  import { i18n } from '../i18n/i18n.svelte';
  import { helperStore } from '../lib/stores/helper.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import { audio } from '../lib/stores/audio.svelte';
  import type { LicenseInfo } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import AdminPrompt from '../lib/components/AdminPrompt.svelte';

  let info = $state<LicenseInfo | null>(null);
  let loading = $state(false);
  let loaded = $state(false);
  let working = $state<string | null>(null);
  let keyInput = $state('');
  let output = $state('');
  let outputTitle = $state('');
  let lastHelper = helperStore.active;

  async function load() {
    if (!helperStore.active) {
      info = null;
      loaded = false;
      return;
    }
    loading = true;
    const res = await helperStore.runPrivileged(() => priv.licenseStatus());
    if (res) {
      info = res;
      loaded = true;
    }
    loading = false;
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

  function stateKey(status: number): string {
    return [0, 1, 2, 3, 4, 5, 6].includes(status) ? `license.state.${status}` : 'license.state.other';
  }

  function stateClass(status: number): string {
    if (status === 1) return 'ok';
    if (status === 0) return 'danger';
    return 'warn';
  }

  function onKeyInput(e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const raw = el.value.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 25);
    const parts: string[] = [];
    for (let i = 0; i < raw.length; i += 5) parts.push(raw.slice(i, i + 5));
    keyInput = parts.join('-');
  }

  const keyValid = $derived(/^[A-Z0-9]{5}(-[A-Z0-9]{5}){4}$/.test(keyInput.trim().toUpperCase()));

  async function installKey() {
    if (working) return;
    const k = keyInput.trim().toUpperCase();
    if (!/^[A-Z0-9]{5}(-[A-Z0-9]{5}){4}$/.test(k)) {
      toastStore.error(i18n.t('err.invalid_key'));
      audio.sfx('error');
      return;
    }
    working = 'install';
    try {
      const res = await helperStore.run(() => priv.licenseInstallKey(k));
      output = res.output;
      outputTitle = 'slmgr.vbs /ipk';
      if (res.ok) {
        toastStore.ok(i18n.t('toast.keyInstalled'));
        keyInput = '';
        audio.sfx('success');
      } else {
        toastStore.error(i18n.t('err.install_key_failed'));
        audio.sfx('error');
      }
      info = await helperStore.run(() => priv.licenseStatus());
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      working = null;
    }
  }

  async function runCommand(kind: 'activate' | 'detail') {
    if (working) return;
    working = kind;
    try {
      if (kind === 'activate') {
        const res = await helperStore.run(() => priv.licenseActivate());
        output = res.output;
        outputTitle = 'slmgr.vbs /ato';
        if (res.ok) {
          toastStore.ok(i18n.t('toast.activated'));
          audio.sfx('success');
        } else {
          toastStore.error(i18n.t('err.activation_failed'));
          audio.sfx('error');
        }
      } else {
        const res = await helperStore.run(() => priv.licenseDetail());
        output = res.output;
        outputTitle = 'slmgr.vbs /dlv';
        audio.sfx('click');
      }
      info = await helperStore.run(() => priv.licenseStatus());
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      working = null;
    }
  }

  async function runHwid() {
    if (working) return;
    working = 'hwid';
    try {
      const res = await helperStore.run(() => priv.licenseHwid());
      output = res.output;
      outputTitle = 'HWID';
      if (res.ok) {
        toastStore.ok(i18n.t('toast.hwidActivated'));
        audio.sfx('success');
      } else {
        toastStore.error(res.output.includes('not supported') ? i18n.t('err.hwidUnsupported') : i18n.t('err.hwidFailed'));
        audio.sfx('error');
      }
      info = await helperStore.run(() => priv.licenseStatus());
    } catch (e) {
      helperStore.handleError(e);
      audio.sfx('error');
    } finally {
      working = null;
    }
  }

  async function openSlui() {
    await helperStore.runPrivileged(() => priv.licenseOpenSlui());
  }

  async function copyOutput() {
    try {
      await navigator.clipboard.writeText(output);
      toastStore.ok(i18n.t('toast.copied'));
    } catch {
      toastStore.error(i18n.t('toast.copyFailed'));
    }
  }
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="key" size={24} />{i18n.t('license.title')}</h1>
      <p class="page-sub">{i18n.t('license.sub')}</p>
    </div>
    <div class="head-actions">
      <button type="button" class="btn" onclick={() => void openSlui()} disabled={!helperStore.active || working !== null}>
        <Icon name="external" size={15} />{i18n.t('license.openSlui')}
      </button>
      <button type="button" class="btn" onclick={() => { audio.sfx('click'); void load(); }} disabled={loading || !helperStore.active}>
        {#if loading}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
        {i18n.t('license.refresh')}
      </button>
    </div>
  </div>

  {#if !helperStore.active && !helperStore.starting}
    <AdminPrompt textKey="license.needHelper" />
  {/if}

  {#if info}
    <div class="lic-grid">
      <section class="card status-card state-{stateClass(info.status)}">
        <div class="row gap">
          <span class="lic-icon state-{stateClass(info.status)}"><Icon name={info.status === 1 ? 'shieldCheck' : 'key'} size={24} /></span>
          <div class="grow">
            <div class="lbl">{i18n.t('license.status')}</div>
            <div class="state-text">{i18n.t(stateKey(info.status))}</div>
            <div class="muted" style="font-size: 12.5px; margin-top: 2px">
              {info.name || i18n.t('license.noProduct')}{info.description ? ` · ${info.description}` : ''}
            </div>
          </div>
          <span class="badge {stateClass(info.status)} big">{i18n.t(stateKey(info.status))}</span>
        </div>

        <dl class="kv lic-kv">
          <dt>{i18n.t('license.name')}</dt>
          <dd>{info.name || '—'}</dd>
          <dt>{i18n.t('license.desc')}</dt>
          <dd>{info.description || '—'}</dd>
          <dt>{i18n.t('license.type')}</dt>
          <dd>{info.licenseType || '—'}</dd>
          <dt>{i18n.t('license.partialKey')}</dt>
          <dd class="mono">{info.partialKey || '—'}</dd>
          <dt>{i18n.t('license.grace')}</dt>
          <dd>{info.graceRemaining > 0 ? i18n.t('license.graceMinutes', { n: info.graceRemaining }) : '—'}</dd>
          <dt>{i18n.t('license.evalEnd')}</dt>
          <dd>{info.evaluationEnd ? formatDate(info.evaluationEnd, i18n.locale) : '—'}</dd>
          <dt>{i18n.t('license.kms')}</dt>
          <dd>
            {#if info.hasKms}
              {i18n.t('license.kmsActive')}{info.kmsMachine ? ` · ${info.kmsMachine}` : ''}
            {:else}
              {i18n.t('common.none')}
            {/if}
          </dd>
        </dl>
      </section>

      <div class="action-col">
        <section class="card">
          <h2 class="section-title"><Icon name="key" size={17} />{i18n.t('license.install')}</h2>
          <p class="section-sub" style="margin-bottom: 12px">{i18n.t('license.installDesc')}</p>
          <label class="field-label" for="lic-key">{i18n.t('license.keyLabel')}</label>
          <input
            id="lic-key"
            class="input mono key-input"
            type="text"
            value={keyInput}
            oninput={onKeyInput}
            placeholder={i18n.t('license.keyPlaceholder')}
            spellcheck="false"
            autocomplete="off"
            maxlength="29"
            disabled={working !== null || !helperStore.active}
            onkeydown={(e) => { if (e.key === 'Enter') void installKey(); }}
          />
          <button type="button" class="btn primary block" style="margin-top: 11px" onclick={() => void installKey()} disabled={!keyValid || working !== null || !helperStore.active}>
            {#if working === 'install'}<span class="spinner"></span>{:else}<Icon name="key" size={15} />{/if}
            {i18n.t('license.installBtn')}
          </button>
        </section>

        <section class="card">
          <h2 class="section-title"><Icon name="shieldCheck" size={17} />{i18n.t('license.activate')}</h2>
          <p class="section-sub" style="margin-bottom: 12px">{i18n.t('license.activateDesc')}</p>
          <div class="row gap-sm wrap">
            <button type="button" class="btn primary" onclick={() => void runCommand('activate')} disabled={working !== null || !helperStore.active}>
              {#if working === 'activate'}<span class="spinner"></span>{:else}<Icon name="shieldCheck" size={15} />{/if}
              {i18n.t('license.activateBtn')}
            </button>
            <button type="button" class="btn" onclick={() => void runCommand('detail')} disabled={working !== null || !helperStore.active}>
              {#if working === 'detail'}<span class="spinner"></span>{:else}<Icon name="list" size={14} />{/if}
              {i18n.t('license.detailBtn')}
            </button>
          </div>
          <p class="mute" style="font-size: 12px; margin: 10px 0 0">{i18n.t('license.detailDesc')}</p>
        </section>

        <section class="card">
          <h2 class="section-title"><Icon name="shieldCheck" size={17} />{i18n.t('license.hwidTitle')}</h2>
          <p class="section-sub" style="margin-bottom: 12px">{i18n.t('license.hwidDesc')}</p>
          <button type="button" class="btn primary" onclick={() => void runHwid()} disabled={working !== null || !helperStore.active}>
            {#if working === 'hwid'}<span class="spinner"></span>{:else}<Icon name="shieldCheck" size={15} />{/if}
            {i18n.t('license.hwidBtn')}
          </button>
        </section>
      </div>
    </div>
  {:else if helperStore.active && loading}
    <section class="card"><div class="empty"><span class="spinner lg"></span><p>{i18n.t('license.working')}</p></div></section>
  {:else if helperStore.active && loaded}
    <section class="card"><EmptyState icon="key" title={i18n.t('license.noProduct')} desc={i18n.t('license.sub')} /></section>
  {:else}
    <section class="card"><EmptyState icon="key" title={i18n.t('license.title')} desc={i18n.t('license.sub')} /></section>
  {/if}

  {#if output}
    <section class="card">
      <div class="card-head">
        <div>
          <h2 class="section-title"><Icon name="terminal" size={17} />{i18n.t('license.output')} <span class="mono muted" style="font-size: 11.5px; font-weight: 500">{outputTitle}</span></h2>
        </div>
        <div class="row gap-sm">
          <button type="button" class="btn sm" onclick={() => void copyOutput()}><Icon name="copy" size={13} />{i18n.t('common.copy')}</button>
          <button type="button" class="icon-btn sm" onclick={() => (output = '')} aria-label={i18n.t('common.close')}><Icon name="x" size={15} /></button>
        </div>
      </div>
      <pre class="code-block output">{output}</pre>
    </section>
  {/if}

  <div class="notice info"><Icon name="shieldCheck" size={16} /><span>{i18n.t('license.keepNote')}</span></div>
</div>

<style>
  .lic-grid {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(300px, 1fr);
    gap: 14px;
    align-items: start;
  }
  @media (max-width: 1000px) {
    .lic-grid {
      grid-template-columns: 1fr;
    }
  }
  .status-card.state-ok {
    border-color: rgba(var(--ok-rgb), 0.35);
  }
  .status-card.state-warn {
    border-color: rgba(var(--warn-rgb), 0.35);
  }
  .status-card.state-danger {
    border-color: rgba(var(--danger-rgb), 0.35);
  }
  .lic-icon {
    width: 52px;
    height: 52px;
    border-radius: 15px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--warn);
    background: rgba(var(--warn-rgb), 0.13);
    border: 1px solid rgba(var(--warn-rgb), 0.28);
  }
  .lic-icon.state-ok {
    color: var(--ok);
    background: rgba(var(--ok-rgb), 0.13);
    border-color: rgba(var(--ok-rgb), 0.28);
  }
  .lic-icon.state-danger {
    color: var(--danger);
    background: rgba(var(--danger-rgb), 0.13);
    border-color: rgba(var(--danger-rgb), 0.28);
  }
  .lbl {
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .state-text {
    font-family: var(--font-display);
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.015em;
    line-height: 1.2;
  }
  .badge.big {
    height: 26px;
    padding: 0 11px;
    font-size: 12px;
  }
  .lic-kv {
    margin-top: 16px;
    padding-top: 14px;
    border-top: 1px solid var(--border);
    grid-template-columns: 150px 1fr;
  }
  .action-col {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .key-input {
    height: 42px;
    font-size: 15px;
    letter-spacing: 0.08em;
    text-align: center;
  }
  .output {
    max-height: 340px;
    white-space: pre-wrap;
    font-size: 12px;
    line-height: 1.55;
  }
</style>
