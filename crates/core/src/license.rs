//! Windows license status and activation via the built-in `slmgr.vbs`.
//!
//! SwiftClean only talks to Microsoft's own licensing tooling (`slmgr.vbs`,
//! `slui.exe`) and WMI. It never bypasses activation or patches system files.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::types::{LicenseCommandResult, LicenseInfo};
use crate::util::{parse_ps_json, run_ps_env, Logger};
use crate::win;
use serde::Deserialize;

fn valid_key(key: &str) -> bool {
    let k = key.trim();
    if k.len() != 29 {
        return false;
    }
    k.split('-').count() == 5
        && k.split('-').all(|p| p.len() == 5 && p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()))
}

pub fn validate_key(key: &str) -> AppResult<String> {
    let k = key.trim().to_uppercase();
    if !valid_key(&k) {
        return Err(AppError::new("err.invalid_key", "The product key must be in XXXXX-XXXXX-XXXXX-XXXXX-XXXXX format"));
    }
    Ok(k)
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PsLicense {
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    license_status: u32,
    #[serde(default)]
    partial_product_key: String,
    #[serde(default)]
    grace_period_remaining: u32,
    #[serde(default)]
    evaluation_end: Option<String>,
    #[serde(default)]
    channel: String,
    #[serde(default)]
    kms_machine: String,
}

fn friendly_channel(raw: &str, description: &str) -> String {
    let c = if raw.trim().is_empty() { description } else { raw };
    let lower = c.to_lowercase();
    if lower.contains("volume:gvlk") || lower.contains("volume_kmsclient") || lower.contains("kmsclient") {
        "Volume:GVLK".to_string()
    } else if lower.contains("volume:mak") || lower.contains("volume_mak") {
        "Volume:MAK".to_string()
    } else if lower.contains("oem:dm") || lower.contains("oem_dm") {
        "OEM:DM".to_string()
    } else if lower.contains("oem:none") || lower.contains("oem_none") {
        "OEM:NONSLP".to_string()
    } else if lower.contains("oem:slp") || lower.contains("oem_slp") {
        "OEM:SLP".to_string()
    } else if lower.contains("retail") {
        "Retail".to_string()
    } else if lower.starts_with("volume") {
        "Volume".to_string()
    } else {
        c.trim().to_string()
    }
}

pub fn status(log: &mut Logger) -> AppResult<LicenseInfo> {
    let script = r#"
$ErrorActionPreference = 'Stop'
$appId = '55c92734-d682-4d71-983e-d6ec3f16059f'
$prods = @(Get-CimInstance -ClassName SoftwareLicensingProduct -Filter "PartialProductKey IS NOT NULL AND ApplicationId='$appId'" | Where-Object { $_.Name -like 'Windows*' })
if ($prods.Count -eq 0) {
  $prods = @(Get-CimInstance -ClassName SoftwareLicensingProduct -Filter "PartialProductKey IS NOT NULL AND ApplicationId='$appId'")
}
$p = $prods | Where-Object { $_.LicenseStatus -eq 1 } | Select-Object -First 1
if (-not $p) { $p = $prods | Select-Object -First 1 }
$kms = ''
try {
  $svc = Get-CimInstance -ClassName SoftwareLicensingService -ErrorAction Stop
  if ($svc) {
    if ($svc.KeyManagementServiceMachine) { $kms = [string]$svc.KeyManagementServiceMachine }
    elseif ($svc.KMSMachineNameFromDNS) { $kms = [string]$svc.KMSMachineNameFromDNS }
  }
} catch {}
$eval = $null
if ($p -and $p.EvaluationEndDate) {
  try { $eval = ([datetime]$p.EvaluationEndDate).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ') } catch { $eval = $null }
}
$out = [pscustomobject]@{
  name = if ($p) { [string]$p.Name } else { '' }
  description = if ($p) { [string]$p.Description } else { '' }
  licenseStatus = if ($p) { [uint32]$p.LicenseStatus } else { 0 }
  partialProductKey = if ($p) { [string]$p.PartialProductKey } else { '' }
  gracePeriodRemaining = if ($p) { [uint32]$p.GracePeriodRemaining } else { 0 }
  evaluationEnd = $eval
  channel = if ($p) { [string]$p.ProductKeyChannel } else { '' }
  kmsMachine = $kms
}
ConvertTo-Json -InputObject $out -Depth 3 -Compress
"#;
    let out = run_ps_env(log, script, &[("SC_LICENSE", "status")])?;
    if !out.ok {
        return Err(AppError::new("err.command_failed", "Could not read Windows activation status").detail(out.combined()));
    }
    let json = parse_ps_json(&out.stdout).ok_or_else(|| AppError::new("err.parse", "Unexpected output from licensing query").detail(out.combined()))?;
    let p: PsLicense = serde_json::from_value(json).map_err(|e| AppError::new("err.parse", e.to_string()))?;
    let kms = p.kms_machine.trim().to_string();
    Ok(LicenseInfo {
        status: p.license_status,
        name: p.name,
        description: p.description.clone(),
        license_type: friendly_channel(&p.channel, &p.description),
        partial_key: p.partial_product_key.trim().to_string(),
        grace_remaining: p.grace_period_remaining,
        evaluation_end: p.evaluation_end.filter(|s| !s.trim().is_empty()),
        has_kms: !kms.is_empty(),
        kms_machine: if kms.is_empty() { None } else { Some(kms) },
    })
}

fn slmgr_path() -> String {
    paths::system_root().join(r"System32\slmgr.vbs").to_string_lossy().to_string()
}

/// Runs `cscript.exe //NoLogo slmgr.vbs <args>` through PowerShell so the output
/// is decoded using the console's OEM code page and returned as UTF-8.
fn run_slmgr(args: &[&str], envs: &[(&str, &str)], log: &mut Logger) -> AppResult<LicenseCommandResult> {
    let vbs = slmgr_path();
    let mut shown = vec!["cscript.exe".to_string(), "//NoLogo".to_string(), vbs.clone()];
    shown.extend(args.iter().map(|a| a.to_string()));
    // Keep product keys out of the on-screen log.
    let shown_line = if args.first() == Some(&"/ipk") {
        "cscript.exe //NoLogo slmgr.vbs /ipk *****-*****-*****-*****-*****".to_string()
    } else {
        shown.join(" ")
    };
    log.cmd(shown_line, Some("Windows Software Licensing Management Tool".to_string()));

    let arg_expr = args
        .iter()
        .map(|a| format!("'{}'", a.replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(", ");
    let script = format!(
        r#"
$ErrorActionPreference = 'Continue'
try {{
  $oem = [System.Globalization.CultureInfo]::InstalledUICulture.TextInfo.OEMCodePage
  [Console]::OutputEncoding = [System.Text.Encoding]::GetEncoding($oem)
}} catch {{}}
$global:LASTEXITCODE = 0
$out = & cscript.exe //NoLogo '{vbs}' {args} 2>&1 | ForEach-Object {{ [string]$_ }}
$code = $LASTEXITCODE
if ($out) {{ [Console]::Out.WriteLine(($out -join "`n")) }}
exit $code
"#,
        vbs = vbs.replace('\'', "''"),
        args = arg_expr,
    );
    let out = run_ps_env(log, &script, envs)?;
    let text = out.combined();
    Ok(LicenseCommandResult { ok: out.ok, output: text })
}

pub fn install_key(key: &str, log: &mut Logger) -> AppResult<LicenseCommandResult> {
    let k = validate_key(key)?;
    log.info("log.license.install", "Installing Windows product key via slmgr.vbs /ipk".to_string());
    let res = run_slmgr(&["/ipk", &k], &[("SC_LICENSE_KEY", &k)], log)?;
    if res.ok {
        log.success("log.license.key_installed", "Product key installed".to_string());
    } else {
        log.warn("log.license.key_failed", "slmgr.vbs /ipk reported an error".to_string());
    }
    Ok(res)
}

pub fn activate(log: &mut Logger) -> AppResult<LicenseCommandResult> {
    log.info("log.license.activate", "Requesting Windows activation via slmgr.vbs /ato".to_string());
    let res = run_slmgr(&["/ato"], &[], log)?;
    if res.ok {
        log.success("log.license.activated", "Activation command completed".to_string());
    } else {
        log.warn("log.license.activate_failed", "slmgr.vbs /ato reported an error".to_string());
    }
    Ok(res)
}

pub fn detail(log: &mut Logger) -> AppResult<LicenseCommandResult> {
    run_slmgr(&["/dlv"], &[], log)
}

pub fn open_slui(log: &mut Logger) -> AppResult<()> {
    log.cmd("slui.exe", Some("Open the Windows activation dialog".to_string()));
    if !win::shell_open("slui.exe") {
        return Err(AppError::new("err.command_failed", "Could not open the Windows activation dialog"));
    }
    Ok(())
}
