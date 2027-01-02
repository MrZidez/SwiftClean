import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  ApiError,
  AppInfo,
  CleanResult,
  CleanScan,
  DiskDeleteResult,
  DiskProgress,
  DiskReport,
  HelperStatus,
  InstalledApp,
  LeftoverCandidate,
  LicenseCommandResult,
  LicenseInfo,
  LogEvent,
  PowerOverview,
  PresetApplyResult,
  PresetBackup,
  PresetRevertResult,
  RestoreData,
  Settings,
  StartupScan,
  SystemOverview,
  TelemetryStatus,
  UninstallRunResult,
  UpdateInfo,
  UpdateProgress,
  UwpApp,
  UwpRemoveResult,
} from './types';

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export function toApiError(e: unknown): ApiError {
  if (e && typeof e === 'object' && 'code' in e) {
    const o = e as Partial<ApiError>;
    return { code: String(o.code), message: o.message ?? undefined, detail: o.detail ?? undefined };
  }
  if (typeof e === 'string') {
    try {
      const parsed = JSON.parse(e);
      if (parsed && typeof parsed === 'object' && 'code' in parsed) return toApiError(parsed);
    } catch {
      /* plain string error */
    }
    return { code: 'err.failed', message: e };
  }
  if (e instanceof Error) return { code: 'err.failed', message: e.message };
  return { code: 'err.failed', message: String(e) };
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri) throw { code: 'err.no_backend', message: 'Tauri backend is not available' } satisfies ApiError;
  try {
    return await invoke<T>(cmd, args);
  } catch (e) {
    throw toApiError(e);
  }
}

export function onLog(cb: (e: LogEvent) => void): Promise<UnlistenFn> {
  return listen<LogEvent>('sc://log', (ev) => cb(ev.payload));
}

export function onDiskProgress(cb: (p: DiskProgress) => void): Promise<UnlistenFn> {
  return listen<DiskProgress>('disk://progress', (ev) => cb(ev.payload));
}

export function onUpdaterProgress(cb: (p: UpdateProgress) => void): Promise<UnlistenFn> {
  return listen<UpdateProgress>('updater://progress', (ev) => cb(ev.payload));
}

export const api = {
  // ---------------------------------------------------------------- app / settings
  appInfo: () => call<AppInfo>('app_info'),
  detectLanguage: () => call<string>('detect_language'),
  loadSettings: () => call<Partial<Settings> | null>('load_settings'),
  saveSettings: (settings: Settings) => call<void>('save_settings', { settings }),
  setBackdrop: (mode: string, dark: boolean, glass: number) => call<void>('set_backdrop', { mode, dark, glass }),
  logUi: (entry: LogEvent) => call<void>('log_ui', { entry }),
  openExternal: (target: string) => call<void>('open_external', { target }),
  revealPath: (path: string) => call<void>('reveal_path', { path }),

  // ---------------------------------------------------------------- helper (elevated session)
  helperStatus: () => call<HelperStatus>('helper_status'),
  helperStart: () => call<HelperStatus>('helper_start'),
  helperStop: () => call<void>('helper_stop'),
  priv: <T = unknown>(op: string, params: Record<string, unknown> = {}) => call<T>('priv_op', { op, params }),

  // ---------------------------------------------------------------- system / power
  systemOverview: () => call<SystemOverview>('system_overview'),
  powerOverview: () => call<PowerOverview>('power_overview'),

  // ---------------------------------------------------------------- cleaner
  cleanerScan: () => call<CleanScan>('cleaner_scan'),

  // ---------------------------------------------------------------- disk analyzer
  diskScan: (path: string, scanId: string) => call<DiskReport>('disk_scan', { path, scanId }),

  // ---------------------------------------------------------------- startup / uninstaller (read-only, in-process)
  startupScan: () => call<StartupScan>('startup_scan'),
  uninstallList: () => call<InstalledApp[]>('uninstall_list'),

  // ---------------------------------------------------------------- updater
  updaterCheck: () => call<UpdateInfo>('updater_check'),
  updaterDownload: (url: string, name: string) => call<string>('updater_download', { url, name }),
  updaterInstall: (zipPath: string) => call<void>('updater_install', { zipPath }),
};

// ---------------------------------------------------------------- typed privileged operations (through helper)

export const priv = {
  cleanDelete: (categories: string[]) => api.priv<CleanResult>('clean.delete', { categories }),

  diskDeleteSafe: (paths: string[]) => api.priv<DiskDeleteResult>('disk.delete_safe', { paths }),

  restoreList: () => api.priv<RestoreData>('restore.list'),
  restoreEnable: () => api.priv<RestoreData>('restore.enable'),
  restoreCreate: (description: string) => api.priv<RestoreData>('restore.create', { description }),
  restoreDeleteAll: () => api.priv<RestoreData>('restore.delete_all'),
  restoreApply: (sequence: number) => api.priv<{ started: boolean }>('restore.restore', { sequence }),
  restoreOpenUi: () => api.priv<Record<string, never>>('restore.open_ui'),

  presetApply: (preset: string) => api.priv<PresetApplyResult>('presets.apply', { preset }),
  presetBackups: () => api.priv<{ backups: PresetBackup[] }>('presets.backups'),
  presetRevert: (backupId: string) => api.priv<PresetRevertResult>('presets.revert', { backupId }),

  powerSetScheme: (guid: string) => api.priv<{ activeGuid: string }>('power.set_scheme', { guid }),
  powerSetCoreParking: (ac: number | null, dc: number | null) =>
    api.priv<{ ac: number | null; dc: number | null; hasOriginal: boolean }>('power.set_core_parking', { ac, dc }),
  powerResetCoreParking: () => api.priv<{ ac: number | null; dc: number | null; hasOriginal: boolean }>('power.reset_core_parking'),

  debloatList: () => api.priv<{ apps: UwpApp[] }>('debloat.list_apps'),
  debloatRemove: (names: string[]) => api.priv<{ results: UwpRemoveResult[] }>('debloat.remove_apps', { names }),
  telemetryStatus: () => api.priv<TelemetryStatus>('debloat.telemetry_status'),
  telemetryApply: (disable: boolean) => api.priv<{ backupId: string | null; results: { id: string; ok: boolean; detail?: string }[] }>('debloat.telemetry_apply', { disable }),

  uninstallRun: (appId: string) => api.priv<UninstallRunResult>('uninstall.run', { appId }),
  uninstallLeftovers: (appId: string) => api.priv<{ candidates: LeftoverCandidate[] }>('uninstall.leftovers', { appId }),
  uninstallDeleteLeftovers: (appId: string, paths: string[]) =>
    api.priv<{ freedBytes: number; deletedFiles: number; errors: string[] }>('uninstall.delete_leftovers', { appId, paths }),

  startupSetEnabled: (itemId: string, enabled: boolean) => api.priv<{ id: string; enabled: boolean }>('startup.toggle', { itemId, enabled }),
  startupDelay: (itemId: string, seconds: number) => api.priv<{ id: string; seconds: number }>('startup.delay', { itemId, seconds }),
  startupUndelay: (itemId: string) => api.priv<{ id: string }>('startup.undelay', { itemId }),

  licenseStatus: () => api.priv<LicenseInfo>('license.status'),
  licenseInstallKey: (key: string) => api.priv<LicenseCommandResult>('license.install_key', { key }),
  licenseActivate: () => api.priv<LicenseCommandResult>('license.activate'),
  licenseHwid: () => api.priv<LicenseCommandResult>('license.hwid'),
  licenseDetail: () => api.priv<LicenseCommandResult>('license.detail'),
  licenseOpenSlui: () => api.priv<Record<string, never>>('license.open_slui'),

  updaterApply: (zipPath: string) => api.priv<{ applied: boolean }>('updater.apply', { zipPath }),
};
