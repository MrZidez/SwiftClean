<script lang="ts">
  import { fly } from 'svelte/transition';
  import Icon from './Icon.svelte';
  import { toastStore } from '../stores/toast.svelte';

  const ICON: Record<string, string> = { info: 'info', success: 'check', warn: 'alert', error: 'alert', };
</script>

<div class="toasts" aria-live="polite">
  {#each toastStore.items as t (t.id)}
    <div class="toast {t.kind}" transition:fly={{ y: 14, duration: 200 }}>
      <span class="t-icon"><Icon name={ICON[t.kind] ?? 'info'} size={16} /></span>
      <span class="t-text">{t.text}</span>
      <button class="icon-btn sm" onclick={() => toastStore.dismiss(t.id)} aria-label="Dismiss"><Icon name="x" size={14} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: 18px;
    bottom: 18px;
    z-index: 300;
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: flex-end;
    pointer-events: none;
    max-width: min(440px, calc(100vw - 36px));
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px 9px 12px;
    min-height: 44px;
    border-radius: var(--radius-sm);
    background: rgba(var(--surface-strong-rgb), 0.96);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow);
    backdrop-filter: blur(18px);
    font-size: 13px;
    font-weight: 500;
    max-width: 100%;
  }
  .t-icon {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 8px;
    flex: none;
    background: rgba(var(--info-rgb), 0.16);
    color: var(--info);
  }
  .toast.success .t-icon {
    background: rgba(var(--ok-rgb), 0.16);
    color: var(--ok);
  }
  .toast.warn .t-icon {
    background: rgba(var(--warn-rgb), 0.16);
    color: var(--warn);
  }
  .toast.error .t-icon {
    background: rgba(var(--danger-rgb), 0.16);
    color: var(--danger);
  }
  .t-text {
    line-height: 1.4;
    overflow-wrap: anywhere;
  }
</style>
