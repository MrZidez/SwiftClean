<script lang="ts">
  import { i18n } from '../../i18n/i18n.svelte';
  import { audio, TRACKS } from '../stores/audio.svelte';
  import { settingsStore } from '../stores/settings.svelte';
  import Icon from './Icon.svelte';

  async function toggle() {
    await audio.toggle();
    settingsStore.update({ musicTrack: audio.track.id });
    if (audio.playing) audio.sfx('click');
  }

  async function next() {
    await audio.next();
    settingsStore.update({ musicTrack: audio.track.id });
  }

  function onVolumeInput(e: Event) {
    audio.setVolume(Number((e.currentTarget as HTMLInputElement).value));
  }

  function onVolumeCommit() {
    settingsStore.update({ musicVolume: audio.volume });
  }
</script>

<div class="player">
  <div class="player-top">
    <div class="cover {audio.playing ? 'spin' : ''}">
      <Icon name="music" size={17} />
    </div>
    <div class="meta grow">
      <div class="title ellipsis">{i18n.t(audio.track.titleKey)}</div>
      <div class="artist ellipsis">{i18n.t(audio.track.artistKey)}</div>
    </div>
    <button
      type="button"
      class="play-btn"
      onclick={toggle}
      aria-label={audio.playing ? i18n.t('audio.pause') : i18n.t('audio.play')}
      title={audio.playing ? i18n.t('audio.pause') : i18n.t('audio.play')}
    >
      <Icon name={audio.playing ? 'pause' : 'play'} size={15} />
    </button>
    <button
      type="button"
      class="icon-btn sm"
      onclick={next}
      aria-label={i18n.t('audio.next')}
      title={i18n.t('audio.next')}
    >
      <Icon name="next" size={15} />
    </button>
  </div>
  <div class="player-bottom">
    <button
      type="button"
      class="vol-icon"
      onclick={() => audio.setVolume(audio.volume > 0 ? 0 : 0.35)}
      aria-label={i18n.t('audio.volume')}
      title={i18n.t('audio.volume')}
    >
      <Icon name={audio.volume > 0 ? 'volume' : 'volumeX'} size={15} />
    </button>
    <input
      class="range vol-range"
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={audio.volume}
      style="--fill: {Math.round(audio.volume * 100)}%"
      oninput={onVolumeInput}
      onchange={onVolumeCommit}
      aria-label={i18n.t('audio.volume')}
    />
    <span class="vol-val">{Math.round(audio.volume * 100)}%</span>
  </div>
  <div class="track-dots" aria-hidden="true">
    {#each TRACKS as t (t.id)}
      <span class="dot {t.id === audio.track.id ? 'on' : ''}"></span>
    {/each}
  </div>
</div>

<style>
  .player {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 11px;
    border-radius: var(--radius);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.42);
  }
  .player-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .cover {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    flex: none;
    color: var(--accent-text);
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    box-shadow: 0 6px 16px rgba(var(--accent-rgb), 0.25);
  }
  .cover.spin :global(svg) {
    animation: bob 1.6s ease-in-out infinite;
  }
  @keyframes bob {
    0%,
    100% {
      transform: translateY(0) rotate(-6deg);
    }
    50% {
      transform: translateY(-2px) rotate(6deg);
    }
  }
  .meta {
    line-height: 1.25;
  }
  .title {
    font-size: 12.5px;
    font-weight: 650;
  }
  .artist {
    font-size: 11px;
    color: var(--text-mute);
  }
  .play-btn {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 0;
    display: grid;
    place-items: center;
    flex: none;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: var(--accent-text);
    cursor: pointer;
    box-shadow: 0 6px 14px rgba(var(--accent-rgb), 0.28);
    transition: transform 0.12s ease;
  }
  .play-btn:hover {
    transform: scale(1.06);
  }
  .player-bottom {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .vol-icon {
    background: none;
    border: 0;
    padding: 0;
    color: var(--text-mute);
    display: grid;
    place-items: center;
    cursor: pointer;
  }
  .vol-icon:hover {
    color: var(--text);
  }
  .vol-range {
    flex: 1;
    height: 18px;
  }
  .vol-range::-webkit-slider-runnable-track {
    height: 4px;
  }
  .vol-range::-webkit-slider-thumb {
    width: 12px;
    height: 12px;
    margin-top: -4px;
    border-width: 2px;
  }
  .vol-val {
    font-size: 10.5px;
    color: var(--text-mute);
    width: 30px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .track-dots {
    display: flex;
    gap: 5px;
    justify-content: center;
  }
  .dot {
    width: 14px;
    height: 3px;
    border-radius: 3px;
    background: rgba(140, 150, 180, 0.3);
    transition: background 0.2s ease;
  }
  .dot.on {
    background: var(--accent);
  }
</style>
