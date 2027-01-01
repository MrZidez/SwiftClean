use crate::paths;
use crate::reg::{self, View};
use crate::types::{DeviceType, DiskInfo, SystemOverview};
use crate::win;
use std::ffi::c_void;
use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER};

pub struct BatteryStatus {
    pub has_battery: bool,
    pub percent: Option<u8>,
    pub charging: bool,
    pub on_ac: bool,
}

const CV: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

pub fn read_battery() -> BatteryStatus {
    unsafe {
        let mut s: win::SYSTEM_POWER_STATUS = std::mem::zeroed();
        if win::GetSystemPowerStatus(&mut s) == 0 {
            return BatteryStatus { has_battery: false, percent: None, charging: false, on_ac: true };
        }
        const BATTERY_FLAG_NO_BATTERY: u8 = 128;
        const BATTERY_FLAG_CHARGING: u8 = 8;
        let has_battery = (s.BatteryFlag & BATTERY_FLAG_NO_BATTERY) == 0 && s.BatteryLifePercent <= 100;
        let percent = if has_battery { Some(s.BatteryLifePercent) } else { None };
        let charging = has_battery && (s.BatteryFlag & BATTERY_FLAG_CHARGING) != 0;
        // ACLineStatus: 0 = offline (battery), 1 = online, 255 = unknown.
        let on_ac = if has_battery { s.ACLineStatus != 0 } else { true };
        BatteryStatus { has_battery, percent, charging, on_ac }
    }
}

pub fn device_type() -> DeviceType {
    let b = read_battery();
    if !b.has_battery {
        DeviceType::Desktop
    } else if b.on_ac {
        DeviceType::LaptopAc
    } else {
        DeviceType::LaptopBattery
    }
}

/// Returns (physical cores, logical processors).
pub fn cpu_counts() -> (u32, u32) {
    unsafe {
        let logical = win::GetActiveProcessorCount(win::ALL_PROCESSOR_GROUPS).max(1);
        let mut len: u32 = 0;
        win::GetLogicalProcessorInformationEx(0, std::ptr::null_mut(), &mut len);
        if len == 0 {
            let env = std::env::var("NUMBER_OF_PROCESSORS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(logical);
            return (env.min(logical).max(1), env.max(1));
        }
        let mut buf = vec![0u8; len as usize];
        if win::GetLogicalProcessorInformationEx(0, buf.as_mut_ptr() as *mut c_void, &mut len) == 0 {
            return (logical, logical);
        }
        let mut physical = 0u32;
        let mut offset = 0usize;
        while offset + 8 <= len as usize {
            let header = &*(buf.as_ptr().add(offset) as *const win::SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX_HEADER);
            if header.Size == 0 {
                break;
            }
            if header.Relationship == 0 {
                physical += 1;
            }
            offset += header.Size as usize;
        }
        if physical == 0 {
            physical = logical;
        }
        (physical, logical)
    }
}

pub fn memory() -> (u64, u64) {
    unsafe {
        let mut m: win::MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<win::MEMORYSTATUSEX>() as u32;
        if win::GlobalMemoryStatusEx(&mut m) == 0 {
            return (0, 0);
        }
        (m.ullTotalPhys, m.ullTotalPhys.saturating_sub(m.ullAvailPhys))
    }
}

pub fn fixed_disks() -> Vec<DiskInfo> {
    let mut out = Vec::new();
    unsafe {
        let mut buf = [0u16; 512];
        let n = win::GetLogicalDriveStringsW(buf.len() as u32, buf.as_mut_ptr());
        if n == 0 {
            return out;
        }
        let mut start = 0usize;
        let mut i = 0usize;
        while i < n as usize && i < buf.len() {
            if buf[i] == 0 {
                if i > start {
                    let mount = win::from_wide(&buf[start..=i]);
                    let mount_clean = if mount.ends_with('\\') && mount.len() >= 2 { mount[..2].to_string() } else { mount.clone() };
                    let mount_w = win::wide(&format!("{}\\", mount_clean));
                    // DRIVE_FIXED = 3
                    if win::GetDriveTypeW(mount_w.as_ptr()) == 3 {
                        let mut avail: u64 = 0;
                        let mut total: u64 = 0;
                        let mut free: u64 = 0;
                        if win::GetDiskFreeSpaceExW(mount_w.as_ptr(), &mut avail, &mut total, &mut free) != 0 {
                            let mut label_buf = [0u16; 261];
                            let label_ok = win::GetVolumeInformationW(
                                mount_w.as_ptr(),
                                label_buf.as_mut_ptr(),
                                label_buf.len() as u32,
                                std::ptr::null_mut(),
                                std::ptr::null_mut(),
                                std::ptr::null_mut(),
                                std::ptr::null_mut(),
                                0,
                            );
                            let label = if label_ok != 0 { win::from_wide(&label_buf) } else { String::new() };
                            out.push(DiskInfo {
                                mount: format!("{}\\", mount_clean),
                                label,
                                total_bytes: total,
                                free_bytes: free,
                            });
                        }
                    }
                }
                start = i + 1;
            }
            i += 1;
        }
    }
    out
}

pub fn os_name() -> String {
    reg::get_string(HKEY_LOCAL_MACHINE, CV, "ProductName", View::Default).unwrap_or_else(|| "Windows".to_string())
}

pub fn os_build() -> String {
    let build = reg::get_string(HKEY_LOCAL_MACHINE, CV, "CurrentBuildNumber", View::Default).unwrap_or_default();
    let ubr = reg::get_u32(HKEY_LOCAL_MACHINE, CV, "UBR", View::Default);
    match (build.is_empty(), ubr) {
        (false, Some(u)) => format!("{}.{}", build, u),
        (false, None) => build,
        (true, Some(u)) => format!("{}", u),
        (true, None) => String::new(),
    }
}

pub fn os_display_version() -> String {
    reg::get_string(HKEY_LOCAL_MACHINE, CV, "DisplayVersion", View::Default)
        .or_else(|| reg::get_string(HKEY_LOCAL_MACHINE, CV, "ReleaseId", View::Default))
        .unwrap_or_default()
}

pub fn cpu_name() -> String {
    reg::get_string(
        HKEY_LOCAL_MACHINE,
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
        View::Default,
    )
    .map(|s| s.trim().to_string())
    .unwrap_or_default()
}

pub fn system_drive() -> String {
    format!("{}\\", paths::system_drive())
}

pub fn system_overview() -> SystemOverview {
    let battery = read_battery();
    let (physical, logical) = cpu_counts();
    let (ram_total, ram_used) = memory();
    let device_type = if !battery.has_battery {
        DeviceType::Desktop
    } else if battery.on_ac {
        DeviceType::LaptopAc
    } else {
        DeviceType::LaptopBattery
    };
    SystemOverview {
        device_type,
        hostname: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".to_string()),
        username: std::env::var("USERNAME").unwrap_or_else(|_| "User".to_string()),
        os_name: os_name(),
        os_build: os_build(),
        os_display_version: os_display_version(),
        cpu_name: cpu_name(),
        cores_physical: physical,
        cores_logical: logical,
        ram_total_bytes: ram_total,
        ram_used_bytes: ram_used,
        disks: fixed_disks(),
        battery_percent: battery.percent,
        battery_charging: battery.charging,
        has_battery: battery.has_battery,
        on_ac: battery.on_ac,
        uptime_secs: win::get_tick_count64() / 1000,
    }
}

/// True when the current user has the "Game" / console session? Unused placeholder removed.
#[allow(dead_code)]
fn _unused() {
    let _ = HKEY_CURRENT_USER;
}
