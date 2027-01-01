<script lang="ts">
  import { i18n } from '../../i18n/i18n.svelte';
  import { helperStore } from '../stores/helper.svelte';
  import Icon from './Icon.svelte';

  let { textKey = 'helper.adminRequired', button = true }: { textKey?: string; button?: boolean } = $props();
</script>

<div class="admin-prompt">
  <span class="ap-icon"><Icon name="shield" size={19} /></span>
  <div class="grow">
    <strong>{i18n.t('helper.adminRequiredTitle')}</strong>
    <p>{i18n.t(textKey)}</p>
  </div>
  {#if button}
    <button type="button" class="btn primary" disabled={helperStore.starting} onclick={() => helperStore.start(true)}>
      {#if helperStore.starting}
        <span class="spinner"></span>{i18n.t('helper.starting')}
      {:else}
        <Icon name="shieldCheck" size={15} />{i18n.t('helper.grant')}
      {/if}
    </button>
  {/if}
</div>

<style>
  .admin-prompt {
    display: flex;
    align-items: center;
    gap: 13px;
    padding: 13px 15px;
    border-radius: var(--radius);
    border: 1px solid rgba(var(--warn-rgb), 0.3);
    background: linear-gradient(120deg, rgba(var(--warn-rgb), 0.1), rgba(var(--surface-rgb), 0.55));
    backdrop-filter: blur(var(--glass-blur));
  }
  .ap-icon {
    width: 38px;
    height: 38px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--warn);
    background: rgba(var(--warn-rgb), 0.14);
    border: 1px solid rgba(var(--warn-rgb), 0.28);
  }
  strong {
    display: block;
    font-size: 13.5px;
    font-weight: 650;
  }
  p {
    margin: 2px 0 0;
    font-size: 12.5px;
    color: var(--text-dim);
    line-height: 1.45;
    max-width: 760px;
  }
</style>
