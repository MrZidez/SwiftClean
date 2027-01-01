export type PageId =
  | 'dashboard'
  | 'cleaner'
  | 'disk'
  | 'restore'
  | 'presets'
  | 'power'
  | 'debloater'
  | 'uninstaller'
  | 'startup'
  | 'license'
  | 'settings';

export interface NavItem {
  id: PageId;
  icon: string;
  labelKey: string;
}

export interface NavGroup {
  labelKey: string;
  items: NavItem[];
}

export const NAV_GROUPS: NavGroup[] = [
  {
    labelKey: 'nav.group.overview',
    items: [{ id: 'dashboard', icon: 'dashboard', labelKey: 'nav.dashboard' }],
  },
  {
    labelKey: 'nav.group.care',
    items: [
      { id: 'cleaner', icon: 'sparkles', labelKey: 'nav.cleaner' },
      { id: 'disk', icon: 'disk', labelKey: 'nav.disk' },
    ],
  },
  {
    labelKey: 'nav.group.safety',
    items: [
      { id: 'restore', icon: 'restore', labelKey: 'nav.restore' },
      { id: 'presets', icon: 'presets', labelKey: 'nav.presets' },
    ],
  },
  {
    labelKey: 'nav.group.tuning',
    items: [
      { id: 'power', icon: 'cpu', labelKey: 'nav.power' },
      { id: 'startup', icon: 'rocket', labelKey: 'nav.startup' },
    ],
  },
  {
    labelKey: 'nav.group.apps',
    items: [
      { id: 'debloater', icon: 'box', labelKey: 'nav.debloater' },
      { id: 'uninstaller', icon: 'trash', labelKey: 'nav.uninstaller' },
    ],
  },
  {
    labelKey: 'nav.group.system',
    items: [{ id: 'license', icon: 'key', labelKey: 'nav.license' }],
  },
];
