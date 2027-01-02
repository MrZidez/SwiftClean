<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    open = false,
    title = '',
    subtitle = '',
    icon = 'info',
    tone = 'accent',
    size = 'md',
    closable = true,
    onClose,
    children,
    footer,
  }: {
    open?: boolean;
    title?: string;
    subtitle?: string;
    icon?: string;
    tone?: 'accent' | 'warn' | 'danger' | 'ok';
    size?: 'sm' | 'md' | 'lg';
    closable?: boolean;
    onClose?: () => void;
    children?: Snippet;
    footer?: Snippet;
  } = $props();

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape' && open && closable) onClose?.();
  }
</script>

<svelte:window onkeydown={onKey} />

{#if open}
  <div class="overlay">
    <button class="backdrop" type="button" aria-label="Close" tabindex="-1" onclick={() => closable && onClose?.()}></button>
    <div class="modal {size}" role="dialog" aria-modal="true" aria-label={title}>
      <header class="modal-head">
        <div class="modal-icon {tone}"><Icon name={icon} size={20} /></div>
        <div class="grow">
          <h3>{title}</h3>
          {#if subtitle}<p>{subtitle}</p>{/if}
        </div>
        {#if closable}
          <button class="icon-btn sm" type="button" onclick={() => onClose?.()} aria-label="Close"><Icon name="x" size={16} /></button>
        {/if}
      </header>
      <div class="modal-body">
        {@render children?.()}
      </div>
      {#if footer}
        <footer class="modal-foot">
          {@render footer()}
        </footer>
      {/if}
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 200;
    display: grid;
    place-items: center;
    padding: 24px;
  }
  .backdrop {
    position: absolute;
    inset: 0;
    border: 0;
    padding: 0;
    background: rgba(4, 6, 14, 0.55);
    backdrop-filter: blur(6px);
    cursor: default;
    animation: fade 0.18s ease both;
  }
  :global(html[data-mode='light']) .backdrop {
    background: rgba(240, 244, 252, 0.6);
  }
  .modal {
    position: relative;
    width: min(560px, 100%);
    max-height: min(82vh, 760px);
    display: flex;
    flex-direction: column;
    background: rgba(var(--surface-strong-rgb), 0.96);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow);
    animation: pop 0.2s cubic-bezier(0.2, 0.9, 0.3, 1.1) both;
    overflow: hidden;
  }
  .modal.sm {
    width: min(430px, 100%);
  }
  .modal.lg {
    width: min(760px, 100%);
  }
  .modal-head {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 18px 18px 12px;
  }
  .modal-icon {
    width: 38px;
    height: 38px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    flex: none;
    background: rgba(var(--accent-rgb), 0.14);
    color: var(--accent);
    border: 1px solid rgba(var(--accent-rgb), 0.28);
  }
  .modal-icon.warn {
    background: rgba(var(--warn-rgb), 0.14);
    color: var(--warn);
    border-color: rgba(var(--warn-rgb), 0.3);
  }
  .modal-icon.danger {
    background: rgba(var(--danger-rgb), 0.14);
    color: var(--danger);
    border-color: rgba(var(--danger-rgb), 0.32);
  }
  .modal-icon.ok {
    background: rgba(var(--ok-rgb), 0.14);
    color: var(--ok);
    border-color: rgba(var(--ok-rgb), 0.3);
  }
  h3 {
    margin: 0;
    font-size: 16.5px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }
  .modal-head p {
    margin: 3px 0 0;
    font-size: 12.5px;
    color: var(--text-dim);
  }
  .modal-body {
    padding: 2px 18px 16px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
    font-size: 13.5px;
    line-height: 1.55;
  }
  .modal-body :global(p) {
    margin: 0;
  }
  .modal-foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 18px 16px;
    border-top: 1px solid var(--border);
    background: rgba(var(--surface-rgb), 0.5);
    flex-wrap: wrap;
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @keyframes pop {
    from {
      opacity: 0;
      transform: translateY(10px) scale(0.97);
    }
  }
</style>
