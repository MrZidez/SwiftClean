// Shared types between the Svelte frontend and the Rust backend / elevated helper.

export type LangCode = 'en' | 'ru' | 'zh' | 'es' | 'de' | 'fr' | 'pt' | 'ja' | 'ko' | 'tr';
export const LANG_CODES: LangCode[] = ['en', 'ru', 'zh', 'es', 'de', 'fr', 'pt', 'ja', 'ko', 'tr'];

export type ThemeId = 'dark' | 'light' | 'cyberpunk' | 'minimal' | 'anime';
export type BackdropMode = 'mica' | 'acrylic' | 'solid';

export interface Settings {
  version: number;
  language: LangCode;
  theme: ThemeId;
  accent: string | null;
  radius: number;
  glass: number;
  backdrop: BackdropMode;
  background: 'theme' | 'none';
  backgroundDim: number;
  sfx: boolean;
  musicAutoplay: boolean;
  musicVolume: number;
  musicTrack: string;
  restorePointBeforeClean: boolean;
  autoCheckUpdates: boolean;
  consoleOpen: boolean;
  consoleHeight: number;
  reducedMotion: boolean;
}

export interface ApiError {
  code: string;
  message?: string;
  detail?: string;
}

export interface LogEvent {
  ts: number;
  source: 'helper' | 'app' | 'ui';
  level: 'info' | 'warn' | 'error' | 'cmd' | 'success';
  code: string;
  message: string;
  detail?: string;
}

export interface AppInfo {
  version: string;
  osName: string;
  osBuild: string;
  dataDir: string;
  logDir: string;
  isAdmin: boolean;
  exeDir: string;
}

export interface HelperStatus {
  active: boolean;
  pid: number | null;
}

// ---------------------------------------------------------------- system / power

export type DeviceType = 'desktop' | 'laptopAc' | 'laptopBattery';

export interface DiskInfo {
  mount: string;
  label: string;
  totalBytes: number;
  freeBytes: number;
}

export interface SystemOverview {
  deviceType: DeviceType;
  hostname: string;
  username: string;
  osName: string;
  osBuild: string;
  osDisplayVersion: string;
  cpuName: string;
  coresPhysical: number;
  coresLogical: number;
  ramTotalBytes: number;
  ramUsedBytes: number;
  disks: DiskInfo[];
  batteryPercent: number | null;
  batteryCharging: boolean;
  hasBattery: boolean;
  onAc: boolean;
  uptimeSecs: number;
}

export interface PowerScheme {
  guid: string;
  name: string;
  active: boolean;
}

export interface CoreParking {
  ac: number | null;
  dc: number | null;
  hasOriginal: boolean;
}

export interface PowerOverview {
  deviceType: DeviceType;
  hasBattery: boolean;
  batteryPercent: number | null;
  batteryCharging: boolean;
  onAc: boolean;
  cpuName: string;
  coresPhysical: number;
  coresLogical: number;
  ramTotalBytes: number;
  schemes: PowerScheme[];
  activeScheme: string | null;
  coreParking: CoreParking;
  heavyStartup: string[];
}

// ---------------------------------------------------------------- cleaner

export interface CleanItem {
  root: string;
  sizeBytes: number;
  files: number;
}

export interface CleanCategory {
  id: string;
  nameKey: string;
  descKey: string;
  risk: 'safe' | 'low' | 'medium';
  needsAdmin: boolean;
  available: boolean;
  sizeBytes: number;
  files: number;
  items: CleanItem[];
}

export interface CleanScan {
  categories: CleanCategory[];
  totalBytes: number;
  totalFiles: number;
  scannedAt: number;
  durationMs: number;
  isAdmin: boolean;
}

export interface CleanCategoryResult {
  id: string;
  freedBytes: number;
  deletedFiles: number;
  skippedFiles: number;
}

export interface CleanResult {
  freedBytes: number;
  deletedFiles: number;
  skippedFiles: number;
  perCategory: CleanCategoryResult[];
  errors: string[];
}

// ---------------------------------------------------------------- disk analyzer

export type DiskClass = 'safe' | 'review' | 'protected';

export interface DiskEntry {
  path: string;
  name: string;
  sizeBytes: number;
  files: number;
  modified: number | null;
  isDir: boolean;
  cls: DiskClass;
  hintKey: string;
}

export interface DiskReport {
  root: string;
  totalBytes: number;
  totalFiles: number;
  durationMs: number;
  topFolders: DiskEntry[];
  topFiles: DiskEntry[];
  oldLarge: DiskEntry[];
  truncated: boolean;
}

export interface DiskProgress {
  scanId: string;
  files: number;
  bytes: number;
  current: string;
}

export interface DiskDeleteResult {
  freedBytes: number;
  deletedFiles: number;
  removed: string[];
  failed: string[];
}

// ---------------------------------------------------------------- restore points

export interface RestorePoint {
  sequence: number;
  description: string;
  createdAt: string;
  type: number;
}

export interface RestoreData {
  protectionEnabled: boolean;
  points: RestorePoint[];
  systemDrive: string;
}

// ---------------------------------------------------------------- presets

export interface PresetTweakResult {
  tweakId: string;
  ok: boolean;
  detail?: string;
}

export interface PresetApplyResult {
  backupId: string;
  preset: string;
  createdAt: string;
  results: PresetTweakResult[];
}

export interface PresetBackup {
  id: string;
  preset: string;
  createdAt: string;
  revertedAt: string | null;
  tweakIds: string[];
}

export interface PresetRevertResult {
  backupId: string;
  restored: PresetTweakResult[];
}

// ---------------------------------------------------------------- debloater

export interface UwpApp {
  name: string;
  fullName: string;
  familyName: string;
  publisher: string;
  version: string;
  isFramework: boolean;
  nonRemovable: boolean;
  cls: 'recommended' | 'optional' | 'protected';
}

export interface UwpRemoveResult {
  name: string;
  ok: boolean;
  detail?: string;
}

export type TelemetryState = 'applied' | 'default' | 'custom' | 'unknown';

export interface TelemetryTweak {
  id: string;
  state: TelemetryState;
  current: string;
  titleKey: string;
  descKey: string;
}

export interface TelemetryStatus {
  tweaks: TelemetryTweak[];
  hasBackup: boolean;
  backupAt: string | null;
}

// ---------------------------------------------------------------- uninstaller

export interface InstalledApp {
  id: string;
  name: string;
  publisher: string;
  version: string;
  installDate: string;
  installLocation: string;
  uninstallString: string;
  sizeBytes: number | null;
  hive: 'hklm' | 'hklm32' | 'hkcu';
  key: string;
  systemComponent: boolean;
}

export interface LeftoverCandidate {
  path: string;
  sizeBytes: number;
  files: number;
  reason: string;
}

export interface UninstallRunResult {
  appId: string;
  launched: boolean;
  exitCode: number | null;
  timedOut: boolean;
}

// ---------------------------------------------------------------- startup

export type StartupKind = 'run' | 'startupFolder' | 'service' | 'task';

export interface StartupItem {
  id: string;
  name: string;
  command: string;
  kind: StartupKind;
  location: string;
  enabled: boolean;
  publisher: string | null;
  delayed: boolean;
  delaySeconds: number | null;
  missingTarget: boolean;
  impact: 'high' | 'medium' | 'low';
}

export interface StartupScan {
  items: StartupItem[];
  scannedAt: number;
}

// ---------------------------------------------------------------- license

export interface LicenseInfo {
  status: number;
  name: string;
  description: string;
  licenseType: string;
  partialKey: string;
  graceRemaining: number;
  evaluationEnd: string | null;
  kmsMachine: string | null;
  hasKms: boolean;
}

export interface LicenseCommandResult {
  ok: boolean;
  output: string;
}

// ---------------------------------------------------------------- updater

export interface UpdateAsset {
  name: string;
  url: string;
  size: number;
}

export interface UpdateInfo {
  currentVersion: string;
  latestVersion: string | null;
  hasUpdate: boolean;
  publishedAt: string | null;
  notes: string;
  releaseUrl: string | null;
  portableUrl: string | null;
  portableName: string | null;
  checksumsUrl: string | null;
  error?: string;
}

export interface UpdateProgress {
  downloaded: number;
  total: number;
  phase: 'download' | 'verify' | 'apply';
}

// ---------------------------------------------------------------- console / toasts

export interface ConsoleEntry {
  id: number;
  ts: number;
  source: 'helper' | 'app' | 'ui';
  level: 'info' | 'warn' | 'error' | 'cmd' | 'success';
  code: string;
  message: string;
  detail?: string;
}

export interface Toast {
  id: number;
  kind: 'info' | 'success' | 'warn' | 'error';
  text: string;
}
