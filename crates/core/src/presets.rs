//! Optimization presets with full snapshots of original values and one-click revert.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::power::{self, CoreParkingState};
use crate::reg::{self, View};
use crate::types::{
    PresetApplyResult, PresetBackupSummary, PresetBackups, PresetRevertResult, PresetTweakResult,
};
use crate::util::Logger;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

pub const PRESET_GAMING: &[&str] = &["power_high", "game_mode_on", "gamedvr_off", "notifications_off", "menu_delay_fast", "core_parking_off"];
pub const PRESET_BATTERY: &[&str] = &["power_saver", "transparency_off", "background_apps_off"];
pub const PRESET_BALANCED: &[&str] = &[
    "power_balanced",
    "game_mode_on",
    "gamedvr_on",
    "notifications_on",
    "transparency_on",
    "background_apps_on",
    "menu_delay_default",
    "core_parking_reset",
];
pub const PRESET_BASIC: &[&str] = &["power_balanced", "notifications_on", "transparency_on", "menu_delay_default", "core_parking_reset"];

pub fn preset_tweaks(preset: &str) -> Option<&'static [&'static str]> {
    match preset {
        "gaming" => Some(PRESET_GAMING),
        "battery" => Some(PRESET_BATTERY),
        "balanced" => Some(PRESET_BALANCED),
        "basic" => Some(PRESET_BASIC),
        _ => None,
    }
}

// ------------------------------------------------------------------ registry helpers

#[derive(Clone, Copy)]
enum RegRoot {
    Hkcu,
    Hklm,
}

impl RegRoot {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "HKCU" => Some(Self::Hkcu),
            "HKLM" => Some(Self::Hklm),
            _ => None,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            Self::Hkcu => "HKCU",
            Self::Hklm => "HKLM",
        }
    }
    fn key(self) -> winreg::HKEY {
        match self {
            Self::Hkcu => HKEY_CURRENT_USER,
            Self::Hklm => HKEY_LOCAL_MACHINE,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// "dword" | "sz" | "power_plan" | "core_parking"
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dword: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sz: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub core_state: Option<CoreParkingState>,
}

impl Snapshot {
    fn reg_id(&self) -> Option<String> {
        Some(format!("{}|{}|{}", self.root.as_deref()?, self.path.as_deref()?, self.name.as_deref()?))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetBackupFile {
    pub id: String,
    pub preset: String,
    pub created_at: String,
    pub reverted_at: Option<String>,
    pub tweak_ids: Vec<String>,
    pub snapshots: Vec<Snapshot>,
}

fn backup_path(id: &str) -> AppResult<PathBuf> {
    if id.is_empty() || id.len() > 80 || id.len() <= "preset-".len() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') || !id.starts_with("preset-") {
        return Err(AppError::new("err.invalid_request", "Invalid backup id"));
    }
    Ok(paths::backups_dir().join(format!("{}.json", id)))
}

fn load_backup(id: &str) -> AppResult<PresetBackupFile> {
    let path = backup_path(id)?;
    let text = fs::read_to_string(&path).map_err(|_| AppError::code("err.backup_not_found"))?;
    serde_json::from_str::<PresetBackupFile>(&text).map_err(|e| AppError::new("err.parse", e.to_string()))
}

fn save_backup(file: &PresetBackupFile) -> AppResult<()> {
    let path = backup_path(&file.id)?;
    let data = serde_json::to_vec_pretty(file)?;
    crate::util::atomic_write(&path, &data)
}

fn snap_dword(root: RegRoot, path: &str, name: &str, snaps: &mut Vec<Snapshot>) {
    let id = format!("{}|{}|{}", root.as_str(), path, name);
    if snaps.iter().any(|s| s.kind == "dword" && s.reg_id().as_deref() == Some(id.as_str())) {
        return;
    }
    let existed = reg::value_exists(root.key(), path, name, View::Default);
    let value = if existed { reg::get_u32(root.key(), path, name, View::Default) } else { None };
    snaps.push(Snapshot {
        kind: "dword".to_string(),
        root: Some(root.as_str().to_string()),
        path: Some(path.to_string()),
        name: Some(name.to_string()),
        existed: Some(existed),
        dword: value.or(Some(0)),
        sz: None,
        guid: None,
        core_state: None,
    });
}

fn snap_sz(root: RegRoot, path: &str, name: &str, snaps: &mut Vec<Snapshot>) {
    let id = format!("{}|{}|{}", root.as_str(), path, name);
    if snaps.iter().any(|s| s.kind == "sz" && s.reg_id().as_deref() == Some(id.as_str())) {
        return;
    }
    let existed = reg::value_exists(root.key(), path, name, View::Default);
    let value = if existed { reg::get_string(root.key(), path, name, View::Default) } else { None };
    snaps.push(Snapshot {
        kind: "sz".to_string(),
        root: Some(root.as_str().to_string()),
        path: Some(path.to_string()),
        name: Some(name.to_string()),
        existed: Some(existed),
        dword: None,
        sz: value,
        guid: None,
        core_state: None,
    });
}

fn snap_power_plan(log: &mut Logger, snaps: &mut Vec<Snapshot>) {
    if snaps.iter().any(|s| s.kind == "power_plan") {
        return;
    }
    if let Ok(guid) = power::active_scheme(log) {
        snaps.push(Snapshot {
            kind: "power_plan".to_string(),
            root: None,
            path: None,
            name: None,
            existed: None,
            dword: None,
            sz: None,
            guid: Some(guid),
            core_state: None,
        });
    }
}

fn snap_core_parking(snaps: &mut Vec<Snapshot>) {
    if snaps.iter().any(|s| s.kind == "core_parking") {
        return;
    }
    snaps.push(Snapshot {
        kind: "core_parking".to_string(),
        root: None,
        path: None,
        name: None,
        existed: None,
        dword: None,
        sz: None,
        guid: None,
        core_state: power::read_core_state(),
    });
}

// Tweak registry paths
const GAMEBAR: &str = r"Software\Microsoft\GameBar";
const GAMEDVR: &str = r"System\GameConfigStore";
const GAMEDVR_APP: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const PUSH: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";
const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const BG_APPS: &str = r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications";
const DESKTOP: &str = r"Control Panel\Desktop";

fn apply_reg_dword(root: RegRoot, path: &str, name: &str, value: u32, log: &mut Logger) -> AppResult<()> {
    log.info("log.preset.reg", format!("Setting {}\\{} = {} (DWORD)", path, name, value));
    reg::set_u32(root.key(), path, name, value, View::Default)
}

fn apply_reg_sz(root: RegRoot, path: &str, name: &str, value: &str, log: &mut Logger) -> AppResult<()> {
    log.info("log.preset.reg", format!("Setting {}\\{} = {:?} (SZ)", path, name, value));
    reg::set_string(root.key(), path, name, value, View::Default)
}

/// Captures everything a tweak may change before applying it.
pub fn snapshot_tweak(tweak: &str, log: &mut Logger, snaps: &mut Vec<Snapshot>) {
    match tweak {
        "power_high" | "power_balanced" | "power_saver" => snap_power_plan(log, snaps),
        "game_mode_on" | "game_mode_off" => snap_dword(RegRoot::Hkcu, GAMEBAR, "AutoGameModeEnabled", snaps),
        "gamedvr_off" | "gamedvr_on" => {
            snap_dword(RegRoot::Hkcu, GAMEDVR, "GameDVR_Enabled", snaps);
            snap_dword(RegRoot::Hkcu, GAMEDVR_APP, "AppCaptureEnabled", snaps);
        }
        "notifications_off" | "notifications_on" => snap_dword(RegRoot::Hkcu, PUSH, "ToastEnabled", snaps),
        "transparency_off" | "transparency_on" => snap_dword(RegRoot::Hkcu, PERSONALIZE, "EnableTransparency", snaps),
        "background_apps_off" | "background_apps_on" => snap_dword(RegRoot::Hkcu, BG_APPS, "GlobalUserDisabled", snaps),
        "menu_delay_fast" | "menu_delay_default" => snap_sz(RegRoot::Hkcu, DESKTOP, "MenuShowDelay", snaps),
        "core_parking_off" | "core_parking_reset" => snap_core_parking(snaps),
        _ => {}
    }
}

pub fn apply_tweak(tweak: &str, log: &mut Logger) -> AppResult<()> {
    match tweak {
        "power_high" => power::set_scheme(power::GUID_HIGH, log).map(|_| ()),
        "power_balanced" => power::set_scheme(power::GUID_BALANCED, log).map(|_| ()),
        "power_saver" => power::set_scheme(power::GUID_SAVER, log).map(|_| ()),
        "game_mode_on" => apply_reg_dword(RegRoot::Hkcu, GAMEBAR, "AutoGameModeEnabled", 1, log),
        "game_mode_off" => apply_reg_dword(RegRoot::Hkcu, GAMEBAR, "AutoGameModeEnabled", 0, log),
        "gamedvr_off" => {
            apply_reg_dword(RegRoot::Hkcu, GAMEDVR, "GameDVR_Enabled", 0, log)?;
            apply_reg_dword(RegRoot::Hkcu, GAMEDVR_APP, "AppCaptureEnabled", 0, log)
        }
        "gamedvr_on" => {
            apply_reg_dword(RegRoot::Hkcu, GAMEDVR, "GameDVR_Enabled", 1, log)?;
            apply_reg_dword(RegRoot::Hkcu, GAMEDVR_APP, "AppCaptureEnabled", 1, log)
        }
        "notifications_off" => apply_reg_dword(RegRoot::Hkcu, PUSH, "ToastEnabled", 0, log),
        "notifications_on" => apply_reg_dword(RegRoot::Hkcu, PUSH, "ToastEnabled", 1, log),
        "transparency_off" => apply_reg_dword(RegRoot::Hkcu, PERSONALIZE, "EnableTransparency", 0, log),
        "transparency_on" => apply_reg_dword(RegRoot::Hkcu, PERSONALIZE, "EnableTransparency", 1, log),
        "background_apps_off" => apply_reg_dword(RegRoot::Hkcu, BG_APPS, "GlobalUserDisabled", 1, log),
        "background_apps_on" => apply_reg_dword(RegRoot::Hkcu, BG_APPS, "GlobalUserDisabled", 0, log),
        "menu_delay_fast" => apply_reg_sz(RegRoot::Hkcu, DESKTOP, "MenuShowDelay", "100", log),
        "menu_delay_default" => apply_reg_sz(RegRoot::Hkcu, DESKTOP, "MenuShowDelay", "400", log),
        "core_parking_off" => power::set_core_parking(Some(100), Some(100), log).map(|_| ()),
        "core_parking_reset" => power::reset_core_parking(log).map(|_| ()),
        _ => Err(AppError::new("err.invalid_tweak", format!("Unknown tweak: {}", tweak))),
    }
}

fn valid_tweak(t: &str) -> bool {
    matches!(
        t,
        "power_high"
            | "power_balanced"
            | "power_saver"
            | "game_mode_on"
            | "game_mode_off"
            | "gamedvr_off"
            | "gamedvr_on"
            | "notifications_off"
            | "notifications_on"
            | "transparency_off"
            | "transparency_on"
            | "background_apps_off"
            | "background_apps_on"
            | "menu_delay_fast"
            | "menu_delay_default"
            | "core_parking_off"
            | "core_parking_reset"
    )
}

pub fn apply(preset: &str, log: &mut Logger) -> AppResult<PresetApplyResult> {
    let tweaks = preset_tweaks(preset).ok_or_else(|| AppError::new("err.invalid_preset", format!("Unknown preset: {}", preset)))?;
    let created_at = paths::now_iso();
    let mut id = format!("preset-{}", paths::timestamp_id());
    let mut tries = 0;
    while paths::backups_dir().join(format!("{}.json", id)).exists() {
        tries += 1;
        id = format!("preset-{}-{}", paths::timestamp_id(), tries);
    }
    log.info("log.preset.start", format!("Applying preset '{}' ({})", preset, id));

    // 1. Snapshot every value that the preset may touch.
    let mut snaps: Vec<Snapshot> = Vec::new();
    for t in tweaks {
        snapshot_tweak(t, log, &mut snaps);
    }

    // 2. Apply tweaks, collecting individual results.
    let mut results = Vec::new();
    for t in tweaks {
        match apply_tweak(t, log) {
            Ok(()) => {
                log.success("log.preset.tweak", format!("Tweak {} applied", t));
                results.push(PresetTweakResult { tweak_id: t.to_string(), ok: true, detail: None });
            }
            Err(e) => {
                log.warn("log.preset.tweak_failed", format!("Tweak {} failed: {}", t, e));
                results.push(PresetTweakResult { tweak_id: t.to_string(), ok: false, detail: Some(e.to_string()) });
            }
        }
    }

    // 3. Persist the backup even when some tweaks failed, so partial changes can be reverted.
    let file = PresetBackupFile {
        id: id.clone(),
        preset: preset.to_string(),
        created_at: created_at.clone(),
        reverted_at: None,
        tweak_ids: results.iter().filter(|r| r.ok).map(|r| r.tweak_id.clone()).collect(),
        snapshots: snaps,
    };
    save_backup(&file)?;
    log.success("log.preset.saved", format!("Preset backup saved: {}", id));

    Ok(PresetApplyResult { backup_id: id, preset: preset.to_string(), created_at, results })
}

pub fn backups() -> AppResult<PresetBackups> {
    let dir = paths::backups_dir();
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with("preset-") || !name.ends_with(".json") {
                continue;
            }
            let Ok(text) = fs::read_to_string(e.path()) else { continue };
            let Ok(file) = serde_json::from_str::<PresetBackupFile>(&text) else { continue };
            out.push(PresetBackupSummary {
                id: file.id,
                preset: file.preset,
                created_at: file.created_at,
                reverted_at: file.reverted_at,
                tweak_ids: file.tweak_ids,
            });
        }
    }
    out.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
    Ok(PresetBackups { backups: out })
}

fn restore_snapshot(snap: &Snapshot, log: &mut Logger) -> PresetTweakResult {
    let label = match snap.kind.as_str() {
        "power_plan" => "power_plan".to_string(),
        "core_parking" => "core_parking".to_string(),
        _ => format!("reg:{}", snap.name.as_deref().unwrap_or("?")),
    };
    let outcome: AppResult<()> = (|| {
        match snap.kind.as_str() {
            "dword" => {
                let root = RegRoot::parse(snap.root.as_deref().unwrap_or("")).ok_or_else(|| AppError::code("err.parse"))?;
                let path = snap.path.as_deref().unwrap_or("");
                let name = snap.name.as_deref().unwrap_or("");
                if snap.existed.unwrap_or(false) {
                    apply_reg_dword(root, path, name, snap.dword.unwrap_or(0), log)?;
                } else {
                    log.info("log.preset.reg_remove", format!("Removing {}\\{}", path, name));
                    reg::delete_value(root.key(), path, name, View::Default)?;
                }
                Ok(())
            }
            "sz" => {
                let root = RegRoot::parse(snap.root.as_deref().unwrap_or("")).ok_or_else(|| AppError::code("err.parse"))?;
                let path = snap.path.as_deref().unwrap_or("");
                let name = snap.name.as_deref().unwrap_or("");
                if snap.existed.unwrap_or(false) {
                    apply_reg_sz(root, path, name, snap.sz.as_deref().unwrap_or(""), log)?;
                } else {
                    log.info("log.preset.reg_remove", format!("Removing {}\\{}", path, name));
                    reg::delete_value(root.key(), path, name, View::Default)?;
                }
                Ok(())
            }
            "power_plan" => {
                let guid = snap.guid.as_deref().unwrap_or("");
                power::set_scheme(guid, log).map(|_| ())
            }
            "core_parking" => {
                match &snap.core_state {
                    Some(state) => {
                        power::apply_core_values(Some(&state.active_scheme), state.ac, state.dc, log)?;
                        power::write_core_state(state)?;
                        log.success("log.power.core_reset", format!("Restored core parking state: AC={:?} DC={:?}", state.ac, state.dc));
                    }
                    None => {
                        power::reset_core_parking(log)?;
                    }
                }
                Ok(())
            }
            other => Err(AppError::new("err.parse", format!("Unknown snapshot kind: {}", other))),
        }
    })();
    match outcome {
        Ok(()) => PresetTweakResult { tweak_id: label, ok: true, detail: None },
        Err(e) => PresetTweakResult { tweak_id: label, ok: false, detail: Some(e.to_string()) },
    }
}

pub fn revert(backup_id: &str, log: &mut Logger) -> AppResult<PresetRevertResult> {
    let mut file = load_backup(backup_id)?;
    if file.reverted_at.is_some() {
        return Err(AppError::new("err.invalid_request", "This backup was already reverted"));
    }
    log.info("log.preset.revert", format!("Reverting preset backup {} ({})", file.id, file.preset));
    let mut restored = Vec::new();
    // Restore in reverse order so later changes to the same value are undone first.
    for snap in file.snapshots.iter().rev() {
        if !valid_snapshot_tweak(snap) {
            continue;
        }
        let r = restore_snapshot(snap, log);
        if r.ok {
            log.success("log.preset.restored", format!("Restored {}", r.tweak_id));
        } else {
            log.warn("log.preset.restore_failed", format!("Could not restore {}: {:?}", r.tweak_id, r.detail));
        }
        restored.push(r);
    }
    file.reverted_at = Some(paths::now_iso());
    save_backup(&file)?;
    log.success("log.preset.reverted", format!("Preset backup {} reverted", file.id));
    Ok(PresetRevertResult { backup_id: file.id, restored })
}

fn valid_snapshot_tweak(s: &Snapshot) -> bool {
    matches!(s.kind.as_str(), "dword" | "sz" | "power_plan" | "core_parking")
}

#[allow(dead_code)]
fn _unused(_t: &str) -> bool {
    valid_tweak(_t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_path_rejects_traversal_and_bad_ids() {
        assert!(backup_path("preset-20250101-120000-1").is_ok());
        assert!(backup_path("..\\preset-evil").is_err());
        assert!(backup_path("preset-../../evil").is_err());
        assert!(backup_path("other-1").is_err());
        assert!(backup_path("").is_err());
        assert!(backup_path("preset-").is_err());
    }
}
