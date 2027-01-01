//! Windows System Restore management through the built-in PowerShell cmdlets
//! (`Checkpoint-Computer`, `Enable-ComputerRestore`, `Restore-Computer`) and
//! `vssadmin`. Every command is logged before it runs.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::types::{RestoreData, RestorePoint, RestoreStarted};
use crate::util::{parse_ps_json, run_cmd, run_ps, run_ps_env, Logger};
use crate::win;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PsRestorePoint {
    sequence: i64,
    #[serde(default)]
    description: String,
    #[serde(default)]
    created_at: String,
    #[serde(rename = "type", default)]
    restore_type: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PsRestoreData {
    #[serde(default)]
    protection_enabled: bool,
    #[serde(default)]
    points: Vec<PsRestorePoint>,
}

fn query_script() -> &'static str {
    r#"
$ErrorActionPreference = 'SilentlyContinue'
$pts = @(Get-ComputerRestorePoint | ForEach-Object {
  $created = ''
  try { $created = [Management.ManagementDateTimeConverter]::ToDateTime($_.CreationTime).ToString('o') } catch { $created = [string]$_.CreationTime }
  [pscustomobject]@{
    sequence = [int]$_.SequenceNumber
    description = [string]$_.Description
    createdAt = $created
    type = [int]$_.RestorePointType
  }
})
$prot = $null
try {
  $sr = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore' -Name RPSessionInterval -ErrorAction SilentlyContinue
  if ($sr) { $prot = $sr.RPSessionInterval }
} catch {}
if ($null -eq $prot) {
  try {
    $cfg = Get-CimInstance -Namespace root/default -ClassName SystemRestoreConfig -ErrorAction SilentlyContinue
    if ($cfg) { $prot = $cfg.RPSessionInterval }
  } catch {}
}
$enabled = ($null -ne $prot -and [int]$prot -eq 1)
[pscustomobject]@{ protectionEnabled = [bool]$enabled; points = $pts } | ConvertTo-Json -Depth 6 -Compress
"#
}

pub fn list(log: &mut Logger) -> AppResult<RestoreData> {
    let out = run_ps(log, query_script())?;
    let text = out.combined();
    let json = parse_ps_json(&text).ok_or_else(|| {
        AppError::new("err.parse", "Could not parse System Restore data").detail(out.stderr.trim().to_string())
    })?;
    let parsed: PsRestoreData = serde_json::from_value(json)?;
    let mut points: Vec<RestorePoint> = parsed
        .points
        .into_iter()
        .map(|p| RestorePoint {
            sequence: p.sequence.max(0) as u32,
            description: p.description,
            created_at: p.created_at,
            restore_type: p.restore_type.max(0) as u32,
        })
        .collect();
    points.sort_by(|a, b| b.sequence.cmp(&a.sequence));
    Ok(RestoreData {
        protection_enabled: parsed.protection_enabled,
        points,
        system_drive: sys_drive(),
    })
}

fn sys_drive() -> String {
    format!("{}:\\", paths::system_drive())
}

pub fn enable(log: &mut Logger) -> AppResult<RestoreData> {
    let drive = sys_drive();
    // Pass the drive as a literal after validating it is a simple X:\ pattern.
    if drive.len() != 3 || !drive.ends_with(":\\") {
        return Err(AppError::new("err.invalid_path", "Unexpected system drive"));
    }
    let script = format!("Enable-ComputerRestore -Drive '{}'", drive);
    let out = run_ps(log, &script)?;
    if !out.ok {
        return Err(AppError::new("err.command_failed", "Could not enable System Protection").detail(out.combined()));
    }
    log.success("log.restore.protection", format!("System protection enabled on {}", drive));
    list(log)
}

pub fn create(description: &str, log: &mut Logger) -> AppResult<RestoreData> {
    let desc: String = description.trim().chars().filter(|c| !c.is_control()).take(200).collect();
    if desc.is_empty() {
        return Err(AppError::new("err.invalid_request", "Restore point description is empty"));
    }
    let script = "Checkpoint-Computer -Description $env:SC_RESTORE_DESC -RestorePointType 'MODIFY_SETTINGS' -ErrorAction Stop";
    let out = run_ps_env(log, script, &[("SC_RESTORE_DESC", desc.as_str())])?;
    if !out.ok {
        return Err(AppError::new("err.restore_point_failed", "Checkpoint-Computer failed").detail(out.combined()));
    }
    log.success("log.restore.created", format!("Restore point created: {}", desc));
    list(log)
}

pub fn delete_all(log: &mut Logger) -> AppResult<RestoreData> {
    let drive = paths::system_drive();
    let target = format!("/for={}:", drive);
    let out = run_cmd(log, "vssadmin.exe", &["delete", "shadows", &target, "/all", "/quiet"])?;
    if !out.ok {
        return Err(AppError::new("err.command_failed", "vssadmin delete shadows failed").detail(out.combined()));
    }
    log.success("log.restore.deleted", "Deleted all restore points and shadow copies".to_string());
    list(log)
}

pub fn restore(sequence: u32, log: &mut Logger) -> AppResult<RestoreStarted> {
    if sequence == 0 {
        return Err(AppError::new("err.invalid_request", "Invalid restore point sequence number"));
    }
    let script = format!("Restore-Computer -RestorePoint {} -Confirm:$false -ErrorAction Stop", sequence);
    let out = run_ps(log, &script)?;
    if !out.ok {
        return Err(AppError::new("err.restore_failed", "Restore-Computer failed").detail(out.combined()));
    }
    log.success("log.restore.started", format!("System Restore to point {} was started; Windows will restart", sequence));
    Ok(RestoreStarted { started: true })
}

pub fn open_ui(log: &mut Logger) -> AppResult<()> {
    log.cmd("rstrui.exe".to_string(), None);
    match win::shell_execute_ex(Some("open"), "rstrui.exe", None, win::SW_SHOWNORMAL) {
        Ok(_) => Ok(()),
        Err(win::LaunchError::Cancelled) => Err(AppError::code("err.elevation_cancelled")),
        Err(win::LaunchError::Failed(code)) => {
            Err(AppError::new("err.command_failed", format!("Could not start rstrui.exe (error {})", code)))
        }
    }
}

#[allow(dead_code)]
pub fn _unused() {
    let _ = paths::state_dir();
}
