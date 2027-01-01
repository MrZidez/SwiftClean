// Hand-written 24x24 stroke icon set (no external icon dependency).
// Every entry is inner SVG markup rendered inside <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">.

const dot = (cx: number, cy: number, r = 0.95) => `<circle cx="${cx}" cy="${cy}" r="${r}" fill="currentColor" stroke="none"/>`;

export const ICONS: Record<string, string> = {
  dashboard:
    '<path d="M4.2 17.8a9 9 0 1 1 15.6 0"/><path d="M12 14.2l4.4-4.6"/>' + dot(12, 14.2, 1.5),
  sparkles:
    '<path d="M11 3l1.9 5.4L18.3 10.3l-5.4 1.9L11 17.6l-1.9-5.4L3.7 10.3l5.4-1.9L11 3z"/><path d="M19 14.5l.85 2.35L22.2 17.7l-2.35.85L19 20.9l-.85-2.35L15.8 17.7l2.35-.85L19 14.5z"/>',
  disk:
    '<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M5.6 13l2.3-7.1a2 2 0 0 1 1.9-1.4h4.4a2 2 0 0 1 1.9 1.4L18.4 13"/>' +
    dot(7.2, 16.5) +
    '<path d="M11 16.5h6"/>',
  restore:
    '<path d="M3.5 12a8.5 8.5 0 1 0 2.8-6.3L3.5 8"/><path d="M3.5 3.2V8h4.8"/><path d="M12 8v4.2l2.9 1.8"/>',
  presets:
    '<path d="M4 7h9.5M18.5 7H20M4 17h1.5M10.5 17H20M4 12h4.5M13.5 12H20"/><circle cx="16" cy="7" r="2.1"/><circle cx="8" cy="17" r="2.1"/><circle cx="11" cy="12" r="2.1"/>',
  cpu:
    '<rect x="6" y="6" width="12" height="12" rx="2.2"/><path d="M9 2.8V6M15 2.8V6M9 18v3.2M15 18v3.2M2.8 9H6M2.8 15H6M18 9h3.2M18 15h3.2"/><rect x="9.6" y="9.6" width="4.8" height="4.8" rx="1"/>',
  box:
    '<path d="M20.5 8.2L12 3.5 3.5 8.2v7.6L12 20.5l8.5-4.7V8.2z"/><path d="M3.7 8.3L12 12.9l8.3-4.6M12 12.9v7.4"/>',
  trash:
    '<path d="M4 7h16M9.2 7V4.6h5.6V7M6.6 7l.9 12.1a1.8 1.8 0 0 0 1.8 1.7h5.4a1.8 1.8 0 0 0 1.8-1.7L17.4 7M10 11v6M14 11v6"/>',
  rocket:
    '<path d="M12 3.2c3.4 1.8 5.4 5.1 5.4 9.2L15 15H9l-2.4-2.6c0-4.1 2-7.4 5.4-9.2z"/><circle cx="12" cy="9.8" r="1.7"/><path d="M9.2 15.2L7 19.4l3.9-1.8M14.8 15.2l2.2 4.2-3.9-1.8"/>',
  key:
    '<circle cx="8" cy="15.5" r="4"/><path d="M10.9 12.6L20 3.5M16.8 6.7l2.8 2.8M13.8 9.7l2.5 2.5"/>',
  settings:
    '<circle cx="12" cy="12" r="3.1"/><path d="M19.4 14.6a1.6 1.6 0 0 0 .32 1.77l.06.06a2 2 0 1 1-2.83 2.82l-.06-.06a1.6 1.6 0 0 0-1.77-.32 1.6 1.6 0 0 0-.97 1.47V21a2 2 0 1 1-4 0v-.1a1.6 1.6 0 0 0-1.05-1.46 1.6 1.6 0 0 0-1.77.32l-.06.06a2 2 0 1 1-2.82-2.82l.06-.06a1.6 1.6 0 0 0 .32-1.77 1.6 1.6 0 0 0-1.47-.97H3a2 2 0 1 1 0-4h.1a1.6 1.6 0 0 0 1.46-1.05 1.6 1.6 0 0 0-.32-1.77l-.06-.06a2 2 0 1 1 2.82-2.82l.06.06a1.6 1.6 0 0 0 1.77.32h.08a1.6 1.6 0 0 0 .97-1.47V3a2 2 0 1 1 4 0v.1a1.6 1.6 0 0 0 .97 1.47 1.6 1.6 0 0 0 1.77-.32l.06-.06a2 2 0 1 1 2.82 2.82l-.06.06a1.6 1.6 0 0 0-.32 1.77v.08a1.6 1.6 0 0 0 1.47.97H21a2 2 0 1 1 0 4h-.1a1.6 1.6 0 0 0-1.5.97z"/>',
  terminal: '<path d="M4.2 17.2l5.8-5.2-5.8-5.2M12 19.2h7.8"/>',
  shield: '<path d="M12 3l7.4 2.9v5.6c0 4.4-2.9 8.1-7.4 9.6-4.5-1.5-7.4-5.2-7.4-9.6V5.9L12 3z"/>',
  shieldCheck:
    '<path d="M12 3l7.4 2.9v5.6c0 4.4-2.9 8.1-7.4 9.6-4.5-1.5-7.4-5.2-7.4-9.6V5.9L12 3z"/><path d="M8.8 12.1l2.3 2.3 4.2-4.5"/>',
  check: '<path d="M5 12.6l4.6 4.6L19.2 7.4"/>',
  x: '<path d="M6 6l12 12M18 6L6 18"/>',
  chevronDown: '<path d="M6 9.2l6 6 6-6"/>',
  chevronRight: '<path d="M9.2 6l6 6-6 6"/>',
  chevronUp: '<path d="M6 14.8l6-6 6 6"/>',
  alert:
    '<path d="M12 3.6L2.9 19.1a1 1 0 0 0 .86 1.5h16.5a1 1 0 0 0 .86-1.5L13 3.6a1.15 1.15 0 0 0-2 0z"/><path d="M12 9.6v4.4"/>' +
    dot(12, 17.2),
  info: '<circle cx="12" cy="12" r="8.8"/><path d="M12 11v5.4"/>' + dot(12, 7.9),
  search: '<circle cx="11" cy="11" r="6.4"/><path d="M15.8 15.8l4.6 4.6"/>',
  refresh: '<path d="M20.4 12a8.4 8.4 0 1 1-2.5-6l2.5 2.6"/><path d="M20.4 3.6v5h-5"/>',
  download: '<path d="M12 3.6v11M7.6 10.6L12 15l4.4-4.4M4.6 19.6h14.8"/>',
  folder:
    '<path d="M3.5 7.3a1.8 1.8 0 0 1 1.8-1.8h3.8l2 2.2h7.6a1.8 1.8 0 0 1 1.8 1.8v7.4a1.8 1.8 0 0 1-1.8 1.8H5.3a1.8 1.8 0 0 1-1.8-1.8V7.3z"/>',
  folderOpen:
    '<path d="M3.5 8V6.8A1.8 1.8 0 0 1 5.3 5h3.8l2 2.2h7.1a1.8 1.8 0 0 1 1.8 1.8v1"/><path d="M3.5 10h17.1a.8.8 0 0 1 .78 1l-1.86 7a1.8 1.8 0 0 1-1.74 1.3H5.3a1.8 1.8 0 0 1-1.8-1.8V10z"/>',
  external:
    '<path d="M14 4h6v6M20 4l-9 9M18 13.5V18a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4.5"/>',
  clock: '<circle cx="12" cy="12" r="8.6"/><path d="M12 7.2V12l3.2 2"/>',
  copy:
    '<rect x="8.6" y="8.6" width="11" height="11" rx="2"/><path d="M15.4 8.6V6.2a1.7 1.7 0 0 0-1.7-1.7H6.2a1.7 1.7 0 0 0-1.7 1.7v7.5a1.7 1.7 0 0 0 1.7 1.7h2.4"/>',
  play: '<path d="M8 5.2v13.6a.7.7 0 0 0 1.07.6l10.6-6.8a.7.7 0 0 0 0-1.2L9.07 4.6A.7.7 0 0 0 8 5.2z" fill="currentColor" stroke="none"/>',
  pause:
    '<rect x="6.4" y="5" width="3.8" height="14" rx="1.1" fill="currentColor" stroke="none"/><rect x="13.8" y="5" width="3.8" height="14" rx="1.1" fill="currentColor" stroke="none"/>',
  next: '<path d="M5.2 6.2v11.6L13.6 12 5.2 6.2z" fill="currentColor" stroke="none"/><rect x="15.8" y="6" width="2.6" height="12" rx="1" fill="currentColor" stroke="none"/>',
  volume:
    '<path d="M4 9.5h3.2L12 5.6v12.8l-4.8-3.9H4a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1z"/><path d="M15.3 9.2a4 4 0 0 1 0 5.6M17.9 6.7a7.6 7.6 0 0 1 0 10.6"/>',
  volumeX:
    '<path d="M4 9.5h3.2L12 5.6v12.8l-4.8-3.9H4a1 1 0 0 1-1-1v-3a1 1 0 0 1 1-1z"/><path d="M16 9.5l4.5 5M20.5 9.5L16 14.5"/>',
  music:
    '<path d="M9 18V5.6l10.4-2.2V16"/><circle cx="6.6" cy="18" r="2.6"/><circle cx="17" cy="16" r="2.6"/>',
  globe:
    '<circle cx="12" cy="12" r="8.7"/><path d="M3.4 12h17.2M12 3.3c2.4 2.3 3.8 5.4 3.8 8.7s-1.4 6.4-3.8 8.7c-2.4-2.3-3.8-5.4-3.8-8.7S9.6 5.6 12 3.3z"/>',
  sun: '<circle cx="12" cy="12" r="3.8"/><path d="M12 2.8v2.3M12 18.9v2.3M2.8 12h2.3M18.9 12h2.3M5.5 5.5l1.6 1.6M16.9 16.9l1.6 1.6M18.5 5.5l-1.6 1.6M7.1 16.9l-1.6 1.6"/>',
  palette:
    '<path d="M12 3.2a8.8 8.8 0 1 0 0 17.6c1.2 0 2-.9 2-1.9 0-.6-.2-1-.5-1.4-.3-.4-.5-.8-.5-1.3 0-1 .8-1.8 1.8-1.8h2.1a4 4 0 0 0 4-4c0-4-4-7.2-8.9-7.2z"/>' +
    dot(7.7, 11.4, 1) +
    dot(9.8, 7.5, 1) +
    dot(14.2, 7.3, 1),
  monitor: '<rect x="3" y="4.5" width="18" height="12" rx="2"/><path d="M8.5 20h7M12 16.5V20"/>',
  laptop: '<rect x="4.4" y="5" width="15.2" height="10.4" rx="1.8"/><path d="M2 18.6h20"/>',
  battery:
    '<rect x="2.6" y="8" width="16.4" height="8" rx="2"/><path d="M21.4 11v2"/><rect x="5" y="10.4" width="8" height="3.2" rx="0.8" fill="currentColor" stroke="none"/>',
  memory:
    '<rect x="2.6" y="7" width="18.8" height="9" rx="1.6"/><path d="M6.6 10.2v2.8M10.4 10.2v2.8M14.2 10.2v2.8M18 10.2v2.8M6.4 16v2M10.2 16v2M14 16v2M17.8 16v2"/>',
  list: '<path d="M8.4 6.6h11.6M8.4 12h11.6M8.4 17.4h11.6"/>' + dot(4.4, 6.6) + dot(4.4, 12) + dot(4.4, 17.4),
  window:
    '<rect x="3.4" y="4.6" width="17.2" height="14.8" rx="2.2"/><path d="M3.4 9.2h17.2"/>' + dot(6.8, 6.9) + dot(9.4, 6.9),
  lock: '<rect x="5" y="10.4" width="14" height="9.6" rx="2"/><path d="M8 10.4V8a4 4 0 0 1 8 0v2.4"/>',
  unlock: '<rect x="5" y="10.4" width="14" height="9.6" rx="2"/><path d="M8 10.4V8a4 4 0 0 1 7.5-1.9"/>',
  plus: '<path d="M12 5.2v13.6M5.2 12h13.6"/>',
  arrowUp: '<path d="M12 19V5.4M6.2 11.2L12 5.4l5.8 5.8"/>',
  arrowRight: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  user: '<circle cx="12" cy="8" r="3.9"/><path d="M4.6 20.4c1-3.7 3.9-5.7 7.4-5.7s6.4 2 7.4 5.7"/>',
  minimize: '<path d="M5.6 12h12.8"/>',
  maximize: '<rect x="5.6" y="5.6" width="12.8" height="12.8" rx="1.7"/>',
  restoreWin:
    '<rect x="4.8" y="8.2" width="11" height="11" rx="1.6"/><path d="M8.4 8.2V6.6A1.6 1.6 0 0 1 10 5h7.4A1.6 1.6 0 0 1 19 6.6V14a1.6 1.6 0 0 1-1.6 1.6h-1.6"/>',
  star: '<path d="M12 3.6l2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.2-4.1 5.8-.8L12 3.6z"/>',
  bolt: '<path d="M13.2 2.6L4.6 13.6h6.2L10 21.4l8.6-11h-6.2l.8-7.8z"/>',
  windowRestore:
    '<path d="M4 8.5A2.5 2.5 0 0 1 6.5 6H17a2 2 0 0 1 2 2"/><rect x="3.5" y="9" width="15" height="10.5" rx="2"/><path d="M18.5 9h.5a2 2 0 0 1 2 2v5"/>',
  file: '<path d="M6 3.5h7.2l4.8 4.8v11.2a1.5 1.5 0 0 1-1.5 1.5H6a1.5 1.5 0 0 1-1.5-1.5V5A1.5 1.5 0 0 1 6 3.5z"/><path d="M13 3.7V8.5h4.8"/>',
  power: '<path d="M12 3.4v8.2"/><path d="M7.2 6.4a7.6 7.6 0 1 0 9.6 0"/>',
  eye: '<path d="M2.4 12S6 5.6 12 5.6 21.6 12 21.6 12 18 18.4 12 18.4 2.4 12 2.4 12z"/><circle cx="12" cy="12" r="2.8"/>',
  eyeOff:
    '<path d="M4 4l16 16M9.9 5.9A9.6 9.6 0 0 1 12 5.6c6 0 9.6 6.4 9.6 6.4a17 17 0 0 1-2.6 3.4M6.4 7.5A17.3 17.3 0 0 0 2.4 12S6 18.4 12 18.4a9.3 9.3 0 0 0 3.5-.7"/><path d="M9.9 9.9a3 3 0 0 0 4.2 4.2"/>',
  heart: '<path d="M12 20.2S3.8 15.4 3.8 9.4a4.6 4.6 0 0 1 8.2-2.9 4.6 4.6 0 0 1 8.2 2.9c0 6-8.2 10.8-8.2 10.8z"/>',
};

export type IconName = keyof typeof ICONS;
