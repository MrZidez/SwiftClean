<script lang="ts">
  import { i18n, LANG_META } from '../../i18n/i18n.svelte';
  import { settingsStore } from '../stores/settings.svelte';
  import { audio } from '../stores/audio.svelte';
  import type { LangCode } from '../types';
  import Flag from './Flag.svelte';
  import Icon from './Icon.svelte';

  let { direction = 'up' }: { direction?: 'up' | 'down' } = $props();

  let open = $state(false);
  let root: HTMLDivElement;

  function choose(code: LangCode) {
    settingsStore.update({ language: code });
    open = false;
    audio.sfx('click');
  }

  function onWindowClick(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false;
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === 'Escape') open = false;
  }
</script>

<svelte:window onclick={onWindowClick} onkeydown={onKey} />

<div class="lang-menu" bind:this={root}>
  <button
    type="button"
    class="lang-trigger"
    aria-haspopup="menu"
    aria-expanded={open}
    aria-label={i18n.t('settings.language')}
    title={i18n.t('settings.language')}
    onclick={() => {
      audio.sfx('click');
      open = !open;
    }}
  >
    <Flag code={i18n.locale} height={15} />
    <span class="code">{i18n.locale.toUpperCase()}</span>
    <Icon name={direction === 'up' ? 'chevronUp' : 'chevronDown'} size={13} />
  </button>

  {#if open}
    <div class="lang-pop {direction}" role="menu">
      {#each LANG_META as m (m.code)}
        <button
          type="button"
          class="lang-item"
          class:active={m.code === i18n.locale}
          role="menuitem"
          onclick={() => choose(m.code)}
        >
          <Flag code={m.code} height={18} />
          <span class="native">{m.native}</span>
          <span class="english">{m.english}</span>
          {#if m.code === i18n.locale}
            <span class="check"><Icon name="check" size={14} /></span>
          {/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .lang-menu {
    position: relative;
    width: 100%;
  }
  .lang-trigger {
    width: 100%;
    height: 36px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.5);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 650;
    cursor: pointer;
    transition:
      background 0.15s ease,
      border-color 0.15s ease;
  }
  .lang-trigger:hover {
    border-color: rgba(var(--accent-rgb), 0.45);
    background: rgba(var(--surface-strong-rgb), 0.8);
  }
  .lang-trigger .code {
    letter-spacing: 0.06em;
    flex: 1;
    text-align: left;
  }
  .lang-trigger :global(svg) {
    color: var(--text-mute);
  }
  .lang-pop {
    position: absolute;
    left: 0;
    width: 252px;
    padding: 6px;
    border-radius: var(--radius);
    background: rgba(var(--surface-strong-rgb), 0.98);
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow);
    backdrop-filter: blur(24px);
    z-index: 120;
    display: flex;
    flex-direction: column;
    gap: 2px;
    animation: pop-in 0.16s ease both;
    transform-origin: bottom left;
  }
  .lang-pop.up {
    bottom: calc(100% + 8px);
  }
  .lang-pop.down {
    top: calc(100% + 8px);
  }
  .lang-item {
    display: flex;
    align-items: center;
    gap: 9px;
    height: 36px;
    padding: 0 9px;
    border-radius: calc(var(--radius-sm) - 2px);
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    cursor: pointer;
    text-align: left;
    transition: background 0.12s ease;
  }
  .lang-item:hover {
    background: rgba(255, 255, 255, var(--hover-a));
  }
  .lang-item.active {
    background: rgba(var(--accent-rgb), 0.14);
  }
  .native {
    font-weight: 600;
    flex: none;
  }
  .english {
    flex: 1;
    font-size: 11.5px;
    color: var(--text-mute);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .check {
    color: var(--accent);
    display: grid;
    place-items: center;
  }
  @keyframes pop-in {
    from {
      opacity: 0;
      transform: translateY(6px) scale(0.98);
    }
  }
</style>
