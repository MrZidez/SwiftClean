//! Debloater: preinstalled UWP app removal and documented telemetry tweaks.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::reg::{self, View};
use crate::types::{EmptyResult, PresetTweakResult, TelemetryApplyResult, TelemetryStatus, TelemetryTweak, UwpApp, UwpList, UwpRemoveList, UwpRemoveResult};
use crate::util::{parse_ps_json, run_ps_env, Logger};
use serde::{Deserialize, Serialize};
use std::fs;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const PROTECTED_NAMES: &[&str] = &[
    "Microsoft.WindowsStore",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.StorePurchaseApp",
    "Microsoft.Windows.ShellExperienceHost",
    "Microsoft.Windows.StartMenuExperienceHost",
    "Microsoft.Windows.Search",
    "Microsoft.Windows.Cortana",
    "Microsoft.AAD.BrokerPlugin",
    "Microsoft.AccountsControl",
    "Microsoft.LockApp",
    "Microsoft.Windows.SecHealthUI",
    "Microsoft.SecHealthUI",
    "Microsoft.Windows.SecureAssessmentBrowser",
    "Microsoft.WindowsAppRuntime",
    "Microsoft.WindowsNotepad",
    "MicrosoftWindows.CrossDevice",
    "Microsoft.CredDialogHost",
    "Microsoft.ECApp",
    "Microsoft.Winget.Source",
    "Microsoft.Windows.Photos",
    "Microsoft.ScreenSketch",
    "Microsoft.Paint",
    "Microsoft.WindowsCalculator",
    "Microsoft.WindowsTerminal",
    "Microsoft.Windows.DevHome",
    "Microsoft.Windows.OutlookForWindows",
    "Microsoft.OutlookForWindows",
];

const RECOMMENDED_NAMES: &[&str] = &[
    "Microsoft.XboxGamingOverlay",
    "Microsoft.XboxGameOverlay",
    "Microsoft.XboxIdentityProvider",
    "Microsoft.XboxSpeechToTextOverlay",
    "Microsoft.Xbox.TCUI",
    "Microsoft.GamingApp",
    "Microsoft.ZuneMusic",
    "Microsoft.ZuneVideo",
    "Microsoft.BingNews",
    "Microsoft.BingWeather",
    "Microsoft.BingFinance",
    "Microsoft.BingSports",
    "Microsoft.Getstarted",
    "Microsoft.GetHelp",
    "Microsoft.SkypeApp",
    "Microsoft.Microsoft3DViewer",
    "Microsoft.YourPhone",
    "Microsoft.People",
    "Microsoft.MicrosoftSolitaireCollection",
    "Microsoft.MixedReality.Portal",
    "Microsoft.OneConnect",
    "Microsoft.WindowsFeedbackHub",
    "Microsoft.WindowsMaps",
    "Microsoft.MicrosoftOfficeHub",
    "Microsoft.549981C3F5F10",
    "Microsoft.Advertising.Xaml",
    "Microsoft.MicrosoftJournal",
    "Microsoft.NetworkSpeedTest",
    "Microsoft.Wallet",
    "Microsoft.Office.OneNote",
];

fn classify_app(name: &str, is_framework: bool, non_removable: bool) -> &'static str {
    if is_framework || non_removable {
        return "protected";
    }
    let lower = name.to_lowercase();
    for p in PROTECTED_NAMES {
        let pl = p.to_lowercase();
        if lower == pl || lower.starts_with(&format!("{}.", pl)) || (pl.contains("windowsappruntime") && lower.starts_with("microsoft.windowsappruntime")) {
            return "protected";
        }
    }
    // Framework / runtime packages are never offered for removal.
    if lower.contains("vclibs") || lower.starts_with("microsoft.net.native") || lower.starts_with("microsoft.ui.xaml") || lower.contains("appruntime") {
        return "protected";
    }
    for r in RECOMMENDED_NAMES {
        if lower == r.to_lowercase() {
            return "recommended";
        }
    }
    if lower.starts_with("microsoft.xbox") {
        return "recommended";
    }
    "optional"
}

pub fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PsApp {
    #[serde(default)]
    name: String,
    #[serde(default)]
    full_name: String,
    #[serde(default)]
    family_name: String,
    #[serde(default)]
    publisher: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    is_framework: bool,
    #[serde(default)]
    non_removable: bool,
}

fn version_key(v: &str) -> Vec<u32> {
    v.split(['.', '-', '+'])
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u32>().unwrap_or(0))
        .collect()
}

fn newer_version(a: &str, b: &str) -> bool {
    let ka = version_key(a);
    let kb = version_key(b);
    let len = ka.len().max(kb.len());
    for i in 0..len {
        let x = ka.get(i).copied().unwrap_or(0);
        let y = kb.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn list_apps(log: &mut Logger) -> AppResult<UwpList> {
    let script = r#"
$ErrorActionPreference = 'Stop'
$apps = @(Get-AppxPackage -AllUsers | ForEach-Object {
  [pscustomobject]@{
    name = [string]$_.Name
    fullName = [string]$_.PackageFullName
    familyName = [string]$_.PackageFamilyName
    publisher = [string]$_.Publisher
    version = [string]$_.Version
    isFramework = [bool]$_.IsFramework
    nonRemovable = [bool]$_.NonRemovable
  }
})
ConvertTo-Json -InputObject $apps -Depth 4 -Compress
"#;
    let out = run_ps_env(log, script, &[("SC_DEBLOAT", "list")])?;
    if !out.ok {
        return Err(AppError::new("err.command_failed", "Could not list Appx packages").detail(out.combined()));
    }
    let json = parse_ps_json(&out.stdout).unwrap_or(serde_json::Value::Array(vec![]));
    let parsed: Vec<PsApp> = serde_json::from_value(json).unwrap_or_default();
    let mut by_name: std::collections::BTreeMap<String, UwpApp> = std::collections::BTreeMap::new();
    for a in parsed.into_iter().filter(|a| !a.name.is_empty()) {
        let cls = classify_app(&a.name, a.is_framework, a.non_removable).to_string();
        let app = UwpApp {
            name: a.name,
            full_name: a.full_name,
            family_name: a.family_name,
            publisher: a.publisher,
            version: a.version,
            is_framework: a.is_framework,
            non_removable: a.non_removable,
            cls,
        };
        match by_name.get(&app.name) {
            Some(existing) if !newer_version(&app.version, &existing.version) => {}
            _ => {
                by_name.insert(app.name.clone(), app);
            }
        }
    }
    let mut apps: Vec<UwpApp> = by_name.into_values().collect();
    apps.sort_by(|a, b| a.cls.cmp(&b.cls).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    log.info("log.debloat.listed", format!("Listed {} Appx packages", apps.len()));
    Ok(UwpList { apps })
}

fn remove_one(name: &str, log: &mut Logger) -> UwpRemoveResult {
    if !valid_package_name(name) {
        return UwpRemoveResult { name: name.to_string(), ok: false, detail: Some("err.invalid_request".to_string()) };
    }
    let script = r#"
$ErrorActionPreference = 'Stop'
$n = $env:SC_APP_NAME
try {
  $pkgs = @(Get-AppxPackage -AllUsers -Name $n)
  if ($pkgs.Count -eq 0) { Write-Output 'ERR: package not found for any user'; exit 0 }
  foreach ($p in $pkgs) {
    try { $p | Remove-AppxPackage -ErrorAction Stop }
    catch {
      try { Remove-AppxPackage -Package $p.PackageFullName -AllUsers -ErrorAction Stop }
      catch { throw }
    }
  }
  try {
    Get-AppxProvisionedPackage -Online | Where-Object { $_.DisplayName -eq $n } | ForEach-Object {
      Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName -ErrorAction SilentlyContinue | Out-Null
    }
  } catch {}
  Write-Output ('OK:' + $pkgs.Count)
} catch {
  Write-Output ('ERR: ' + $_.Exception.Message)
}
"#;
    match run_ps_env(log, script, &[("SC_APP_NAME", name)]) {
        Ok(out) => {
            let text = out.stdout.trim().to_string();
            if text.starts_with("OK:") {
                let count = text.trim_start_matches("OK:").trim().to_string();
                log.success("log.debloat.removed", format!("Removed package {} ({} instance(s))", name, count));
                UwpRemoveResult { name: name.to_string(), ok: true, detail: None }
            } else {
                let msg = if text.starts_with("ERR:") { text.trim_start_matches("ERR:").trim().to_string() } else { out.combined() };
                log.warn("log.debloat.remove_failed", format!("Failed to remove {}: {}", name, msg));
                UwpRemoveResult { name: name.to_string(), ok: false, detail: Some(msg) }
            }
        }
        Err(e) => UwpRemoveResult { name: name.to_string(), ok: false, detail: Some(e.to_string()) },
    }
}

pub fn remove_apps(names: &[String], log: &mut Logger) -> AppResult<UwpRemoveList> {
    if names.is_empty() {
        return Err(AppError::code("err.invalid_request"));
    }
    if names.len() > 100 {
        return Err(AppError::new("err.invalid_request", "Too many packages in one request"));
    }
    // Re-validate against the live package list: protected and framework packages are refused.
    let listed = list_apps(log)?;
    let mut results = Vec::new();
    for name in names {
        let Some(app) = listed.apps.iter().find(|a| &a.name == name) else {
            results.push(UwpRemoveResult { name: name.clone(), ok: false, detail: Some("package not found".to_string()) });
            continue;
        };
        if app.cls == "protected" || app.is_framework || app.non_removable {
            log.warn("log.debloat.protected", format!("Refused to remove protected package {}", name));
            results.push(UwpRemoveResult { name: name.clone(), ok: false, detail: Some("protected package".to_string()) });
            continue;
        }
        log.info("log.debloat.removing", format!("Removing package {}", name));
        results.push(remove_one(name, log));
    }
    Ok(UwpRemoveList { results })
}

// ------------------------------------------------------------------ telemetry

struct TelemetryDef {
    id: &'static str,
    root: winreg::HKEY,
    path: &'static str,
    name: &'static str,
    title_key: &'static str,
    desc_key: &'static str,
    /// Value that represents the SwiftClean "reduced" profile.
    applied: u32,
    /// Documented Windows default. `None` means "value not present".
    default: Option<u32>,
}

fn telemetry_defs() -> Vec<TelemetryDef> {
    vec![
        TelemetryDef {
            id: "telemetry",
            root: HKEY_LOCAL_MACHINE,
            path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            name: "AllowTelemetry",
            title_key: "debloat.tg.telemetry.title",
            desc_key: "debloat.tg.telemetry.desc",
            applied: 0,
            default: None,
        },
        TelemetryDef {
            id: "ad_id",
            root: HKEY_CURRENT_USER,
            path: r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
            name: "Enabled",
            title_key: "debloat.tg.ad_id.title",
            desc_key: "debloat.tg.ad_id.desc",
            applied: 0,
            default: Some(1),
        },
        TelemetryDef {
            id: "activity",
            root: HKEY_CURRENT_USER,
            path: r"Software\Microsoft\Windows\CurrentVersion\Privacy",
            name: "PublishUserActivities",
            title_key: "debloat.tg.activity.title",
            desc_key: "debloat.tg.activity.desc",
            applied: 0,
            default: Some(1),
        },
        TelemetryDef {
            id: "feedback",
            root: HKEY_CURRENT_USER,
            path: r"Software\Microsoft\SIUF\Rules",
            name: "NumberOfSIUFInPeriod",
            title_key: "debloat.tg.feedback.title",
            desc_key: "debloat.tg.feedback.desc",
            applied: 0,
            default: None,
        },
        TelemetryDef {
            id: "ceip",
            root: HKEY_LOCAL_MACHINE,
            path: r"SOFTWARE\Policies\Microsoft\SQMClient\Windows",
            name: "CEIPEnable",
            title_key: "debloat.tg.ceip.title",
            desc_key: "debloat.tg.ceip.desc",
            applied: 0,
            default: None,
        },
    ]
}

fn backup_file_path() -> std::path::PathBuf {
    paths::backups_dir().join("telemetry-backup.json")
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TelemetryValueSnapshot {
    id: String,
    existed: bool,
    value: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TelemetryBackup {
    created_at: String,
    values: Vec<TelemetryValueSnapshot>,
}

fn read_backup() -> Option<TelemetryBackup> {
    let text = fs::read_to_string(backup_file_path()).ok()?;
    serde_json::from_str(&text).ok()
}

fn tweak_state(def: &TelemetryDef) -> (String, String, &'static str) {
    let cur = reg::get_u32(def.root, def.path, def.name, View::Default);
    let current_str = cur.map(|v| v.to_string()).unwrap_or_default();
    let state = match cur {
        Some(v) if v == def.applied => "applied",
        None => {
            if def.default.is_none() {
                "default"
            } else {
                "default"
            }
        }
        Some(v) => {
            if def.default == Some(v) {
                "default"
            } else {
                "custom"
            }
        }
    };
    let current = if cur.is_some() { current_str } else { String::new() };
    (state.to_string(), current, state)
}

pub fn telemetry_status() -> TelemetryStatus {
    let tweaks = telemetry_defs()
        .iter()
        .map(|d| {
            let (state, current, _) = tweak_state(d);
            TelemetryTweak {
                id: d.id.to_string(),
                state,
                current,
                title_key: d.title_key.to_string(),
                desc_key: d.desc_key.to_string(),
            }
        })
        .collect();
    let backup = read_backup();
    TelemetryStatus {
        tweaks,
        has_backup: backup.is_some(),
        backup_at: backup.map(|b| b.created_at),
    }
}

pub fn telemetry_apply(disable: bool, log: &mut Logger) -> AppResult<TelemetryApplyResult> {
    let defs = telemetry_defs();
    let mut backup_id: Option<String> = None;

    if disable {
        let existing = read_backup();
        if existing.is_none() {
            let values: Vec<TelemetryValueSnapshot> = defs
                .iter()
                .map(|d| TelemetryValueSnapshot {
                    id: d.id.to_string(),
                    existed: reg::value_exists(d.root, d.path, d.name, View::Default),
                    value: reg::get_u32(d.root, d.path, d.name, View::Default),
                })
                .collect();
            let backup = TelemetryBackup { created_at: paths::now_iso(), values };
            let data = serde_json::to_vec_pretty(&backup)?;
            crate::util::atomic_write(&backup_file_path(), &data)?;
            log.info("log.debloat.telemetry_backup", format!("Saved telemetry backup at {}", backup.created_at));
        }
    }

    let backup = read_backup();
    if !disable && backup.is_some() {
        backup_id = Some("telemetry-backup".to_string());
    }

    let mut results = Vec::new();
    let mut all_ok = true;
    for d in &defs {
        let outcome: AppResult<()> = (|| {
            if disable {
                log.info("log.debloat.reg", format!("Setting {}\\{} = {} (DWORD)", d.path, d.name, d.applied));
                reg::set_u32(d.root, d.path, d.name, d.applied, View::Default)
            } else if let Some(b) = &backup {
                if let Some(snap) = b.values.iter().find(|v| v.id == d.id) {
                    if snap.existed {
                        let val = snap.value.unwrap_or(d.default.unwrap_or(0));
                        log.info("log.debloat.reg", format!("Restoring {}\\{} = {} (DWORD)", d.path, d.name, val));
                        reg::set_u32(d.root, d.path, d.name, val, View::Default)
                    } else {
                        log.info("log.debloat.reg_remove", format!("Removing {}\\{}", d.path, d.name));
                        reg::delete_value(d.root, d.path, d.name, View::Default)
                    }
                } else {
                    match d.default {
                        Some(v) => reg::set_u32(d.root, d.path, d.name, v, View::Default),
                        None => reg::delete_value(d.root, d.path, d.name, View::Default),
                    }
                }
            } else {
                match d.default {
                    Some(v) => {
                        log.info("log.debloat.reg", format!("Setting default {}\\{} = {} (DWORD)", d.path, d.name, v));
                        reg::set_u32(d.root, d.path, d.name, v, View::Default)
                    }
                    None => {
                        log.info("log.debloat.reg_remove", format!("Removing {}\\{}", d.path, d.name));
                        reg::delete_value(d.root, d.path, d.name, View::Default)
                    }
                }
            }
        })();
        match outcome {
            Ok(()) => results.push(PresetTweakResult { tweak_id: d.id.to_string(), ok: true, detail: None }),
            Err(e) => {
                all_ok = false;
                log.warn("log.debloat.tg_failed", format!("Telemetry tweak {} failed: {}", d.id, e));
                results.push(PresetTweakResult { tweak_id: d.id.to_string(), ok: false, detail: Some(e.to_string()) });
            }
        }
    }
    // A completed restore consumes the snapshot so the next disable takes a
    // fresh backup instead of reusing stale pre-restore values.
    if !disable && backup.is_some() && all_ok {
        let _ = fs::remove_file(backup_file_path());
    }
    if disable {
        log.success("log.debloat.telemetry_applied", "Telemetry reduction profile applied".to_string());
    } else {
        log.success("log.debloat.telemetry_restored", "Telemetry settings restored".to_string());
    }
    Ok(TelemetryApplyResult { backup_id, results })
}

#[allow(dead_code)]
fn _unused() -> EmptyResult {
    EmptyResult {}
}
