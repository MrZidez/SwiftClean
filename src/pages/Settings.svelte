<script lang="ts">
  import { api } from '../lib/api';
  import { THEMES, THEME_IDS, ACCENT_SWATCHES } from '../lib/themes';
  import { formatBytes } from '../lib/format';
  import { i18n, LANG_META } from '../i18n/i18n.svelte';
  import { settingsStore } from '../lib/stores/settings.svelte';
  import { audio, TRACKS } from '../lib/stores/audio.svelte';
  import { updaterStore } from '../lib/stores/updater.svelte';
  import { toastStore } from '../lib/stores/toast.svelte';
  import type { BackdropMode, LangCode, Settings, ThemeId } from '../lib/types';
  import Icon from '../lib/components/Icon.svelte';
  import Toggle from '../lib/components/Toggle.svelte';
  import Flag from '../lib/components/Flag.svelte';
  import Modal from '../lib/components/Modal.svelte';
  import logoUrl from '../../assets/branding/logo.svg';

  let { appInfo, onOpenUpdates }: { appInfo: import('../lib/types').AppInfo | null; onOpenUpdates: () => void } = $props();

  let resetOpen = $state(false);
  const s = $derived(settingsStore.value);
  const theme = $derived(THEMES[s.theme] ?? THEMES.dark);

  function set(patch: Partial<Settings>) {
    settingsStore.update(patch);
    if ('sfx' in patch && patch.sfx !== undefined) audio.setSfxEnabled(patch.sfx);
    if ('musicVolume' in patch && patch.musicVolume !== undefined) audio.setVolume(patch.musicVolume);
  }

  function clickSfx() {
    audio.sfx('click');
  }

  function pickTheme(id: ThemeId) {
    clickSfx();
    set({ theme: id, backgroundDim: THEMES[id].defaultDim, radius: THEMES[id].radius, backdrop: THEMES[id].backdrop });
  }

  function pickLanguage(code: LangCode) {
    audio.sfx('click');
    set({ language: code });
  }

  function pickAccent(color: string | null) {
    clickSfx();
    set({ accent: color });
  }

  function onCustomAccent(e: Event) {
    set({ accent: (e.currentTarget as HTMLInputElement).value });
  }

  function onVolume(e: Event) {
    const v = Number((e.currentTarget as HTMLInputElement).value);
    set({ musicVolume: v });
  }

  async function pickTrack(id: string) {
    clickSfx();
    set({ musicTrack: id });
    await audio.setTrack(id);
  }

  async function testSound() {
    const was = audio.sfxEnabled;
    audio.setSfxEnabled(true);
    audio.sfx('notify');
    audio.setSfxEnabled(was || s.sfx);
  }

  async function checkUpdates() {
    await updaterStore.check(false);
  }

  function openData(kind: 'data' | 'logs' | 'exe') {
    void api.openExternal(kind).catch((e) => toastStore.fromError(e));
  }

  function doReset() {
    resetOpen = false;
    settingsStore.reset();
    audio.init(settingsStore.value);
    audio.sfx('toggle');
    toastStore.ok(i18n.t('toast.settingsReset'));
  }

  const BACKDROPS: BackdropMode[] = ['mica', 'acrylic', 'solid'];

  const PREVIEW_BG: Record<ThemeId, string> = {
    dark: 'linear-gradient(135deg, #0b1024, #16204a 55%, #22d3ee)',
    light: 'linear-gradient(135deg, #f6f8ff, #dbe6ff 55%, #7c3aed)',
    cyberpunk: 'linear-gradient(135deg, #12061f, #3b0a4f 50%, #ff2bd6 85%, #00f0ff)',
    minimal: 'linear-gradient(135deg, #17181b, #26282d 60%, #e2e5ec)',
    anime: 'linear-gradient(135deg, #1a0b3d, #5b21b6 45%, #ff6fb5)',
  };

  const currentAccent = $derived(s.accent ?? theme.accent);
</script>

<div class="page">
  <div class="page-head">
    <div>
      <h1 class="page-title"><Icon name="settings" size={24} />{i18n.t('settings.title')}</h1>
      <p class="page-sub">{i18n.t('settings.sub')}</p>
    </div>
  </div>

  <!-- ============================================================ Appearance -->
  <section class="card">
    <div class="card-head">
      <div>
        <h2 class="section-title"><Icon name="palette" size={18} />{i18n.t('settings.section.appearance')}</h2>
        <p class="section-sub">{i18n.t('settings.themeDesc')}</p>
      </div>
    </div>

    <div class="themes">
      {#each THEME_IDS as id (id)}
        {const t = $derived(THEMES[id])}
        <button type="button" class="theme-card {s.theme === id ? 'active' : ''}" onclick={() => pickTheme(id)} aria-pressed={s.theme === id}>
          <span class="theme-preview" style="background: {PREVIEW_BG[id]}">
            <span class="tp-side" style="background: rgba(10, 10, 18, {t.dark ? 0.55 : 0.75}); border-radius: {Math.min(8, t.radius * 0.4)}px"></span>
            <span class="tp-body">
              <span class="tp-card" style="background: rgba({t.dark ? '255,255,255' : '255,255,255'}, {t.dark ? 0.14 : 0.8}); border-radius: {Math.min(8, t.radius * 0.4)}px"></span>
              <span class="tp-accent" style="background: linear-gradient(135deg, {t.accent}, {t.accent2})"></span>
            </span>
            {#if s.theme === id}
              <span class="tp-check"><Icon name="check" size={13} stroke={2.6} /></span>
            {/if}
          </span>
          <span class="theme-name">{i18n.t(t.nameKey)}</span>
          <span class="theme-desc">{i18n.t(t.descKey)}</span>
        </button>
      {/each}
    </div>

    <div class="sub-grid">
      <div class="setting-block">
        <div class="field-label">{i18n.t('settings.accent')}</div>
        <p class="sb-desc">{i18n.t('settings.accentDesc')}</p>
        <div class="swatches">
          {#each ACCENT_SWATCHES as c (c)}
            <button
              type="button"
              class="swatch {currentAccent.toLowerCase() === c.toLowerCase() ? 'active' : ''}"
              style="background: {c}"
              aria-label={c}
              title={c}
              onclick={() => pickAccent(c.toLowerCase() === theme.accent.toLowerCase() ? null : c)}
            >
              {#if currentAccent.toLowerCase() === c.toLowerCase()}<Icon name="check" size={14} stroke={2.8} />{/if}
            </button>
          {/each}
          <label class="swatch custom" title={i18n.t('settings.accentCustom')}>
            <input type="color" value={currentAccent} oninput={onCustomAccent} aria-label={i18n.t('settings.accentCustom')} />
            <Icon name="plus" size={14} />
          </label>
        </div>
        <div class="row gap-sm wrap" style="margin-top: 10px">
          <span class="mono accent-val">{currentAccent.toUpperCase()}</span>
          {#if s.accent}
            <button type="button" class="btn sm ghost" onclick={() => pickAccent(null)}><Icon name="refresh" size={13} />{i18n.t('settings.accentReset')}</button>
          {:else}
            <span class="badge">{i18n.t('settings.themeName.' + s.theme)}</span>
          {/if}
        </div>
      </div>

      <div class="setting-block sliders">
        <div class="slider-row">
          <div class="slider-head">
            <span class="field-label">{i18n.t('settings.radius')}</span>
            <span class="slider-val">{s.radius} px</span>
          </div>
          <input class="range" type="range" min="0" max="32" step="1" value={s.radius} style="--fill: {(s.radius / 32) * 100}%" oninput={(e) => set({ radius: Number(e.currentTarget.value) })} aria-label={i18n.t('settings.radius')} />
          <p class="sb-desc">{i18n.t('settings.radiusDesc', { v: s.radius })}</p>
        </div>
        <div class="slider-row">
          <div class="slider-head">
            <span class="field-label">{i18n.t('settings.glass')}</span>
            <span class="slider-val">{s.glass}%</span>
          </div>
          <input class="range" type="range" min="0" max="100" step="5" value={s.glass} style="--fill: {s.glass}%" oninput={(e) => set({ glass: Number(e.currentTarget.value) })} aria-label={i18n.t('settings.glass')} />
          <p class="sb-desc">{i18n.t('settings.glassDesc', { v: s.glass })}</p>
        </div>
        <div class="slider-row">
          <div class="slider-head">
            <span class="field-label">{i18n.t('settings.backgroundDim')}</span>
            <span class="slider-val">{s.backgroundDim}%</span>
          </div>
          <input class="range" type="range" min="0" max="92" step="2" value={s.backgroundDim} style="--fill: {(s.backgroundDim / 92) * 100}%" oninput={(e) => set({ backgroundDim: Number(e.currentTarget.value) })} disabled={s.background !== 'theme'} aria-label={i18n.t('settings.backgroundDim')} />
          <p class="sb-desc">{i18n.t('settings.backgroundDimDesc', { v: s.backgroundDim })}</p>
        </div>
      </div>
    </div>

    <hr class="divider" />

    <div class="option-grid">
      <div class="option">
        <div class="option-head">
          <div>
            <div class="option-title">{i18n.t('settings.backdrop')}</div>
            <div class="option-desc">{i18n.t('settings.backdropDesc')}</div>
          </div>
        </div>
        <div class="seg">
          {#each BACKDROPS as b (b)}
            <button type="button" class="seg-btn {s.backdrop === b ? 'active' : ''}" onclick={() => { clickSfx(); set({ backdrop: b }); }}>{i18n.t(`settings.backdrop.${b}`)}</button>
          {/each}
        </div>
        <p class="mute tiny">{i18n.t('settings.backdropTip')}</p>
      </div>

      <div class="option">
        <div class="option-head">
          <div>
            <div class="option-title">{i18n.t('settings.background')}</div>
            <div class="option-desc">{i18n.t('settings.backgroundDesc')}</div>
          </div>
        </div>
        <div class="seg">
          {#each ['theme', 'none'] as b (b)}
            <button type="button" class="seg-btn {s.background === b ? 'active' : ''}" onclick={() => { clickSfx(); set({ background: b as 'theme' | 'none' }); }}>{i18n.t(`settings.background.${b}`)}</button>
          {/each}
        </div>
      </div>

      <div class="option toggle-opt">
        <div>
          <div class="option-title">{i18n.t('settings.reducedMotion')}</div>
          <div class="option-desc">{i18n.t('settings.reducedMotionDesc')}</div>
        </div>
        <Toggle checked={s.reducedMotion} label={i18n.t('settings.reducedMotion')} onChange={(v) => set({ reducedMotion: v })} />
      </div>
    </div>
  </section>

  <!-- ============================================================ Language -->
  <section class="card">
    <div class="card-head">
      <div>
        <h2 class="section-title"><Icon name="globe" size={18} />{i18n.t('settings.section.language')}</h2>
        <p class="section-sub">{i18n.t('settings.languageDesc')}</p>
      </div>
    </div>
    <div class="langs">
      {#each LANG_META as m (m.code)}
        <button type="button" class="lang-card {s.language === m.code ? 'active' : ''}" onclick={() => pickLanguage(m.code)} aria-pressed={s.language === m.code}>
          <Flag code={m.code} height={22} />
          <span class="lang-native">{m.native}</span>
          <span class="lang-eng">{m.english}</span>
          {#if s.language === m.code}<span class="lang-check"><Icon name="check" size={13} stroke={2.6} /></span>{/if}
        </button>
      {/each}
    </div>
  </section>

  <!-- ============================================================ Audio -->
  <section class="card">
    <div class="card-head">
      <div>
        <h2 class="section-title"><Icon name="music" size={18} />{i18n.t('settings.section.audio')}</h2>
      </div>
    </div>
    <div class="toggle-list">
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.sfx')}</div>
          <div class="option-desc">{i18n.t('settings.sfxDesc')}</div>
        </div>
        <button type="button" class="btn sm" onclick={() => void testSound()}><Icon name="volume" size={14} />{i18n.t('settings.testSfx')}</button>
        <Toggle checked={s.sfx} label={i18n.t('settings.sfx')} onChange={(v) => { set({ sfx: v }); if (v) audio.sfx('toggle'); }} />
      </div>
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.musicAutoplay')}</div>
          <div class="option-desc">{i18n.t('settings.musicAutoplayDesc')}</div>
        </div>
        <Toggle checked={s.musicAutoplay} label={i18n.t('settings.musicAutoplay')} onChange={(v) => set({ musicAutoplay: v })} />
      </div>
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.musicVolume')}</div>
          <div class="option-desc">{i18n.t('settings.musicVolumeDesc')}</div>
        </div>
        <div class="inline-slider">
          <input class="range" type="range" min="0" max="1" step="0.01" value={s.musicVolume} style="--fill: {Math.round(s.musicVolume * 100)}%" oninput={onVolume} aria-label={i18n.t('settings.musicVolume')} />
          <span class="slider-val">{Math.round(s.musicVolume * 100)}%</span>
        </div>
      </div>
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.musicTrack')}</div>
          <div class="option-desc">{i18n.t('settings.musicTrackDesc')}</div>
        </div>
        <div class="seg">
          {#each TRACKS as t (t.id)}
            <button type="button" class="seg-btn {s.musicTrack === t.id ? 'active' : ''}" onclick={() => void pickTrack(t.id)}>{i18n.t(t.titleKey)}</button>
          {/each}
        </div>
      </div>
    </div>
  </section>

  <!-- ============================================================ Behavior -->
  <section class="card">
    <div class="card-head">
      <div>
        <h2 class="section-title"><Icon name="presets" size={18} />{i18n.t('settings.section.behavior')}</h2>
      </div>
    </div>
    <div class="toggle-list">
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.restoreBeforeClean')}</div>
          <div class="option-desc">{i18n.t('settings.restoreBeforeCleanDesc')}</div>
        </div>
        <Toggle checked={s.restorePointBeforeClean} label={i18n.t('settings.restorePointBeforeClean')} onChange={(v) => set({ restorePointBeforeClean: v })} />
      </div>
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.autoCheckUpdates')}</div>
          <div class="option-desc">{i18n.t('settings.autoCheckUpdatesDesc')}</div>
        </div>
        <Toggle checked={s.autoCheckUpdates} label={i18n.t('settings.autoCheckUpdates')} onChange={(v) => set({ autoCheckUpdates: v })} />
      </div>
      <div class="toggle-row">
        <div class="grow">
          <div class="option-title">{i18n.t('settings.consoleOpen')}</div>
          <div class="option-desc">{i18n.t('settings.consoleOpenDesc')}</div>
        </div>
        <Toggle checked={s.consoleOpen} label={i18n.t('settings.consoleOpen')} onChange={(v) => set({ consoleOpen: v })} />
      </div>
    </div>
  </section>

  <!-- ============================================================ Data -->
  <section class="card">
    <div class="card-head">
      <div>
        <h2 class="section-title"><Icon name="folder" size={18} />{i18n.t('settings.section.data')}</h2>
        <p class="section-sub">{i18n.t('settings.dataDesc')}</p>
      </div>
    </div>
    <div class="data-list">
      <div class="data-row">
        <span class="data-k">{i18n.t('settings.dataDir')}</span>
        <span class="mono data-v ellipsis" title={appInfo?.dataDir ?? ''}>{appInfo?.dataDir ?? '—'}</span>
        <button type="button" class="btn sm" onclick={() => openData('data')} disabled={!appInfo}><Icon name="folderOpen" size={14} />{i18n.t('common.open')}</button>
      </div>
      <div class="data-row">
        <span class="data-k">{i18n.t('settings.logDir')}</span>
        <span class="mono data-v ellipsis" title={appInfo?.logDir ?? ''}>{appInfo?.logDir ?? '—'}</span>
        <button type="button" class="btn sm" onclick={() => openData('logs')} disabled={!appInfo}><Icon name="folderOpen" size={14} />{i18n.t('common.open')}</button>
      </div>
      <div class="data-row">
        <span class="data-k">{i18n.t('settings.exeDir')}</span>
        <span class="mono data-v ellipsis" title={appInfo?.exeDir ?? ''}>{appInfo?.exeDir ?? '—'}</span>
        <button type="button" class="btn sm" onclick={() => openData('exe')} disabled={!appInfo}><Icon name="folderOpen" size={14} />{i18n.t('common.open')}</button>
      </div>
    </div>
  </section>

  <!-- ============================================================ Updates -->
  <section class="card">
    <div class="card-head">
      <div>
        <h2 class="section-title"><Icon name="download" size={18} />{i18n.t('settings.section.updates')}</h2>
        <p class="section-sub">{i18n.t('settings.updatesDesc')}</p>
      </div>
      <div class="row gap-sm">
        <button type="button" class="btn" onclick={() => void checkUpdates()} disabled={updaterStore.checking}>
          {#if updaterStore.checking}<span class="spinner"></span>{:else}<Icon name="refresh" size={15} />{/if}
          {updaterStore.checking ? i18n.t('updates.checking') : i18n.t('updates.check')}
        </button>
        {#if updaterStore.info?.hasUpdate}
          <button type="button" class="btn primary" onclick={onOpenUpdates}><Icon name="download" size={15} />{i18n.t('updates.install')}</button>
        {/if}
      </div>
    </div>
    <div class="update-status">
      <div class="us-item">
        <span class="data-k">{i18n.t('updates.current')}</span>
        <span class="us-v">SwiftClean {appInfo?.version ?? updaterStore.info?.currentVersion ?? '—'}</span>
      </div>
      {#if updaterStore.info}
        <div class="us-item">
          <span class="data-k">{i18n.t('updates.latest')}</span>
          <span class="us-v">
            {#if updaterStore.info.error}
              <span class="warn-text">{i18n.t('updates.failed')}: {updaterStore.info.error}</span>
            {:else if updaterStore.info.hasUpdate}
              <span class="accent-text">v{updaterStore.info.latestVersion}</span>
            {:else}
              <span class="ok-text">{i18n.t('updates.upToDate')}</span>
            {/if}
          </span>
        </div>
      {/if}
    </div>
  </section>

  <!-- ============================================================ About -->
  <section class="card about-card">
    <div class="about-top">
      <img class="about-logo" src={logoUrl} alt="SwiftClean" draggable="false" />
      <div class="grow">
        <h2 class="about-name">SwiftClean <span class="about-ver">v{appInfo?.version ?? updaterStore.info?.currentVersion ?? '—'}</span></h2>
        <p class="about-desc">{i18n.t('settings.aboutDesc')}</p>
        <div class="badges-row">
          <span class="badge accent">GPL-3.0-or-later</span>
          <span class="badge">Tauri 2</span>
          <span class="badge">Rust</span>
          <span class="badge">Svelte 5</span>
          <span class="badge">TypeScript</span>
        </div>
      </div>
      <button type="button" class="btn" onclick={() => void api.openExternal('https://github.com/MrZidez/SwiftClean').catch(() => undefined)}>
        <Icon name="star" size={15} />{i18n.t('settings.openGithub')}
      </button>
    </div>
    <dl class="kv about-kv">
      <dt>{i18n.t('settings.aboutAuthor')}</dt>
      <dd>MrZidez · <a href="https://github.com/MrZidez" onclick={(e) => { e.preventDefault(); void api.openExternal('https://github.com/MrZidez').catch(() => undefined); }}>github.com/MrZidez</a></dd>
      <dt>{i18n.t('settings.aboutLicense')}</dt>
      <dd>GNU General Public License v3.0 or later</dd>
      <dt>{i18n.t('settings.aboutRepo')}</dt>
      <dd><a href="https://github.com/MrZidez/SwiftClean" onclick={(e) => { e.preventDefault(); void api.openExternal('https://github.com/MrZidez/SwiftClean').catch(() => undefined); }}>github.com/MrZidez/SwiftClean</a></dd>
      <dt>{i18n.t('settings.aboutTech')}</dt>
      <dd>{i18n.t('settings.aboutTechValue')}</dd>
      {#if appInfo}
        <dt>{i18n.t('dashboard.os')}</dt>
        <dd>{appInfo.osName} (build {appInfo.osBuild})</dd>
      {/if}
    </dl>
  </section>

  <!-- ============================================================ Reset -->
  <section class="card danger-zone">
    <div class="row gap between wrap">
      <div class="grow">
        <h2 class="section-title"><Icon name="restore" size={18} />{i18n.t('settings.reset')}</h2>
        <p class="section-sub">{i18n.t('settings.resetDesc')}</p>
      </div>
      <button type="button" class="btn danger" onclick={() => { resetOpen = true; clickSfx(); }}><Icon name="restore" size={15} />{i18n.t('settings.reset')}</button>
    </div>
  </section>

  <Modal open={resetOpen} title={i18n.t('settings.resetTitle')} icon="restore" tone="danger" size="sm" onClose={() => (resetOpen = false)}>
    <p>{i18n.t('settings.resetBody')}</p>
    {#snippet footer()}
      <button type="button" class="btn ghost" onclick={() => (resetOpen = false)}>{i18n.t('common.cancel')}</button>
      <button type="button" class="btn danger solid" onclick={doReset}><Icon name="restore" size={15} />{i18n.t('settings.resetConfirm')}</button>
    {/snippet}
  </Modal>
</div>

<style>
  .themes {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(165px, 1fr));
    gap: 11px;
  }
  .theme-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    padding: 9px 9px 11px;
    border-radius: var(--radius-sm);
    border: 1.5px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.32);
    color: var(--text);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    transition: border-color 0.16s ease, transform 0.14s ease, background 0.16s ease;
  }
  .theme-card:hover {
    transform: translateY(-2px);
    border-color: var(--border-strong);
  }
  .theme-card.active {
    border-color: var(--accent);
    background: rgba(var(--accent-rgb), 0.08);
    box-shadow: 0 0 0 3px rgba(var(--accent-rgb), 0.14);
  }
  .theme-preview {
    position: relative;
    display: flex;
    gap: 5px;
    width: 100%;
    height: 74px;
    padding: 8px;
    border-radius: 9px;
    overflow: hidden;
    margin-bottom: 6px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.09);
  }
  .tp-side {
    width: 22%;
    height: 100%;
    display: block;
  }
  .tp-body {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .tp-card {
    flex: 1;
    display: block;
  }
  .tp-accent {
    height: 12px;
    width: 62%;
    border-radius: 4px;
    display: block;
  }
  .tp-check {
    position: absolute;
    right: 6px;
    top: 6px;
    width: 21px;
    height: 21px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--accent);
    color: var(--accent-text);
    box-shadow: 0 3px 8px rgba(0, 0, 0, 0.35);
  }
  .theme-name {
    font-size: 13.5px;
    font-weight: 650;
    padding: 0 2px;
  }
  .theme-desc {
    font-size: 11.5px;
    color: var(--text-dim);
    line-height: 1.4;
    padding: 0 2px;
  }

  .sub-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr);
    gap: 22px;
    margin-top: 20px;
  }
  @media (max-width: 980px) {
    .sub-grid {
      grid-template-columns: 1fr;
    }
  }
  .sb-desc {
    margin: 0 0 9px;
    font-size: 12px;
    color: var(--text-dim);
    line-height: 1.45;
  }
  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .swatch {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: 2px solid transparent;
    display: grid;
    place-items: center;
    color: #0a0c14;
    cursor: pointer;
    padding: 0;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22), 0 2px 6px rgba(0, 0, 0, 0.25);
    transition: transform 0.12s ease, box-shadow 0.12s ease;
  }
  .swatch:hover {
    transform: scale(1.1);
  }
  .swatch.active {
    box-shadow: 0 0 0 2px var(--surface-rgb), 0 0 0 4px var(--accent), 0 2px 6px rgba(0, 0, 0, 0.25);
  }
  .swatch.custom {
    position: relative;
    background: conic-gradient(#f43f5e, #f59e0b, #22c55e, #22d3ee, #6366f1, #ec4899, #f43f5e);
    color: #fff;
    overflow: hidden;
  }
  .swatch.custom input {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
    width: 100%;
    height: 100%;
    padding: 0;
    border: 0;
  }
  .swatch.custom :global(svg) {
    pointer-events: none;
    filter: drop-shadow(0 1px 2px rgba(0, 0, 0, 0.6));
  }
  .accent-val {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-dim);
    padding: 4px 8px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.4);
  }
  .slider-row {
    margin-bottom: 13px;
  }
  .slider-row:last-child {
    margin-bottom: 0;
  }
  .slider-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .slider-head .field-label {
    margin: 0;
  }
  .slider-val {
    font-size: 12.5px;
    font-weight: 650;
    color: var(--accent);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .slider-row .sb-desc {
    margin: 2px 0 0;
  }
  .slider-row .range {
    height: 20px;
  }

  .option-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: 18px;
    align-items: start;
  }
  .option-title {
    font-size: 13.5px;
    font-weight: 650;
  }
  .option-desc {
    font-size: 12px;
    color: var(--text-dim);
    line-height: 1.45;
    margin-top: 2px;
  }
  .option .seg {
    margin-top: 9px;
  }
  .tiny {
    font-size: 11.5px;
    margin: 8px 0 0;
    line-height: 1.45;
  }
  .toggle-opt {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 13px 14px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.3);
  }

  .seg {
    display: inline-flex;
    padding: 3px;
    gap: 3px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.4);
  }
  .seg-btn {
    height: 30px;
    padding: 0 13px;
    border-radius: calc(var(--radius-sm) - 3px);
    border: 0;
    background: transparent;
    color: var(--text-dim);
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.14s ease, color 0.14s ease;
  }
  .seg-btn:hover {
    color: var(--text);
  }
  .seg-btn.active {
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: var(--accent-text);
    box-shadow: 0 4px 12px rgba(var(--accent-rgb), 0.25);
  }

  .langs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 9px;
  }
  .lang-card {
    position: relative;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 50px;
    padding: 0 12px;
    border-radius: var(--radius-sm);
    border: 1.5px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.32);
    color: var(--text);
    font-family: inherit;
    cursor: pointer;
    text-align: left;
    transition: border-color 0.15s ease, background 0.15s ease, transform 0.12s ease;
  }
  .lang-card:hover {
    border-color: var(--border-strong);
    transform: translateY(-1px);
  }
  .lang-card.active {
    border-color: var(--accent);
    background: rgba(var(--accent-rgb), 0.09);
  }
  .lang-native {
    font-size: 13.5px;
    font-weight: 650;
    white-space: nowrap;
  }
  .lang-eng {
    font-size: 11px;
    color: var(--text-mute);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
    text-align: right;
  }
  .lang-check {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    flex: none;
    background: var(--accent);
    color: var(--accent-text);
  }

  .toggle-list {
    display: flex;
    flex-direction: column;
  }
  .toggle-row {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 13px 0;
    border-bottom: 1px solid var(--border);
    flex-wrap: wrap;
  }
  .toggle-row:first-child {
    padding-top: 0;
  }
  .toggle-row:last-child {
    border-bottom: 0;
    padding-bottom: 0;
  }
  .inline-slider {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 220px;
    max-width: 100%;
  }
  .inline-slider .range {
    flex: 1;
  }

  .data-list {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .data-row {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 9px 12px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    background: rgba(var(--surface-strong-rgb), 0.3);
  }
  .data-k {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.07em;
    text-transform: uppercase;
    color: var(--text-mute);
    flex: none;
    width: 150px;
  }
  .data-v {
    flex: 1;
    font-size: 12px;
    color: var(--text-dim);
  }

  .update-status {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 28px;
  }
  .us-item {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }
  .us-item .data-k {
    width: auto;
  }
  .us-v {
    font-size: 13px;
    font-weight: 600;
  }
  .ok-text {
    color: var(--ok);
  }
  .accent-text {
    color: var(--accent);
  }
  .warn-text {
    color: var(--warn);
    font-weight: 500;
    font-size: 12.5px;
  }

  .about-top {
    display: flex;
    align-items: center;
    gap: 16px;
    flex-wrap: wrap;
  }
  .about-logo {
    width: 64px;
    height: 64px;
    border-radius: 18px;
    flex: none;
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.32);
  }
  .about-name {
    margin: 0;
    font-family: var(--font-display);
    font-size: 21px;
    font-weight: 650;
    letter-spacing: -0.02em;
  }
  .about-ver {
    font-size: 12px;
    font-weight: 650;
    color: var(--text-mute);
    vertical-align: middle;
    margin-left: 4px;
  }
  .about-desc {
    margin: 3px 0 8px;
    font-size: 12.8px;
    color: var(--text-dim);
    line-height: 1.5;
    max-width: 720px;
  }
  .badges-row {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .about-kv {
    margin-top: 16px;
    padding-top: 14px;
    border-top: 1px solid var(--border);
    grid-template-columns: 160px 1fr;
  }
  .danger-zone {
    border-color: rgba(var(--danger-rgb), 0.24);
  }
</style>
