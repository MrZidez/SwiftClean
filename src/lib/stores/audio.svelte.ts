import type { Settings } from '../types';

import lofiUrl from '../../../assets/audio/ambient-lofi.mp3';
import focusUrl from '../../../assets/audio/ambient-focus.mp3';
import clickUrl from '../../../assets/audio/ui-click.wav';
import toggleUrl from '../../../assets/audio/ui-toggle.wav';
import successUrl from '../../../assets/audio/ui-success.wav';
import errorUrl from '../../../assets/audio/ui-error.wav';
import notifyUrl from '../../../assets/audio/ui-notify.wav';

export interface Track {
  id: string;
  titleKey: string;
  artistKey: string;
  url: string;
}

export const TRACKS: Track[] = [
  { id: 'lofi', titleKey: 'audio.track.lofi', artistKey: 'audio.artist.lofi', url: lofiUrl },
  { id: 'focus', titleKey: 'audio.track.focus', artistKey: 'audio.artist.focus', url: focusUrl },
];

export type SfxName = 'click' | 'toggle' | 'success' | 'error' | 'notify';

const SFX_URLS: Record<SfxName, string> = {
  click: clickUrl,
  toggle: toggleUrl,
  success: successUrl,
  error: errorUrl,
  notify: notifyUrl,
};

class AudioManager {
  playing = $state(false);
  trackIndex = $state(0);
  volume = $state(0.35);
  sfxEnabled = $state(true);

  private el: HTMLAudioElement | null = null;
  private sfxCache = new Map<SfxName, HTMLAudioElement>();

  get track(): Track {
    return TRACKS[this.trackIndex] ?? TRACKS[0];
  }

  init(settings: Settings): void {
    const idx = TRACKS.findIndex((t) => t.id === settings.musicTrack);
    this.trackIndex = idx >= 0 ? idx : 0;
    this.volume = Math.min(1, Math.max(0, settings.musicVolume));
    this.sfxEnabled = settings.sfx;
    if (this.el) {
      this.el.volume = this.volume;
    }
  }

  private ensure(): HTMLAudioElement {
    if (!this.el) {
      const el = new Audio(TRACKS[this.trackIndex]?.url ?? '');
      el.loop = true;
      el.preload = 'auto';
      el.volume = this.volume;
      el.addEventListener('play', () => (this.playing = true));
      el.addEventListener('pause', () => (this.playing = false));
      el.addEventListener('error', () => (this.playing = false));
      this.el = el;
    }
    return this.el;
  }

  async play(): Promise<void> {
    const el = this.ensure();
    try {
      await el.play();
    } catch {
      this.playing = false;
    }
  }

  pause(): void {
    this.el?.pause();
    this.playing = false;
  }

  async toggle(): Promise<void> {
    if (this.playing) this.pause();
    else await this.play();
  }

  async setTrack(id: string): Promise<void> {
    const idx = TRACKS.findIndex((t) => t.id === id);
    if (idx < 0 || idx === this.trackIndex) return;
    const wasPlaying = this.playing;
    this.trackIndex = idx;
    if (this.el) {
      this.el.pause();
      this.el.src = TRACKS[idx].url;
      this.el.load();
    }
    this.playing = false;
    if (wasPlaying) await this.play();
  }

  async next(): Promise<void> {
    const next = TRACKS[(this.trackIndex + 1) % TRACKS.length];
    await this.setTrack(next.id);
  }

  setVolume(v: number): void {
    this.volume = Math.min(1, Math.max(0, v));
    if (this.el) this.el.volume = this.volume;
  }

  setSfxEnabled(on: boolean): void {
    this.sfxEnabled = on;
  }

  sfx(name: SfxName): void {
    if (!this.sfxEnabled) return;
    try {
      let base = this.sfxCache.get(name);
      if (!base) {
        base = new Audio(SFX_URLS[name]);
        base.preload = 'auto';
        base.volume = 0.55;
        this.sfxCache.set(name, base);
      }
      const node = base.cloneNode(true) as HTMLAudioElement;
      node.volume = 0.55;
      void node.play().catch(() => {
        /* autoplay policy — ignore */
      });
    } catch {
      /* ignore */
    }
  }
}

export const audio = new AudioManager();
