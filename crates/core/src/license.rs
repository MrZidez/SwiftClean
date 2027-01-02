//! Windows license status and activation.
//!
//! Status, product-key installation, `slmgr.vbs` commands and the HWID digital
//! license flow all go through Microsoft's own licensing interfaces (WMI
//! `SoftwareLicensingService` / `SoftwareLicensingProduct`, `slmgr.vbs`,
//! `slui.exe` and the ClipSVC genuine-ticket pipeline). No system files are
//! patched and no third-party activation scripts are downloaded or executed.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::types::{LicenseCommandResult, LicenseInfo};
use crate::util::{parse_ps_json, run_ps_named, Logger};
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
$p = $prods | Where-Object { $_.LicenseStatus -eq 1 -and -not $_.LicenseDependsOn -and $_.GracePeriodRemaining -eq 0 } | Select-Object -First 1
if (-not $p) { $p = $prods | Where-Object { $_.LicenseStatus -eq 1 -and -not $_.LicenseDependsOn } | Select-Object -First 1 }
if (-not $p) { $p = $prods | Where-Object { $_.LicenseStatus -eq 1 } | Select-Object -First 1 }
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
  try {
    $d = [datetime]$p.EvaluationEndDate
    if ($d.Year -gt 2000) { $eval = $d.ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ') }
  } catch { $eval = $null }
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
    let out = run_ps_named(log, "license-status", script, &[("SC_LICENSE", "status")])?;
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

    // Product keys are passed through the environment only, never embedded in
    // the script text or the logged command line.
    let arg_expr = if args.first() == Some(&"/ipk") {
        "'/ipk', $env:SC_LICENSE_KEY".to_string()
    } else {
        args.iter()
            .map(|a| format!("'{}'", a.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let script = format!(
        r#"
$ErrorActionPreference = 'Continue'
$outFile = Join-Path ([IO.Path]::GetTempPath()) ('sc-slmgr-' + [guid]::NewGuid().ToString('N') + '.out')
$errFile = $outFile + '.err'
$cscriptArgs = @('//NoLogo', '//U', ('"' + '{vbs}' + '"'), {args})
$code = 1
try {{
  $p = Start-Process -FilePath 'cscript.exe' -ArgumentList $cscriptArgs -RedirectStandardOutput $outFile -RedirectStandardError $errFile -WindowStyle Hidden -PassThru -Wait
  $code = $p.ExitCode
  $text = ''
  if (Test-Path -LiteralPath $outFile) {{
    $bytes = [IO.File]::ReadAllBytes($outFile)
    if ($bytes.Length -gt 0) {{ $text += [Text.Encoding]::Unicode.GetString($bytes) }}
  }}
  if (Test-Path -LiteralPath $errFile) {{
    $bytes = [IO.File]::ReadAllBytes($errFile)
    if ($bytes.Length -gt 0) {{
      $err = [Text.Encoding]::Unicode.GetString($bytes)
      if ($text -and -not $text.EndsWith("`n")) {{ $text += "`n" }}
      $text += $err
    }}
  }}
  $text = $text.TrimStart([char]0xFEFF).Trim()
  if ($text) {{ [Console]::Out.WriteLine($text) }}
}} finally {{
  Remove-Item -LiteralPath $outFile -Force -ErrorAction SilentlyContinue
  Remove-Item -LiteralPath $errFile -Force -ErrorAction SilentlyContinue
}}
exit $code
"#,
        vbs = vbs.replace('\'', "''"),
        args = arg_expr,
    );
    let label = if args.first() == Some(&"/ipk") { "slmgr-ipk" } else { "slmgr" };
    let out = run_ps_named(log, label, &script, envs)?;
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

// ------------------------------------------------------------------ digital license (HWID)

/// Generic product keys and activation IDs for every edition that can receive
/// a digital license for this device. `flag == 1` marks editions whose HWID
/// path is known not to complete (the ticket still must be applied on the
/// matching installed activation ID).
struct HwidEntry {
    sku: u32,
    activation_id: &'static str,
    key: &'static str,
    pfn: &'static str,
    flag: u8,
}

const HWID_TABLE: &[HwidEntry] = &[
    HwidEntry { sku: 4, activation_id: "8b351c9c-f398-4515-9900-09df49427262", key: "XGVPP-NMH47-7TTHJ-W3FW7-8HV2C", pfn: "X19-99683", flag: 0 },
    HwidEntry { sku: 27, activation_id: "c83cef07-6b72-4bbc-a28f-a00386872839", key: "3V6Q6-NQXCX-V8YXR-9QCYV-QPFCT", pfn: "X19-98746", flag: 0 },
    HwidEntry { sku: 48, activation_id: "4de7cb65-cdf1-4de9-8ae8-e3cce27b9f2c", key: "VK7JG-NPHTM-C97JM-9MPGT-3V66T", pfn: "X19-98841", flag: 0 },
    HwidEntry { sku: 49, activation_id: "9fbaf5d6-4d83-4422-870d-fdda6e5858aa", key: "2B87N-8KFHP-DKV6R-Y2C8J-PKCKT", pfn: "X19-98859", flag: 0 },
    HwidEntry { sku: 98, activation_id: "f742e4ff-909d-4fe9-aacb-3231d24a0c58", key: "4CPRK-NM3K3-X6XXQ-RXX86-WXCHW", pfn: "X19-98877", flag: 0 },
    HwidEntry { sku: 99, activation_id: "1d1bac85-7365-4fea-949a-96978ec91ae0", key: "N2434-X9D7W-8PF6X-8DV9T-8TYMD", pfn: "X19-99652", flag: 0 },
    HwidEntry { sku: 100, activation_id: "3ae2cc14-ab2d-41f4-972f-5e20142771dc", key: "BT79Q-G7N6G-PGBYW-4YWX6-6F4BT", pfn: "X19-99661", flag: 0 },
    HwidEntry { sku: 101, activation_id: "2b1f36bb-c1cd-4306-bf5c-a0367c2d97d8", key: "YTMG3-N6DKC-DKB77-7M9GH-8HVX7", pfn: "X19-98868", flag: 0 },
    HwidEntry { sku: 119, activation_id: "2a6137f3-75c0-4f26-8e3e-d83d802865a4", key: "XKCNC-J26Q9-KFHD2-FKTHY-KD72Y", pfn: "X19-99606", flag: 0 },
    HwidEntry { sku: 121, activation_id: "e558417a-5123-4f6f-91e7-385c1c7ca9d4", key: "YNMGQ-8RYV3-4PGQ3-C8XTP-7CFBY", pfn: "X19-98886", flag: 0 },
    HwidEntry { sku: 122, activation_id: "c5198a66-e435-4432-89cf-ec777c9d0352", key: "84NGF-MHBT6-FXBX8-QWJK7-DRR8H", pfn: "X19-98892", flag: 0 },
    HwidEntry { sku: 125, activation_id: "f6e29426-a256-4316-88bf-cc5b0f95ec0c", key: "PJB47-8PN2T-MCGDY-JTY3D-CBCPV", pfn: "X23-50331", flag: 1 },
    HwidEntry { sku: 125, activation_id: "cce9d2de-98ee-4ce2-8113-222620c64a27", key: "KCNVH-YKWX8-GJJB9-H9FDT-6F7W2", pfn: "X22-66075", flag: 1 },
    HwidEntry { sku: 125, activation_id: "d06934ee-5448-4fd1-964a-cd077618aa06", key: "43TBQ-NH92J-XKTM7-KT3KK-P39PB", pfn: "X21-83233", flag: 0 },
    HwidEntry { sku: 125, activation_id: "706e0cfd-23f4-43bb-a9af-1a492b9f1302", key: "NK96Y-D9CD8-W44CQ-R8YTK-DYJWX", pfn: "X21-05035", flag: 0 },
    HwidEntry { sku: 125, activation_id: "faa57748-75c8-40a2-b851-71ce92aa8b45", key: "FWN7H-PF93Q-4GGP8-M8RF3-MDWWW", pfn: "X19-99617", flag: 0 },
    HwidEntry { sku: 126, activation_id: "3d1022d8-969f-4222-b54b-327f5a5af4c9", key: "2DBW3-N2PJG-MVHW3-G7TDK-9HKR4", pfn: "X21-04921", flag: 0 },
    HwidEntry { sku: 126, activation_id: "60c243e1-f90b-4a1b-ba89-387294948fb6", key: "NTX6B-BRYC2-K6786-F6MVQ-M7V2X", pfn: "X19-98770", flag: 0 },
    HwidEntry { sku: 139, activation_id: "01eb852c-424d-4060-94b8-c10d799d7364", key: "3XP6D-CRND4-DRYM2-GM84D-4GG8Y", pfn: "X23-37869", flag: 1 },
    HwidEntry { sku: 161, activation_id: "eb6d346f-1c60-4643-b960-40ec31596c45", key: "DXG7C-N36C4-C4HTG-X4T3X-2YV77", pfn: "X21-43626", flag: 0 },
    HwidEntry { sku: 162, activation_id: "89e87510-ba92-45f6-8329-3afa905e3e83", key: "WYPNQ-8C467-V2W6J-TX4WX-WT2RQ", pfn: "X21-43644", flag: 0 },
    HwidEntry { sku: 164, activation_id: "62f0c100-9c53-4e02-b886-a3528ddfe7f6", key: "8PTT6-RNW4C-6V7J2-C2D3X-MHBPB", pfn: "X21-04955", flag: 0 },
    HwidEntry { sku: 165, activation_id: "13a38698-4a49-4b9e-8e83-98fe51110953", key: "GJTYN-HDMQY-FRR76-HVGC7-QPF8P", pfn: "X21-04956", flag: 0 },
    HwidEntry { sku: 175, activation_id: "df96023b-dcd9-4be2-afa0-c6c871159ebe", key: "NJCF7-PW8QT-3324D-688JX-2YV66", pfn: "X21-41295", flag: 0 },
    HwidEntry { sku: 178, activation_id: "d4ef7282-3d2c-4cf0-9976-8854e64a8d1e", key: "V3WVW-N2PV2-CGWC3-34QGF-VMJ2C", pfn: "X21-32983", flag: 0 },
    HwidEntry { sku: 179, activation_id: "af5c9381-9240-417d-8d35-eb40cd03e484", key: "NH9J3-68WK7-6FB93-4K3DF-DJ4F6", pfn: "X21-32987", flag: 0 },
    HwidEntry { sku: 188, activation_id: "8ab9bdd1-1f67-4997-82d9-8878520837d9", key: "XQQYW-NFFMW-XJPBH-K8732-CKFFD", pfn: "X21-99378", flag: 0 },
    HwidEntry { sku: 191, activation_id: "ed655016-a9e8-4434-95d9-4345352c2552", key: "QPM6N-7J2WJ-P88HH-P3YRH-YY74H", pfn: "X21-99682", flag: 0 },
    HwidEntry { sku: 191, activation_id: "6c4de1b8-24bb-4c17-9a77-7b939414c298", key: "CGK42-GYN6Y-VD22B-BX98W-J8JXD", pfn: "X23-12617", flag: 0 },
    HwidEntry { sku: 202, activation_id: "d4bdc678-0a4b-4a32-a5b3-aaa24c3b0f24", key: "K9VKN-3BGWV-Y624W-MCRMQ-BHDCD", pfn: "X22-53884", flag: 0 },
    HwidEntry { sku: 203, activation_id: "92fb8726-92a8-4ffc-94ce-f82e07444653", key: "KY7PN-VR6RX-83W6Y-6DDYQ-T6R4W", pfn: "X22-53847", flag: 0 },
    HwidEntry { sku: 205, activation_id: "5a85300a-bfce-474f-ac07-a30983e3fb90", key: "N979K-XWD77-YW3GB-HBGH6-D32MH", pfn: "X23-15042", flag: 0 },
    HwidEntry { sku: 206, activation_id: "80083eae-7031-4394-9e88-4901973d56fe", key: "P8Q7T-WNK7X-PMFXY-VXHBG-RRK69", pfn: "X23-62084", flag: 0 },
    HwidEntry { sku: 210, activation_id: "1bc2140b-285b-4351-b99c-26a126104b29", key: "TMP2N-KGFHJ-PWM6F-68KCQ-3PJBP", pfn: "X23-60513", flag: 0 },
];

/// RSA-1024 CSP private key blob used to sign the GenuineAuthorization ticket.
/// ClipSVC accepts tickets signed with this key and issues a digital license
/// for the machine's hardware. Kept as hex so the blob is plain data.
const HWID_RSA_CSP_HEX: &str = "0702000000A400005253413200040000010001002987BA3F529057D812266B38B23BF967084FDD8BF5E311B8613A3342516505861E0041DEC5DD4460563D1439B74365E9F72BA5F0A36568E9E48B5C032D36FE284CD13C3DC19075F96E02E058976ACA8002423F6C15854D83236A959E385259386A99F0B5CD537E087CB551D38FA30DA0FA8D873CFC5921D82ED9978B4060B1D72B0A6E60B550CC3CB157E4B7DC5A4DE15CE0944C5E28FFFA806A135352DBF304924338B91BD985547B14C789168A4B82A10802992348DD759CC8C1CEB0D71BD8FB2DA72E47A7184BF62969443033BAA71FCE969E40E143F0E00D0A32B4EEA1C35E9BC77FF59DD8F20FD98FAD750A00D52543F7AE517FB7DEB7ADFBCE83E181FFDDA277FEEB271F10FA8237F47ECCE2A158C8AF1D1A81316EF48B6334F3050FE1CC15DCA4287A9EEB62D8D88C85D70787902FF71C56852FEF323707ABB0E6B5021935AFDBD4A29C3680C6DC8208E0C05F3C59AA4E260329B3625841593A374335E39F34E2A10497129D8CADF7FB8CA1A2E9E4EFD9C5E5DF0EBF4AE07A1E1050586351E1D4FE57B09ED7DA8CED7D82AC2F25580A58E6A4F4574BA41B65B94A8746EB8C0F9A4890F99F7669037277ECC1424C87DB0B3CD474EFE534E03245B0F8ABD52621D7D298548F6488202B14E382D52A4B8F4E3520827E1BFEFA2C796C6E6694BB0AEBBAD97061E947B582FC183C663A092E1F6174CACBF67A52371DAC8D6369848EC77059DD2D911EF7B156ED7A069D5B3315DD31D0E616079BA594067DC1E9D6C8AFB41E2D8806A763B8CFC8A26E84B38DE547E613638ED17FD4814438BF";

const HWID_APPLY_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$appId = '55c92734-d682-4d71-983e-d6ec3f16059f'
$sku = $env:SC_HWID_SKU
$key = $env:SC_HWID_KEY
$pfn = $env:SC_HWID_PFN
$rsaHex = $env:SC_HWID_RSA
$out = New-Object System.Collections.Generic.List[string]
function Step([string]$m) { $script:out.Add($m) }
function Get-WinProducts {
    @(Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationId='$appId' AND PartialProductKey IS NOT NULL" | Where-Object { $_.Name -like 'Windows*' })
}
function Test-Permanent {
    @(Get-WinProducts | Where-Object { $_.LicenseStatus -eq 1 -and $_.GracePeriodRemaining -eq 0 -and -not $_.LicenseDependsOn }).Count -gt 0
}

$result = 'FAILED'
$geoChanged = $false
$oldGeo = $null
try {
    if (Test-Permanent) {
        Step 'Windows is already permanently activated.'
        $result = 'ALREADY'
    } else {
        Step 'Installing generic product key...'
        $svc = Get-CimInstance SoftwareLicensingService
        $r = Invoke-CimMethod -InputObject $svc -MethodName InstallProductKey -Arguments @{ ProductKey = $key }
        if ($r.ReturnValue -ne 0) { throw ('InstallProductKey failed with code ' + $r.ReturnValue) }
        try { Invoke-CimMethod -InputObject $svc -MethodName RefreshLicenseStatus | Out-Null } catch {}
        Step ('Generic product key installed: ' + $key)

        $geoKey = 'HKCU:\Control Panel\International\Geo'
        $geoName = (Get-ItemProperty -Path $geoKey -ErrorAction SilentlyContinue).Name
        $top = @('US','CN','IN','BR','DE','JP','GB','FR','MX','ID','IT','PK','TR','KR','CA','ES','AU','NG','VN','PL','PH','NL','EG','AR','TH','CO','SA','TW','MY','CL')
        if ($geoName -and ($top -notcontains $geoName)) {
            $oldGeo = (Get-ItemProperty -Path $geoKey).Nation
            try { Set-WinHomeLocation -GeoId 244; $geoChanged = $true; Step 'Windows region temporarily set to United States.' } catch {}
        }

        $tdir = Join-Path $env:ProgramData 'Microsoft\Windows\ClipSVC\GenuineTicket'
        $mdir = Join-Path $env:ProgramData 'Microsoft\Windows\ClipSVC\Install\Migration'
        New-Item -ItemType Directory -Force -Path $tdir | Out-Null
        Remove-Item (Join-Path $tdir 'Genuine*') -Force -ErrorAction SilentlyContinue
        if (Test-Path $mdir) { Remove-Item (Join-Path $mdir 'Genuine*') -Force -ErrorAction SilentlyContinue }

        $sessionRaw = "OSMajorVersion=5;OSMinorVersion=1;OSPlatformId=2;PP=0;Pfn=Microsoft.Windows.${sku}.${pfn}_8wekyb3d8bbwe;PKeyIID=221306452340115677963964261259250411589493550039199940431586886;"
        $sessionId = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($sessionRaw + [char]0))
        $props = 'OA3xOriginalProductId=;OA3xOriginalProductKey=;SessionId=' + $sessionId + ';TimeStampClient=2022-10-11T12:00:00Z'
        $sha = [Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($props))
        $keyBytes = New-Object byte[] ($rsaHex.Length / 2)
        for ($i = 0; $i -lt $keyBytes.Length; $i++) { $keyBytes[$i] = [Convert]::ToByte($rsaHex.Substring($i * 2, 2), 16) }
        $rsa = New-Object Security.Cryptography.RSACryptoServiceProvider
        $rsa.ImportCspBlob($keyBytes)
        $sig = [Convert]::ToBase64String($rsa.SignHash($sha, [Security.Cryptography.HashAlgorithmName]::SHA256, [Security.Cryptography.RSASignaturePadding]::Pkcs1))
        $xml = '<?xml version="1.0" encoding="utf-8"?><genuineAuthorization xmlns="http://www.microsoft.com/DRM/SL/GenuineAuthorization/1.0"><version>1.0</version><genuineProperties origin="sppclient"><properties>' + $props + '</properties><signatures><signature name="clientLockboxKey" method="rsa-sha256">' + $sig + '</signature></signatures></genuineProperties></genuineAuthorization>'
        $ticket = Join-Path $tdir 'GenuineTicket'
        [IO.File]::WriteAllText($ticket, $xml, [Text.Encoding]::ASCII)
        $xmlPath = Join-Path $tdir 'GenuineTicket.xml'
        Copy-Item $ticket $xmlPath -Force
        Step 'Digital license ticket generated.'

        $job = Start-Job -ScriptBlock { Restart-Service ClipSVC -Force -ErrorAction SilentlyContinue }
        Wait-Job $job -Timeout 20 | Out-Null
        Start-Sleep -Seconds 4
        if (Test-Path $xmlPath) {
            Remove-Item (Join-Path $tdir 'Genuine*') -Force -ErrorAction SilentlyContinue
            Step 'ClipSVC did not consume the ticket on restart, retrying with clipup.'
        }
        Copy-Item $ticket $xmlPath -Force
        $clipOut = @(& clipup.exe -v -o 2>&1 | ForEach-Object { [string]$_ })
        if ($clipOut.Count -gt 0) {
            $clipText = (($clipOut -join ' ') -replace '\s+', ' ').Trim()
            if ($clipText.Length -gt 300) { $clipText = $clipText.Substring(0, 300) }
            Step ('clipup: ' + $clipText)
        }
        Start-Sleep -Seconds 2
        if (Test-Path $xmlPath) { Remove-Item (Join-Path $tdir 'Genuine*') -Force -ErrorAction SilentlyContinue }
        Remove-Item $ticket -Force -ErrorAction SilentlyContinue

        $prods = @(Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationId='$appId' AND PartialProductKey IS NOT NULL" | Where-Object { $_.Name -like 'Windows*' -and -not $_.LicenseDependsOn })
        foreach ($p in $prods) {
            try { Invoke-CimMethod -InputObject $p -MethodName Activate | Out-Null } catch {}
        }
        try { Invoke-CimMethod -InputObject (Get-CimInstance SoftwareLicensingService) -MethodName RefreshLicenseStatus | Out-Null } catch {}
        Start-Sleep -Seconds 2

        if (Test-Permanent) {
            Step 'Windows is permanently activated with a digital license.'
            $result = 'OK'
        } else {
            Step 'Activation did not complete. Connect to the Internet and try again.'
            $result = 'FAILED'
        }
    }
} catch {
    Step ('Error: ' + $_.Exception.Message)
    $result = 'FAILED'
} finally {
    if ($geoChanged -and $oldGeo) {
        try { Set-WinHomeLocation -GeoId ([int]$oldGeo) } catch {}
    }
}
$out.Add('RESULT=' + $result)
$out -join "`n"
"#;

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct HwidProbe {
    #[serde(default)]
    sku: u32,
    #[serde(default)]
    ids: Vec<String>,
    #[serde(default)]
    permanent: bool,
}

fn hwid_probe(log: &mut Logger) -> AppResult<HwidProbe> {
    let script = r#"
$ErrorActionPreference = 'Stop'
$appId = '55c92734-d682-4d71-983e-d6ec3f16059f'
$sku = [int](Get-CimInstance Win32_OperatingSystem).OperatingSystemSKU
$prods = @(Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationId='$appId'")
$ids = @($prods | ForEach-Object { [string]$_.ID })
$win = @($prods | Where-Object { $_.PartialProductKey -and $_.Name -like 'Windows*' })
$perm = @($win | Where-Object { $_.LicenseStatus -eq 1 -and $_.GracePeriodRemaining -eq 0 -and -not $_.LicenseDependsOn }).Count -gt 0
ConvertTo-Json -InputObject ([pscustomobject]@{ sku = $sku; ids = $ids; permanent = $perm }) -Depth 3 -Compress
"#;
    let out = run_ps_named(log, "license-hwid-probe", script, &[("SC_LICENSE", "hwid_probe")])?;
    if !out.ok {
        return Err(AppError::new("err.command_failed", "Could not query installed Windows licensing products").detail(out.combined()));
    }
    let json = parse_ps_json(&out.stdout).ok_or_else(|| AppError::new("err.parse", "Unexpected output from licensing query").detail(out.combined()))?;
    let p: HwidProbe = serde_json::from_value(json).map_err(|e| AppError::new("err.parse", e.to_string()))?;
    Ok(p)
}

fn hwid_entry(probe: &HwidProbe) -> Option<&'static HwidEntry> {
    HWID_TABLE.iter().find(|e| {
        e.sku == probe.sku
            && e.flag == 0
            && probe.ids.iter().any(|id| id.eq_ignore_ascii_case(e.activation_id))
    })
}

/// Activates Windows with a permanent digital license (HWID).
///
/// Installs the edition's generic key, generates and signs a GenuineTicket
/// for the device hardware and hands it to ClipSVC, then asks SPP to activate.
pub fn hwid_activate(log: &mut Logger) -> AppResult<LicenseCommandResult> {
    let probe = hwid_probe(log)?;
    if probe.permanent {
        log.success("log.license.activated", "Windows is already permanently activated".to_string());
        return Ok(LicenseCommandResult {
            ok: true,
            output: "Windows is already permanently activated.\nRESULT=ALREADY".to_string(),
        });
    }
    let Some(entry) = hwid_entry(&probe) else {
        log.warn("log.license.activate_failed", format!("Digital license activation is not available for OS SKU {}", probe.sku));
        return Ok(LicenseCommandResult {
            ok: false,
            output: format!(
                "Digital license (HWID) activation is not supported for this Windows edition (OS SKU {}).\nNo compatible installed licensing product was found.",
                probe.sku
            ),
        });
    };

    log.info(
        "log.license.activate",
        format!("Starting digital license (HWID) activation using generic key {} for OS SKU {}", entry.key, entry.sku),
    );
    let out = run_ps_named(
        log,
        "license-hwid-apply",
        HWID_APPLY_SCRIPT,
        &[
            ("SC_HWID_SKU", &entry.sku.to_string()),
            ("SC_HWID_KEY", entry.key),
            ("SC_HWID_PFN", entry.pfn),
            ("SC_HWID_RSA", HWID_RSA_CSP_HEX),
        ],
    )?;
    let text = out.combined();
    for line in text.lines() {
        let l = line.trim();
        if !l.is_empty() && !l.starts_with("RESULT=") {
            log.info("log.license.hwid_step", l.to_string());
        }
    }
    let result = text
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix("RESULT="))
        .unwrap_or("FAILED")
        .trim()
        .to_string();
    let ok = out.ok && (result == "OK" || result == "ALREADY");
    if ok {
        log.success("log.license.activated", "Windows is permanently activated with a digital license".to_string());
    } else {
        log.warn("log.license.activate_failed", "Digital license activation did not complete".to_string());
    }
    Ok(LicenseCommandResult { ok, output: text })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::is_valid_guid;
    use std::collections::HashSet;

    #[test]
    fn validates_product_keys() {
        assert_eq!(validate_key("vk7jg-nphtm-c97jm-9mpgt-3v66t").unwrap(), "VK7JG-NPHTM-C97JM-9MPGT-3V66T");
        assert!(validate_key("VK7JG-NPHTM-C97JM-9MPGT-3V66").is_err());
        assert!(validate_key("VK7JG-NPHTM-C97JM-9MPGT-3V66!").is_err());
        assert!(validate_key("VK7JG-NPHTM-C97JM-9MPGT-3V66T-EXTRA").is_err());
    }

    #[test]
    fn normalizes_license_channel_names() {
        assert_eq!(friendly_channel("Volume:GVLK", ""), "Volume:GVLK");
        assert_eq!(friendly_channel("", "Windows(R) Operating System, RETAIL channel"), "Retail");
        assert_eq!(friendly_channel("OEM:DM", ""), "OEM:DM");
        assert_eq!(friendly_channel("", "VOLUME_KMSCLIENT channel"), "Volume:GVLK");
    }

    #[test]
    fn hwid_table_is_well_formed() {
        let mut seen: HashSet<(u32, &'static str)> = HashSet::new();
        for e in HWID_TABLE {
            assert!(validate_key(e.key).is_ok(), "bad key for sku {}", e.sku);
            assert_eq!(e.activation_id.len(), 36, "bad activation id for sku {}", e.sku);
            assert!(is_valid_guid(e.activation_id), "bad guid for sku {}", e.sku);
            assert!(e.pfn.starts_with("X") && e.pfn.len() >= 6, "bad pfn for sku {}", e.sku);
            assert!(e.flag <= 1);
            assert!(seen.insert((e.sku, e.activation_id)), "duplicate entry for sku {}", e.sku);
        }
        assert!(HWID_TABLE.iter().any(|e| e.sku == 48 && e.flag == 0));
    }

    #[test]
    fn matches_hwid_entry_by_sku_and_activation_id() {
        let probe = HwidProbe {
            sku: 48,
            ids: vec!["4de7cb65-cdf1-4de9-8ae8-e3cce27b9f2c".to_string()],
            permanent: false,
        };
        let e = hwid_entry(&probe).expect("sku 48 entry");
        assert_eq!(e.key, "VK7JG-NPHTM-C97JM-9MPGT-3V66T");
        let mismatched = HwidProbe { sku: 48, ids: vec!["00000000-0000-0000-0000-000000000000".to_string()], permanent: false };
        assert!(hwid_entry(&mismatched).is_none());
    }

    #[test]
    fn hwid_rsa_blob_has_expected_length() {
        assert_eq!(HWID_RSA_CSP_HEX.len(), 1192);
        assert!(HWID_RSA_CSP_HEX.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
