<script lang="ts">
  import { i18n } from '../../i18n/i18n.svelte';
  import { NAV_GROUPS, type PageId } from '../nav';
  import { audio } from '../stores/audio.svelte';
  import Icon from './Icon.svelte';
  import AudioPlayer from './AudioPlayer.svelte';
  import LangMenu from './LangMenu.svelte';

  let { page, onNavigate }: { page: PageId; onNavigate: (p: PageId) => void } = $props();

  function go(p: PageId) {
    audio.sfx('click');
    onNavigate(p);
  }
</script>

<aside class="sidebar">
  <nav class="nav" aria-label="Main navigation">
    {#each NAV_GROUPS as group (group.labelKey)}
      <div class="group">
        <div class="group-label">{i18n.t(group.labelKey)}</div>
        {#each group.items as item (item.id)}
          <button
            type="button"
            class="nav-item"
            class:active={page === item.id}
            onclick={() => go(item.id)}
            aria-current={page === item.id ? 'page' : undefined}
          >
            <span class="nav-icon"><Icon name={item.icon} size={17} /></span>
            <span class="nav-label">{i18n.t(item.labelKey)}</span>
          </button>
        {/each}
      </div>
    {/each}
  </nav>

  <div class="side-foot">
    <AudioPlayer />
    <LangMenu direction="up" />
    <button type="button" class="nav-item settings-item" class:active={page === 'settings'} onclick={() => go('settings')}>
      <span class="nav-icon"><Icon name="settings" size={17} /></span>
      <span class="nav-label">{i18n.t('nav.settings')}</span>
    </button>
  </div>
</aside>

<style>
  .sidebar {
    width: var(--sidebar-w);
    flex: none;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background: rgba(var(--surface-rgb), var(--sidebar-a));
    backdrop-filter: blur(var(--glass-blur)) saturate(140%);
    border-right: 1px solid var(--border);
  }
  .nav {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 10px 10px 6px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .group-label {
    padding: 4px 10px 4px;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.09em;
    text-transform: uppercase;
    color: var(--text-mute);
  }
  .nav-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 36px;
    padding: 0 10px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-dim);
    font-size: 13px;
    font-weight: 550;
    text-align: left;
    cursor: pointer;
    transition:
      background 0.14s ease,
      color 0.14s ease,
      border-color 0.14s ease;
  }
  .nav-item:hover {
    background: rgba(255, 255, 255, var(--hover-a));
    color: var(--text);
  }
  .nav-icon {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    flex: none;
    color: var(--text-mute);
    transition: color 0.14s ease;
  }
  .nav-item:hover .nav-icon {
    color: var(--text-dim);
  }
  .nav-item.active {
    background: linear-gradient(90deg, rgba(var(--accent-rgb), 0.2), rgba(var(--accent-rgb), 0.06));
    border-color: rgba(var(--accent-rgb), 0.26);
    color: var(--text);
    font-weight: 650;
  }
  .nav-item.active::before {
    content: '';
    position: absolute;
    left: -1px;
    top: 8px;
    bottom: 8px;
    width: 3px;
    border-radius: 3px;
    background: linear-gradient(var(--accent), var(--accent-2));
    box-shadow: 0 0 10px rgba(var(--accent-rgb), 0.6);
  }
  .nav-item.active .nav-icon {
    color: var(--accent);
  }
  .nav-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .side-foot {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-top: 1px solid var(--border);
  }
  .settings-item {
    margin-top: 0;
  }
</style>
