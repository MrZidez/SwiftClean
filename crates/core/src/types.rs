//! Data contracts shared with the frontend (`src/lib/types.ts`). Every struct
//! is serialized in camelCase.

use serde::{Deserialize, Serialize};

// ------------------------------------------------------------------ logging

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    /// Unix time in milliseconds.
    pub ts: i64,
    /// helper | app | ui
    pub source: String,
    /// info | warn | error | cmd | success
    pub level: String,
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl LogEvent {
    pub fn line(&self) -> String {
        let t = chrono::DateTime::from_timestamp_millis(self.ts)
            .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S%.3f").to_string())
            .unwrap_or_default();
        let detail = self.detail.as_deref().filter(|d| !d.is_empty()).map(|d| format!(" | {}", d.replace('\n', " ⏎ "))).unwrap_or_default();
        format!("[{}] [{}] [{}] {}: {}{}", t, self.level.to_uppercase(), self.source, self.code, self.message, detail)
    }
}

// ------------------------------------------------------------------ app info

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub os_name: String,
    pub os_build: String,
    pub data_dir: String,
    pub log_dir: String,
    pub is_admin: bool,
    pub exe_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperStatus {
    pub active: bool,
    pub pid: Option<u32>,
}

// ------------------------------------------------------------------ system / power

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    #[serde(rename = "desktop")]
    Desktop,
    #[serde(rename = "laptopAc")]
    LaptopAc,
    #[serde(rename = "laptopBattery")]
    LaptopBattery,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub mount: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemOverview {
    pub device_type: DeviceType,
    pub hostname: String,
    pub username: String,
    pub os_name: String,
    pub os_build: String,
    pub os_display_version: String,
    pub cpu_name: String,
    pub cores_physical: u32,
    pub cores_logical: u32,
    pub ram_total_bytes: u64,
    pub ram_used_bytes: u64,
    pub disks: Vec<DiskInfo>,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub has_battery: bool,
    pub on_ac: bool,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerScheme {
    pub guid: String,
    pub name: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreParkingInfo {
    pub ac: Option<u32>,
    pub dc: Option<u32>,
    pub has_original: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerOverview {
    pub device_type: DeviceType,
    pub has_battery: bool,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub on_ac: bool,
    pub cpu_name: String,
    pub cores_physical: u32,
    pub cores_logical: u32,
    pub ram_total_bytes: u64,
    pub schemes: Vec<PowerScheme>,
    pub active_scheme: Option<String>,
    pub core_parking: CoreParkingInfo,
    pub heavy_startup: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetSchemeResult {
    pub active_guid: String,
}

// ------------------------------------------------------------------ cleaner

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanItem {
    pub root: String,
    pub size_bytes: u64,
    pub files: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanCategory {
    pub id: String,
    pub name_key: String,
    pub desc_key: String,
    pub risk: String,
    pub needs_admin: bool,
    pub available: bool,
    pub size_bytes: u64,
    pub files: u64,
    pub items: Vec<CleanItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanScan {
    pub categories: Vec<CleanCategory>,
    pub total_bytes: u64,
    pub total_files: u64,
    pub scanned_at: i64,
    pub duration_ms: u64,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanCategoryResult {
    pub id: String,
    pub freed_bytes: u64,
    pub deleted_files: u64,
    pub skipped_files: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub deleted_files: u64,
    pub skipped_files: u64,
    pub per_category: Vec<CleanCategoryResult>,
    pub errors: Vec<String>,
}

// ------------------------------------------------------------------ disk analyzer

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiskClass {
    Safe,
    Review,
    Protected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskEntry {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub files: u64,
    pub modified: Option<i64>,
    pub is_dir: bool,
    pub cls: DiskClass,
    pub hint_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskReport {
    pub root: String,
    pub total_bytes: u64,
    pub total_files: u64,
    pub duration_ms: u64,
    pub top_folders: Vec<DiskEntry>,
    pub top_files: Vec<DiskEntry>,
    pub old_large: Vec<DiskEntry>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskProgress {
    pub scan_id: String,
    pub files: u64,
    pub bytes: u64,
    pub current: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskDeleteResult {
    pub freed_bytes: u64,
    pub deleted_files: u64,
    pub removed: Vec<String>,
    pub failed: Vec<String>,
}

// ------------------------------------------------------------------ restore points

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePoint {
    pub sequence: u32,
    pub description: String,
    pub created_at: String,
    #[serde(rename = "type")]
    pub restore_type: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreData {
    pub protection_enabled: bool,
    pub points: Vec<RestorePoint>,
    pub system_drive: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreStarted {
    pub started: bool,
}

// ------------------------------------------------------------------ presets

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetTweakResult {
    pub tweak_id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetApplyResult {
    pub backup_id: String,
    pub preset: String,
    pub created_at: String,
    pub results: Vec<PresetTweakResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetBackupSummary {
    pub id: String,
    pub preset: String,
    pub created_at: String,
    pub reverted_at: Option<String>,
    pub tweak_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetBackups {
    pub backups: Vec<PresetBackupSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetRevertResult {
    pub backup_id: String,
    pub restored: Vec<PresetTweakResult>,
}

// ------------------------------------------------------------------ debloater

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UwpApp {
    pub name: String,
    pub full_name: String,
    pub family_name: String,
    pub publisher: String,
    pub version: String,
    pub is_framework: bool,
    pub non_removable: bool,
    pub cls: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UwpList {
    pub apps: Vec<UwpApp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UwpRemoveResult {
    pub name: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UwpRemoveList {
    pub results: Vec<UwpRemoveResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryTweak {
    pub id: String,
    pub state: String,
    pub current: String,
    pub title_key: String,
    pub desc_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryStatus {
    pub tweaks: Vec<TelemetryTweak>,
    pub has_backup: bool,
    pub backup_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryApplyResult {
    pub backup_id: Option<String>,
    pub results: Vec<PresetTweakResult>,
}

// ------------------------------------------------------------------ uninstaller

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub install_date: String,
    pub install_location: String,
    pub uninstall_string: String,
    pub size_bytes: Option<u64>,
    pub hive: String,
    pub key: String,
    pub system_component: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftoverCandidate {
    pub path: String,
    pub size_bytes: u64,
    pub files: u64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftoverList {
    pub candidates: Vec<LeftoverCandidate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallRunResult {
    pub app_id: String,
    pub launched: bool,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftoverDeleteResult {
    pub freed_bytes: u64,
    pub deleted_files: u64,
    pub errors: Vec<String>,
}

// ------------------------------------------------------------------ startup

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub command: String,
    pub kind: String,
    pub location: String,
    pub enabled: bool,
    pub publisher: Option<String>,
    pub delayed: bool,
    pub delay_seconds: Option<u32>,
    pub missing_target: bool,
    pub impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupScan {
    pub items: Vec<StartupItem>,
    pub scanned_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupToggleResult {
    pub id: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupDelayResult {
    pub id: String,
    pub seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupIdResult {
    pub id: String,
}

// ------------------------------------------------------------------ license

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseInfo {
    pub status: u32,
    pub name: String,
    pub description: String,
    pub license_type: String,
    pub partial_key: String,
    pub grace_remaining: u32,
    pub evaluation_end: Option<String>,
    pub kms_machine: Option<String>,
    pub has_kms: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseCommandResult {
    pub ok: bool,
    pub output: String,
}

// ------------------------------------------------------------------ updater

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub has_update: bool,
    pub published_at: Option<String>,
    pub notes: String,
    pub release_url: Option<String>,
    pub portable_url: Option<String>,
    pub portable_name: Option<String>,
    pub checksums_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub downloaded: u64,
    pub total: u64,
    pub phase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdaterApplyResult {
    pub applied: bool,
}

// ------------------------------------------------------------------ generic op responses

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmptyResult {}
