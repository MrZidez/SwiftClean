//! Power plans, CPU core parking and device-specific recommendations.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::sysinfo;
use crate::types::{CoreParkingInfo, PowerOverview, PowerScheme, SetSchemeResult};
use crate::util::{is_valid_guid, Logger};
use serde::{Deserialize, Serialize};
use std::fs;

pub const GUID_HIGH: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const GUID_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const GUID_SAVER: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreParkingState {
    pub ac: Option<u32>,
    pub dc: Option<u32>,
    pub active_scheme: String,
    pub saved_at: String,
}

fn core_state_path() -> std::path::PathBuf {
    paths::state_dir().join("core-parking.json")
}

pub fn read_core_state() -> Option<CoreParkingState> {
    let data = fs::read_to_string(core_state_path()).ok()?;
    serde_json::from_str::<CoreParkingState>(&data).ok()
}

pub fn write_core_state(state: &CoreParkingState) -> AppResult<()> {
    let data = serde_json::to_vec_pretty(state)?;
    crate::util::atomic_write(&core_state_path(), &data)
}

pub fn remove_core_state() {
    let _ = fs::remove_file(core_state_path());
}

fn is_guid_bytes(b: &[u8]) -> bool {
    if b.len() != 36 {
        return false;
    }
    for (i, c) in b.iter().enumerate() {
        match i {
            8 | 13 | 18 | 23 => {
                if *c != b'-' {
                    return false;
                }
            }
            _ => {
                if !c.is_ascii_hexdigit() {
                    return false;
                }
            }
        }
    }
    true
}

fn first_guid(line: &str) -> Option<String> {
    let b = line.as_bytes();
    if b.len() < 36 {
        return None;
    }
    // Work on raw bytes so non-ASCII characters (localized scheme names) can
    // never cause a slice on a non-char boundary.
    for i in 0..=b.len() - 36 {
        let cand = &b[i..i + 36];
        if is_guid_bytes(cand) {
            let s = std::str::from_utf8(cand).ok()?;
            if is_valid_guid(s) {
                return Some(s.to_string());
            }
        }
    }
    None
}

pub fn list_schemes(log: &mut Logger) -> AppResult<Vec<PowerScheme>> {
    let out = crate::util::run_cmd(log, "powercfg.exe", &["/list"])?;
    let text = out.combined();
    let mut schemes = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        let Some(guid) = first_guid(line) else { continue };
        let active = line.ends_with('*');
        let name = match (line.rfind('('), line.rfind(')')) {
            (Some(a), Some(b)) if b > a => line[a + 1..b].trim().to_string(),
            _ => guid.clone(),
        };
        let cleaned = name.trim_end_matches('*').trim().to_string();
        schemes.push(PowerScheme { guid, name: cleaned, active });
    }
    Ok(schemes)
}

pub fn active_scheme(log: &mut Logger) -> AppResult<String> {
    let out = crate::util::run_cmd(log, "powercfg.exe", &["/getactivescheme"])?;
    first_guid(&out.combined()).ok_or_else(|| AppError::new("err.parse", "Could not determine the active power plan"))
}

fn parse_hex_after(line: &str) -> Option<u32> {
    let idx = line.rfind("0x").or_else(|| line.rfind("0X"));
    let s = &line[idx? + 2..];
    let hex: String = s.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    u32::from_str_radix(&hex, 16).ok()
}

/// Reads the current CPMINCORES AC/DC values of the active power plan.
pub fn read_core_parking(log: &mut Logger) -> AppResult<(Option<u32>, Option<u32>)> {
    let out = crate::util::run_cmd(log, "powercfg.exe", &["/q", "SCHEME_CURRENT", "SUB_PROCESSOR", "CPMINCORES"])?;
    let text = out.combined();
    let mut ac = None;
    let mut dc = None;
    for line in text.lines() {
        let lower = line.to_lowercase();
        if lower.contains("ac power setting") {
            ac = parse_hex_after(line);
        } else if lower.contains("dc power setting") {
            dc = parse_hex_after(line);
        }
    }
    Ok((ac, dc))
}

/// Applies core parking values to a specific scheme (or the active one when
/// `scheme` is None) and reactivates the current scheme so Windows picks it up.
pub fn apply_core_values(scheme: Option<&str>, ac: Option<u32>, dc: Option<u32>, log: &mut Logger) -> AppResult<()> {
    let target = scheme.unwrap_or("SCHEME_CURRENT");
    let mut changed = false;
    if let Some(v) = ac {
        // 0 is a valid stored original value and must round-trip on restore.
        if v > 100 {
            return Err(AppError::new("err.invalid_request", "Core parking value must be between 0 and 100"));
        }
        let val = v.to_string();
        let out = crate::util::run_cmd(log, "powercfg.exe", &["/setacvalueindex", target, "SUB_PROCESSOR", "CPMINCORES", &val])?;
        if !out.ok {
            return Err(AppError::new("err.command_failed", format!("powercfg /setacvalueindex failed: {}", out.combined())));
        }
        changed = true;
    }
    if let Some(v) = dc {
        if v > 100 {
            return Err(AppError::new("err.invalid_request", "Core parking value must be between 0 and 100"));
        }
        let val = v.to_string();
        let out = crate::util::run_cmd(log, "powercfg.exe", &["/setdcvalueindex", target, "SUB_PROCESSOR", "CPMINCORES", &val])?;
        if !out.ok {
            return Err(AppError::new("err.command_failed", format!("powercfg /setdcvalueindex failed: {}", out.combined())));
        }
        changed = true;
    }
    if changed {
        let out = crate::util::run_cmd(log, "powercfg.exe", &["/setactive", "SCHEME_CURRENT"])?;
        if !out.ok {
            return Err(AppError::new("err.command_failed", format!("powercfg /setactive failed: {}", out.combined())));
        }
    }
    Ok(())
}

/// Snapshots the previous core-parking values (once) and applies new ones.
pub fn set_core_parking(ac: Option<u32>, dc: Option<u32>, log: &mut Logger) -> AppResult<CoreParkingInfo> {
    if ac.is_none() && dc.is_none() {
        return Err(AppError::new("err.invalid_request", "No core parking values supplied"));
    }
    if ac.is_some_and(|v| v == 0 || v > 100) || dc.is_some_and(|v| v == 0 || v > 100) {
        return Err(AppError::new("err.invalid_request", "Core parking value must be between 1 and 100"));
    }
    if read_core_state().is_none() {
        let active = active_scheme(log)?;
        let (cur_ac, cur_dc) = read_core_parking(log)?;
        let state = CoreParkingState {
            ac: cur_ac,
            dc: cur_dc,
            active_scheme: active,
            saved_at: paths::now_iso(),
        };
        write_core_state(&state)?;
        log.info("log.power.snapshot", format!("Saved original core parking values: AC={:?} DC={:?}", cur_ac, cur_dc));
    }
    apply_core_values(None, ac, dc, log)?;
    let (cur_ac, cur_dc) = read_core_parking(log)?;
    log.success("log.power.core_parking", format!("Core parking set: AC={:?} DC={:?}", cur_ac, cur_dc));
    Ok(CoreParkingInfo { ac: cur_ac.or(ac), dc: cur_dc.or(dc), has_original: read_core_state().is_some() })
}

/// Restores the values saved before the first SwiftClean override.
pub fn reset_core_parking(log: &mut Logger) -> AppResult<CoreParkingInfo> {
    if let Some(state) = read_core_state() {
        apply_core_values(Some(&state.active_scheme), state.ac, state.dc, log)?;
        remove_core_state();
        log.success("log.power.core_reset", format!("Restored original core parking values: AC={:?} DC={:?}", state.ac, state.dc));
    } else {
        log.info("log.power.core_reset", "No saved core parking values to restore".to_string());
    }
    let (cur_ac, cur_dc) = read_core_parking(log).unwrap_or((None, None));
    Ok(CoreParkingInfo { ac: cur_ac, dc: cur_dc, has_original: read_core_state().is_some() })
}

pub fn core_parking_info(log: &mut Logger) -> CoreParkingInfo {
    let state = read_core_state();
    if state.is_some() {
        // With an override stored, report the state that would be restored as
        // the displayed value only when the current value cannot be read.
        match read_core_parking(log) {
            Ok((ac, dc)) => CoreParkingInfo { ac, dc, has_original: true },
            Err(_) => {
                let s = state.unwrap();
                CoreParkingInfo { ac: s.ac, dc: s.dc, has_original: true }
            }
        }
    } else {
        let (ac, dc) = read_core_parking(log).unwrap_or((None, None));
        CoreParkingInfo { ac, dc, has_original: false }
    }
}

pub fn set_scheme(guid: &str, log: &mut Logger) -> AppResult<SetSchemeResult> {
    let g = guid.trim().to_lowercase();
    if !is_valid_guid(&g) {
        return Err(AppError::new("err.invalid_request", "Invalid power plan GUID"));
    }
    let out = crate::util::run_cmd(log, "powercfg.exe", &["/setactive", &g])?;
    if !out.ok {
        return Err(AppError::new("err.command_failed", format!("powercfg /setactive failed: {}", out.combined())));
    }
    log.success("log.power.scheme", format!("Activated power plan {}", g));
    let active = active_scheme(log).unwrap_or(g);
    Ok(SetSchemeResult { active_guid: active })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_guid_from_localized_lines_without_panicking() {
        let line = "GUID схемы электропитания: 381b4222-f694-41f0-9685-ff5bb260df2e  (Сбалансированная) *";
        assert_eq!(first_guid(line).as_deref(), Some("381b4222-f694-41f0-9685-ff5bb260df2e"));
        assert!(first_guid("电源方案 GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (高性能)").is_some());
        assert!(first_guid("no guid here").is_none());
        assert!(first_guid("ééééééééééééééééééééééééééééééééééééé").is_none());
    }

    #[test]
    fn guid_byte_validator_rejects_bad_input() {
        assert!(is_guid_bytes(b"381b4222-f694-41f0-9685-ff5bb260df2e"));
        assert!(!is_guid_bytes(b"381b4222_f694-41f0-9685-ff5bb260df2e"));
        assert!(!is_guid_bytes(b"short"));
    }
}

pub fn overview(log: &mut Logger) -> PowerOverview {
    let battery = sysinfo::read_battery();
    let device_type = sysinfo::device_type();
    let (physical, logical) = sysinfo::cpu_counts();
    let (ram_total, _) = sysinfo::memory();
    let schemes = list_schemes(log).unwrap_or_default();
    let active_scheme = schemes.iter().find(|s| s.active).map(|s| s.guid.clone());
    let core_parking = core_parking_info(log);
    let heavy_startup = crate::startup::heavy_startup(log);
    PowerOverview {
        device_type,
        has_battery: battery.has_battery,
        battery_percent: battery.percent,
        battery_charging: battery.charging,
        on_ac: battery.on_ac,
        cpu_name: sysinfo::cpu_name(),
        cores_physical: physical,
        cores_logical: logical,
        ram_total_bytes: ram_total,
        schemes,
        active_scheme,
        core_parking,
        heavy_startup,
    }
}
