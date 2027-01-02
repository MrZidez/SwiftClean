//! Startup Manager: Run keys, Startup folders, auto-start services and
//! logon/boot scheduled tasks, with reversible disable and per-user delay.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::reg::{self, View};
use crate::types::{StartupDelayResult, StartupIdResult, StartupItem, StartupScan, StartupToggleResult};
use crate::util::{expand_env_vars, parse_ps_json, run_cmd, run_ps_env, Logger};
use crate::win;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Core OS services that are never shown or modified by the Startup Manager.
const PROTECTED_SERVICES: &[&str] = &[
    "rpcss", "dcomlaunch", "gpsvc", "winmgmt", "eventlog", "schedule", "profsvc", "usermanager", "brokerinfrastructure",
    "systemeventsbroker", "power", "plugplay", "dhcp", "dnscache", "nsi", "lanmanworkstation", "lanmanserver", "cryptsvc",
    "trustedinstaller", "windefend", "securityhealthservice", "mpssvc", "bfe", "audiosrv", "audioendpointbuilder", "lsm",
    "samss", "lsass", "services", "termservice", "themes", "uxsms", "winsta", "wuauserv", "bits", "coremessaging",
    "devicesetupmanager", "dusmsvc", "licensemanager", "textinputmanagementservice", "camsvc",
    "cdpsvc", "staterepository", "tokenbroker", "seclogon", "spooler", "storsvc", "storagesense", "wsearch", "wpnservice",
    "wpnuserservice", "pcasvc", "diagtrack", "sysmain", "appinfo", "appidsvc", "aeinv", "aarsvc", "wlansvc", "dot3svc",
    "netman", "nlasvc", "netprofm", "cscservice", "sensrsvc", "systemeventsbroker", "dcomlaunch", "localsystem",
    "eventlog", "gpsvc", "securityhealthservice", "wscsvc", "windefend", "trustedinstaller", "msiserver", "fontcache",
    "clipsvc", "captureservice", "textservicesframework", "tabletinputservice", "swprv", "vss", "volsnap", "shellhwdetection",
    "cryptsvc", "certpropsvc", "keyiso", "ncsi", "pcasvc", "dps", "wdiServiceHost", "wdisystemhost", "fdiSystem",
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct DisabledRecord {
    id: String,
    kind: String,
    name: String,
    command: String,
    location: String,
    #[serde(default)]
    publisher: Option<String>,
    #[serde(default)]
    hive: Option<String>,
    #[serde(default)]
    reg_path: Option<String>,
    #[serde(default)]
    reg_view: Option<String>,
    #[serde(default)]
    value_name: Option<String>,
    #[serde(default)]
    reg_value: Option<String>,
    #[serde(default)]
    original_path: Option<String>,
    #[serde(default)]
    stored_path: Option<String>,
    #[serde(default)]
    service_name: Option<String>,
    #[serde(default)]
    original_start: Option<u32>,
    #[serde(default)]
    original_delayed: Option<bool>,
    #[serde(default)]
    task_path: Option<String>,
    #[serde(default)]
    task_name: Option<String>,
    saved_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DelayRecord {
    id: String,
    seconds: u32,
    task_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct StartupState {
    #[serde(default)]
    disabled: Vec<DisabledRecord>,
    #[serde(default)]
    delayed: Vec<DelayRecord>,
}

fn state_path() -> PathBuf {
    paths::state_dir().join("startup.json")
}

fn load_state() -> StartupState {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<StartupState>(&t).ok())
        .unwrap_or_default()
}

fn save_state(state: &StartupState) -> AppResult<()> {
    let data = serde_json::to_vec_pretty(state)?;
    crate::util::atomic_write(&state_path(), &data)
}

// ------------------------------------------------------------------ ids

fn hex_id(s: &str) -> String {
    hex::encode(s.to_lowercase().as_bytes())
}

fn run_id(hive: &str, value_name: &str) -> String {
    format!("run:{}", hex_id(&format!("{}|{}", hive, value_name)))
}
fn folder_id(path: &str) -> String {
    format!("folder:{}", hex_id(path))
}
fn service_id(name: &str) -> String {
    format!("service:{}", hex_id(name))
}
fn task_id(task_path: &str, task_name: &str) -> String {
    format!("task:{}", hex_id(&format!("{}{}", task_path, task_name)))
}

// ------------------------------------------------------------------ live scan entries

#[derive(Clone)]
struct LiveEntry {
    item: StartupItem,
    reg: Option<(String, String, String, String, String, String)>, // hive, path, view, name, value, display location
    folder: Option<String>,
    service: Option<(String, u32, Option<bool>)>, // name, start, delayed
    task: Option<(String, String, String)>,       // path, name, publisher/author
}

fn view_from_str(s: &str) -> View {
    match s {
        "wow64_32" => View::Wow64_32,
        _ => View::Default,
    }
}
fn view_to_str(v: View) -> &'static str {
    match v {
        View::Wow64_32 => "wow64_32",
        _ => "default",
    }
}
fn root_from_hive(hive: &str) -> Option<winreg::HKEY> {
    match hive {
        "HKCU" => Some(HKEY_CURRENT_USER),
        "HKLM" => Some(HKEY_LOCAL_MACHINE),
        _ => None,
    }
}

/// Estimates how much an entry slows down the boot process.
pub fn estimate_impact(name: &str, command: &str, kind: &str) -> &'static str {
    let hay = format!("{} {}", name, command).to_lowercase();
    const HEAVY: &[&str] = &[
        "steam", "discord", "spotify", "teams", "skype", "onedrive", "chrome", "msedge", "microsoft edge", "firefox", "adobe",
        "creative cloud", "acrobat", "updater", "update", "java", "javaw", "xbox", "gamebar", "razer", "logitech", "icld",
        "icloud", "dropbox", "telegram", "zoom", "slack", "epic", "epicgames", "gog", "battle.net", "qbittorrent", "utorrent",
        "docker", "vmware", "virtualbox", "anydesk", "teamviewer", "nvidia", "realtek", "wallpaper", "overwolf", "msiafterburner",
        "lghub", "corsair", "armoury", "aui",
    ];
    for h in HEAVY {
        if hay.contains(h) {
            return "high";
        }
    }
    match kind {
        "service" | "task" => "medium",
        _ => {
            let lower = command.to_lowercase();
            if lower.contains("program files") || lower.contains("appdata") {
                "medium"
            } else {
                "low"
            }
        }
    }
}

fn exe_from_command(command: &str) -> Option<String> {
    let s = command.trim();
    if s.is_empty() {
        return None;
    }
    let exe = if let Some(rest) = s.strip_prefix('"') {
        rest.find('"').map(|i| rest[..i].to_string())?
    } else {
        s.split_whitespace().next()?.to_string()
    };
    Some(expand_env_vars(&exe))
}

fn missing_target(command: &str) -> bool {
    let Some(exe) = exe_from_command(command) else { return false };
    let e = exe.trim();
    if e.is_empty() {
        return false;
    }
    let lower = e.to_lowercase();
    let base = lower.rsplit(['\\', '/']).next().unwrap_or(&lower);
    const BUILTINS: &[&str] = &["rundll32.exe", "cmd.exe", "powershell.exe", "pwsh.exe", "wscript.exe", "cscript.exe", "mshta.exe", "explorer.exe", "msiexec.exe"];
    if !e.contains('\\') && !e.contains('/') {
        return !BUILTINS.contains(&base);
    }
    let p = Path::new(e);
    if p.exists() {
        return false;
    }
    // Unquoted paths with spaces are split at the first space ("C:\Program"),
    // so only report a missing executable when the parsed token looks complete.
    if e.contains('%') || !e.contains('.') {
        return false;
    }
    const EXE_EXTS: &[&str] = &[".exe", ".com", ".bat", ".cmd", ".lnk", ".url", ".ps1", ".vbs"];
    let lower_e = e.to_lowercase();
    EXE_EXTS.iter().any(|ext| lower_e.ends_with(ext))
}

fn push_run_entries(out: &mut Vec<LiveEntry>, hive: &str, root: winreg::HKEY, view: View) {
    let location = match (hive, view) {
        ("HKCU", _) => format!(r"HKCU\{}", RUN_KEY),
        ("HKLM", View::Wow64_32) => format!(r"HKLM (32-bit)\{}", RUN_KEY),
        _ => format!(r"HKLM\{}", RUN_KEY),
    };
    for (name, raw) in reg::enum_values(root, RUN_KEY, view) {
        if name.is_empty() {
            continue;
        }
        let value = reg::raw_to_string(&raw);
        if value.trim().is_empty() {
            continue;
        }
        let id = run_id(hive, &name);
        let impact = estimate_impact(&name, &value, "run").to_string();
        let missing = missing_target(&value);
        out.push(LiveEntry {
            item: StartupItem {
                id,
                name: name.clone(),
                command: value.clone(),
                kind: "run".to_string(),
                location: location.clone(),
                enabled: true,
                publisher: None,
                delayed: false,
                delay_seconds: None,
                missing_target: missing,
                impact,
            },
            reg: Some((hive.to_string(), RUN_KEY.to_string(), view_to_str(view).to_string(), name, value, location.clone())),
            folder: None,
            service: None,
            task: None,
        });
    }
}

fn startup_folders() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    if let Some(roaming) = paths::roaming_appdata() {
        out.push((
            "Startup folder (user)".to_string(),
            roaming.join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
        ));
    }
    if let Some(pd) = std::env::var_os("ProgramData") {
        out.push((
            "Startup folder (all users)".to_string(),
            PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
        ));
    }
    out
}

fn push_folder_entries(out: &mut Vec<LiveEntry>) {
    for (loc_label, dir) in startup_folders() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let path = e.path();
            let Ok(meta) = fs::symlink_metadata(&path) else { continue };
            if !meta.is_file() || crate::util::is_reparse_point(&meta) {
                continue;
            }
            let fname = e.file_name().to_string_lossy().to_string();
            if fname.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| fname.clone());
            let cmd = format!("\"{}\"", path.to_string_lossy());
            let id = folder_id(&path.to_string_lossy());
            let impact = estimate_impact(&name, &cmd, "startupFolder").to_string();
            let missing = !path.exists();
            out.push(LiveEntry {
                item: StartupItem {
                    id,
                    name,
                    command: cmd,
                    kind: "startupFolder".to_string(),
                    location: format!("{}: {}", loc_label, dir.to_string_lossy()),
                    enabled: true,
                    publisher: None,
                    delayed: false,
                    delay_seconds: None,
                    missing_target: missing,
                    impact,
                },
                reg: None,
                folder: Some(path.to_string_lossy().to_string()),
                service: None,
                task: None,
            });
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PsService {
    #[serde(default)]
    name: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    path_name: String,
}

fn service_delayed(name: &str) -> Option<bool> {
    let path = format!(r"SYSTEM\CurrentControlSet\Services\{}", name);
    reg::value_exists(HKEY_LOCAL_MACHINE, &path, "DelayedAutostart", View::Default)
        .then(|| reg::get_u32(HKEY_LOCAL_MACHINE, &path, "DelayedAutostart", View::Default).map(|v| v == 1))
        .flatten()
}

fn push_service_entries(out: &mut Vec<LiveEntry>, log: &mut Logger) {
    let script = r#"
$ErrorActionPreference = 'Stop'
$svc = @(Get-CimInstance Win32_Service -Filter "StartMode='Auto'" | ForEach-Object {
  [pscustomobject]@{ name = [string]$_.Name; displayName = [string]$_.DisplayName; pathName = [string]$_.PathName }
})
ConvertTo-Json -InputObject $svc -Depth 3 -Compress
"#;
    let json = match run_ps_env(log, script, &[("SC_STARTUP", "services")]) {
        Ok(o) if o.ok => parse_ps_json(&o.stdout).unwrap_or(serde_json::Value::Array(vec![])),
        _ => serde_json::Value::Array(vec![]),
    };
    let services: Vec<PsService> = serde_json::from_value(json).unwrap_or_default();
    for s in services {
        if s.name.is_empty() || s.path_name.trim().is_empty() {
            continue;
        }
        if PROTECTED_SERVICES.contains(&s.name.to_lowercase().as_str()) {
            continue;
        }
        let display = if s.display_name.trim().is_empty() { &s.name } else { &s.display_name };
        let cmd = s.path_name.trim().to_string();
        let delayed = service_delayed(&s.name).unwrap_or(false);
        let svc_key = format!(r"SYSTEM\CurrentControlSet\Services\{}", s.name);
        let original_start = reg::get_u32(HKEY_LOCAL_MACHINE, &svc_key, "Start", View::Default).unwrap_or(2);
        let impact = estimate_impact(display, &cmd, "service").to_string();
        out.push(LiveEntry {
            item: StartupItem {
                id: service_id(&s.name),
                name: display.to_string(),
                command: cmd,
                kind: "service".to_string(),
                location: format!("Windows service · {}", s.name),
                enabled: true,
                publisher: None,
                delayed,
                delay_seconds: None,
                missing_target: missing_target(&s.path_name),
                impact,
            },
            reg: None,
            folder: None,
            service: Some((s.name.clone(), original_start, service_delayed(&s.name))),
            task: None,
        });
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PsTask {
    #[serde(default)]
    task_name: String,
    #[serde(default)]
    task_path: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    exe: String,
    #[serde(default)]
    args: String,
}

fn push_task_entries(out: &mut Vec<LiveEntry>, log: &mut Logger) {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$tasks = @(Get-ScheduledTask | Where-Object {
  $_.TaskPath -notlike '\Microsoft\Windows\*' -and $_.State -ne 'Disabled' -and $_.State -ne 'Unknown' -and
  (@($_.Triggers | Where-Object { $_ -and ($_.CimClass.CimClassName -match 'LogonTrigger|BootTrigger') }).Count -gt 0)
} | ForEach-Object {
  $act = @($_.Actions) | Select-Object -First 1
  $exe = ''
  $arg = ''
  if ($act) {
    if ($act.Execute) { $exe = [string]$act.Execute }
    if ($act.Arguments) { $arg = [string]$act.Arguments }
  }
  if (-not $exe) { return }
  [pscustomobject]@{
    taskName = [string]$_.TaskName
    taskPath = [string]$_.TaskPath
    author = [string]$_.Author
    exe = [string]$exe
    args = [string]$arg
  }
})
ConvertTo-Json -InputObject $tasks -Depth 3 -Compress
"#;
    let json = match run_ps_env(log, script, &[("SC_STARTUP", "tasks")]) {
        Ok(o) if o.ok => parse_ps_json(&o.stdout).unwrap_or(serde_json::Value::Array(vec![])),
        _ => serde_json::Value::Array(vec![]),
    };
    let tasks: Vec<PsTask> = serde_json::from_value(json).unwrap_or_default();
    for t in tasks {
        if t.task_name.is_empty() || t.exe.trim().is_empty() {
            continue;
        }
        let cmd = if t.args.trim().is_empty() {
            format!("\"{}\"", t.exe)
        } else {
            format!("\"{}\" {}", t.exe, t.args.trim())
        };
        let author = if t.author.trim().is_empty() { None } else { Some(t.author.trim().to_string()) };
        let impact = estimate_impact(&t.task_name, &cmd, "task").to_string();
        out.push(LiveEntry {
            item: StartupItem {
                id: task_id(&t.task_path, &t.task_name),
                name: t.task_name.clone(),
                command: cmd.clone(),
                kind: "task".to_string(),
                location: format!("Task Scheduler · {}{}", t.task_path, t.task_name),
                enabled: true,
                publisher: author.clone(),
                delayed: false,
                delay_seconds: None,
                missing_target: missing_target(&cmd),
                impact,
            },
            reg: None,
            folder: None,
            service: None,
            task: Some((t.task_path.clone(), t.task_name.clone(), author.unwrap_or_default())),
        });
    }
}

fn scan_live(log: &mut Logger) -> Vec<LiveEntry> {
    let mut out = Vec::new();
    push_run_entries(&mut out, "HKCU", HKEY_CURRENT_USER, View::Default);
    push_run_entries(&mut out, "HKLM", HKEY_LOCAL_MACHINE, View::Default);
    push_run_entries(&mut out, "HKLM", HKEY_LOCAL_MACHINE, View::Wow64_32);
    push_folder_entries(&mut out);
    push_service_entries(&mut out, log);
    push_task_entries(&mut out, log);
    out
}

fn item_from_record(rec: &DisabledRecord, delay: Option<u32>) -> StartupItem {
    let delayed = delay.is_some();
    StartupItem {
        id: rec.id.clone(),
        name: rec.name.clone(),
        command: rec.command.clone(),
        kind: rec.kind.clone(),
        location: rec.location.clone(),
        enabled: true, // delayed entries are active through the scheduled task
        publisher: rec.publisher.clone(),
        delayed,
        delay_seconds: delay,
        missing_target: false,
        impact: estimate_impact(&rec.name, &rec.command, &rec.kind).to_string(),
    }
}

fn state_item(rec: &DisabledRecord, state: &StartupState, live_ids: &std::collections::HashSet<String>) -> Option<StartupItem> {
    if live_ids.contains(&rec.id) {
        return None;
    }
    if let Some(d) = state.delayed.iter().find(|d| d.id == rec.id) {
        Some(item_from_record(rec, Some(d.seconds)))
    } else {
        let mut it = item_from_record(rec, None);
        it.enabled = false;
        Some(it)
    }
}

pub fn scan(log: &mut Logger) -> StartupScan {
    let live = scan_live(log);
    let state = load_state();
    let live_ids: std::collections::HashSet<String> = live.iter().map(|e| e.item.id.clone()).collect();
    let mut items: Vec<StartupItem> = live.into_iter().map(|e| e.item).collect();
    for rec in &state.disabled {
        if let Some(it) = state_item(rec, &state, &live_ids) {
            items.push(it);
        }
    }
    // Delayed records without a disabled record should not normally exist; ignore them.
    items.sort_by(|a, b| b.enabled.cmp(&a.enabled).then(a.kind.cmp(&b.kind)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    StartupScan { items, scanned_at: paths::now_ms() }
}

/// Fast list of heavy Run-key entries used by the Power page recommendations.
pub fn heavy_startup(_log: &mut Logger) -> Vec<String> {
    let state = load_state();
    let live_ids: std::collections::HashSet<String> = state.disabled.iter().map(|r| r.id.clone()).collect();
    let mut out = Vec::new();
    let mut collect = |hive: &str, root: winreg::HKEY, view: View| {
        for (name, raw) in reg::enum_values(root, RUN_KEY, view) {
            let value = reg::raw_to_string(&raw);
            if value.trim().is_empty() || live_ids.contains(&run_id(hive, &name)) {
                continue;
            }
            if estimate_impact(&name, &value, "run") == "high" && !out.contains(&name) {
                out.push(name);
            }
        }
    };
    collect("HKCU", HKEY_CURRENT_USER, View::Default);
    collect("HKLM", HKEY_LOCAL_MACHINE, View::Default);
    collect("HKLM", HKEY_LOCAL_MACHINE, View::Wow64_32);
    out.truncate(6);
    out
}

// ------------------------------------------------------------------ disable / enable

fn startup_disabled_dir() -> PathBuf {
    paths::state_dir().join("startup-disabled")
}

fn reg_view_flags(view: &str) -> View {
    view_from_str(view)
}

fn disable_live(entry: &LiveEntry, log: &mut Logger) -> AppResult<DisabledRecord> {
    let it = &entry.item;
    let mut rec = DisabledRecord {
        id: it.id.clone(),
        kind: it.kind.clone(),
        name: it.name.clone(),
        command: it.command.clone(),
        location: it.location.clone(),
        publisher: it.publisher.clone(),
        saved_at: paths::now_iso(),
        ..Default::default()
    };
    match it.kind.as_str() {
        "run" => {
            let (hive, path, view, name, value, loc) = entry.reg.as_ref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            let root = root_from_hive(hive).ok_or_else(|| AppError::code("err.invalid_request"))?;
            log.cmd(format!("Remove registry value {}\\{} [{}]", loc, name, name), Some(format!("Previous data: {}", value)));
            reg::delete_value(root, path, name, reg_view_flags(view))?;
            rec.hive = Some(hive.clone());
            rec.reg_path = Some(path.clone());
            rec.reg_view = Some(view.clone());
            rec.value_name = Some(name.clone());
            rec.reg_value = Some(value.clone());
        }
        "startupFolder" => {
            let original = entry.folder.as_ref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            let dir = startup_disabled_dir();
            paths::ensure_dir(&dir)?;
            let file_name = Path::new(original).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "item".to_string());
            let suffix = it.id.strip_prefix("folder:").unwrap_or("item");
            let stored = dir.join(format!("{}-{}", &suffix[..suffix.len().min(16)], file_name));
            log.cmd(format!("Move-Item -LiteralPath '{}' -Destination '{}'", original, stored.display()), Some("Disable startup folder item".to_string()));
            fs::rename(original, &stored).map_err(|e| AppError::new("err.io", format!("Could not move startup item: {}", e)))?;
            rec.original_path = Some(original.clone());
            rec.stored_path = Some(stored.to_string_lossy().to_string());
        }
        "service" => {
            let (svc_name, start, delayed) = entry.service.as_ref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            if PROTECTED_SERVICES.contains(&svc_name.to_lowercase().as_str()) {
                return Err(AppError::new("err.invalid_request", "Protected system service"));
            }
            let key = format!(r"SYSTEM\CurrentControlSet\Services\{}", svc_name);
            log.info("log.startup.service", format!("Setting service {} start type to Disabled (was {})", svc_name, start));
            reg::set_u32(HKEY_LOCAL_MACHINE, &key, "Start", 4, View::Default)?;
            rec.service_name = Some(svc_name.clone());
            rec.original_start = Some(*start);
            rec.original_delayed = *delayed;
        }
        "task" => {
            let (task_path, task_name, author) = entry.task.as_ref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            log.info("log.startup.task", format!("Disabling scheduled task {}{}", task_path, task_name));
            let out = run_ps_env(
                log,
                "Disable-ScheduledTask -TaskPath $env:SC_TASK_PATH -TaskName $env:SC_TASK_NAME -ErrorAction Stop | Out-Null",
                &[("SC_TASK_PATH", task_path.as_str()), ("SC_TASK_NAME", task_name.as_str())],
            )?;
            if !out.ok {
                return Err(AppError::new("err.command_failed", "Disable-ScheduledTask failed").detail(out.combined()));
            }
            rec.task_path = Some(task_path.clone());
            rec.task_name = Some(task_name.clone());
            rec.publisher = if author.is_empty() { None } else { Some(author.clone()) };
        }
        _ => return Err(AppError::code("err.invalid_request")),
    }
    Ok(rec)
}

fn enable_record(rec: &DisabledRecord, log: &mut Logger) -> AppResult<()> {
    match rec.kind.as_str() {
        "run" => {
            let hive = rec.hive.as_deref().unwrap_or("");
            let root = root_from_hive(hive).ok_or_else(|| AppError::code("err.invalid_request"))?;
            let path = rec.reg_path.as_deref().unwrap_or(RUN_KEY);
            let view = rec.reg_view.as_deref().unwrap_or("default");
            let name = rec.value_name.as_deref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            let value = rec.reg_value.as_deref().unwrap_or("");
            log.info("log.startup.run", format!("Restoring registry value {}\\{}", path, name));
            reg::set_string(root, path, name, value, reg_view_flags(view))?;
        }
        "startupFolder" => {
            let original = rec.original_path.as_deref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            let stored = rec.stored_path.as_deref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            if Path::new(original).exists() {
                return Err(AppError::new("err.invalid_request", "A file with the same name already exists in the Startup folder"));
            }
            if !Path::new(stored).exists() {
                return Err(AppError::new("err.not_found", "The saved startup item is missing"));
            }
            log.cmd(format!("Move-Item -LiteralPath '{}' -Destination '{}'", stored, original), Some("Re-enable startup folder item".to_string()));
            if let Some(parent) = Path::new(original).parent() {
                paths::ensure_dir(parent)?;
            }
            fs::rename(stored, original).map_err(|e| AppError::new("err.io", format!("Could not restore startup item: {}", e)))?;
        }
        "service" => {
            let svc_name = rec.service_name.as_deref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            let key = format!(r"SYSTEM\CurrentControlSet\Services\{}", svc_name);
            let start = rec.original_start.unwrap_or(2);
            log.info("log.startup.service", format!("Restoring service {} start type to {}", svc_name, start));
            reg::set_u32(HKEY_LOCAL_MACHINE, &key, "Start", start, View::Default)?;
            match rec.original_delayed {
                Some(true) => {
                    reg::set_u32(HKEY_LOCAL_MACHINE, &key, "DelayedAutostart", 1, View::Default)?;
                }
                Some(false) => {
                    let _ = reg::delete_value(HKEY_LOCAL_MACHINE, &key, "DelayedAutostart", View::Default);
                }
                None => {
                    let _ = reg::delete_value(HKEY_LOCAL_MACHINE, &key, "DelayedAutostart", View::Default);
                }
            }
        }
        "task" => {
            let task_path = rec.task_path.as_deref().unwrap_or("\\");
            let task_name = rec.task_name.as_deref().ok_or_else(|| AppError::code("err.invalid_request"))?;
            log.info("log.startup.task", format!("Enabling scheduled task {}{}", task_path, task_name));
            let out = run_ps_env(
                log,
                "Enable-ScheduledTask -TaskPath $env:SC_TASK_PATH -TaskName $env:SC_TASK_NAME -ErrorAction Stop | Out-Null",
                &[("SC_TASK_PATH", task_path), ("SC_TASK_NAME", task_name)],
            )?;
            if !out.ok {
                return Err(AppError::new("err.command_failed", "Enable-ScheduledTask failed").detail(out.combined()));
            }
        }
        _ => return Err(AppError::code("err.invalid_request")),
    }
    Ok(())
}

fn delete_delay_task(delay: &DelayRecord, log: &mut Logger) -> AppResult<()> {
    let out = run_cmd(log, "schtasks.exe", &["/Delete", "/TN", &delay.task_name, "/F"])?;
    if !out.ok {
        log.warn("log.startup.delay_delete_failed", format!("Could not delete scheduled task {}: {}", delay.task_name, out.combined()));
    }
    Ok(())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn delay_task_xml(command: &str, seconds: u32, user: &str) -> AppResult<String> {
    let (exe_raw, args_raw) = split_command_public(command);
    let exe = expand_env_vars(&exe_raw);
    let args = expand_env_vars(&args_raw);
    let lower_ext = exe.to_lowercase();
    let (cmd, argument) = if lower_ext.ends_with(".lnk") || lower_ext.ends_with(".url") || lower_ext.ends_with(".website") {
        ("cmd.exe".to_string(), format!("/c start \"\" \"{}\"", exe))
    } else {
        (exe, args)
    };
    if cmd.trim().is_empty() {
        return Err(AppError::new("err.invalid_request", "Empty startup command"));
    }
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>SwiftClean</Author>
    <Description>SwiftClean delayed startup launcher</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
      <Delay>PT{seconds}S</Delay>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{cmd}</Command>
      <Arguments>{args}</Arguments>
    </Exec>
  </Actions>
</Task>
"#,
        user = xml_escape(user),
        seconds = seconds,
        cmd = xml_escape(&cmd),
        args = xml_escape(&argument),
    ))
}

fn split_command_public(cmd: &str) -> (String, String) {
    let s = cmd.trim();
    if let Some(rest) = s.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return (rest[..end].to_string(), rest[end + 1..].trim().to_string());
        }
    }
    match s.find(|c: char| c.is_whitespace()) {
        Some(idx) => (s[..idx].to_string(), s[idx..].trim().to_string()),
        None => (s.to_string(), String::new()),
    }
}

fn current_user() -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    let domain = std::env::var("USERDOMAIN").unwrap_or_default();
    if user.is_empty() {
        return String::new();
    }
    if domain.is_empty() {
        user
    } else {
        format!("{}\\{}", domain, user)
    }
}

// ------------------------------------------------------------------ public operations

pub fn toggle(item_id: &str, enabled: bool, log: &mut Logger) -> AppResult<StartupToggleResult> {
    let mut state = load_state();
    if enabled {
        let Some(rec) = state.disabled.iter().find(|r| r.id == item_id).cloned() else {
            // Already enabled (or unknown item).
            let live = scan_live(log);
            if live.iter().any(|e| e.item.id == item_id) {
                return Ok(StartupToggleResult { id: item_id.to_string(), enabled: true });
            }
            return Err(AppError::code("err.not_found_item"));
        };
        if let Some(d) = state.delayed.iter().find(|d| d.id == item_id).cloned() {
            delete_delay_task(&d, log)?;
            state.delayed.retain(|x| x.id != item_id);
            // Persist the removed delay before touching the original entry so a
            // failed restore never leaves a dangling delay record on disk.
            save_state(&state)?;
        }
        enable_record(&rec, log)?;
        state.disabled.retain(|r| r.id != item_id);
        save_state(&state)?;
        log.success("log.startup.enabled", format!("Enabled startup item {}", rec.name));
        Ok(StartupToggleResult { id: item_id.to_string(), enabled: true })
    } else {
        // Turning off: remove any delay first.
        if let Some(d) = state.delayed.iter().find(|d| d.id == item_id).cloned() {
            delete_delay_task(&d, log)?;
            state.delayed.retain(|x| x.id != item_id);
        }
        if state.disabled.iter().any(|r| r.id == item_id) {
            save_state(&state)?;
            return Ok(StartupToggleResult { id: item_id.to_string(), enabled: false });
        }
        let live = scan_live(log);
        let Some(entry) = live.into_iter().find(|e| e.item.id == item_id) else {
            return Err(AppError::code("err.not_found_item"));
        };
        let rec = disable_live(&entry, log)?;
        let name = rec.name.clone();
        state.disabled.push(rec);
        save_state(&state)?;
        log.success("log.startup.disabled", format!("Disabled startup item {}", name));
        Ok(StartupToggleResult { id: item_id.to_string(), enabled: false })
    }
}

pub fn delay(item_id: &str, seconds: u32, log: &mut Logger) -> AppResult<StartupDelayResult> {
    if !(5..=600).contains(&seconds) {
        return Err(AppError::new("err.invalid_request", "Delay must be between 5 and 600 seconds"));
    }
    let mut state = load_state();
    let live = scan_live(log);
    let existing_rec = state.disabled.iter().find(|r| r.id == item_id).cloned();
    let mut newly_disabled = false;
    let rec = if let Some(rec) = existing_rec {
        // Already disabled: only allow when it is a run/folder item and no delay exists.
        if !matches!(rec.kind.as_str(), "run" | "startupFolder") {
            return Err(AppError::new("err.unsupported", "Delays are only supported for Run keys and Startup folder items"));
        }
        if state.delayed.iter().any(|d| d.id == item_id) {
            return Err(AppError::new("err.invalid_request", "This item already has a launch delay"));
        }
        rec
    } else {
        let Some(entry) = live.into_iter().find(|e| e.item.id == item_id) else {
            return Err(AppError::code("err.not_found_item"));
        };
        if !matches!(entry.item.kind.as_str(), "run" | "startupFolder") {
            return Err(AppError::new("err.unsupported", "Delays are only supported for Run keys and Startup folder items"));
        }
        let rec = disable_live(&entry, log)?;
        state.disabled.push(rec.clone());
        save_state(&state)?;
        newly_disabled = true;
        rec
    };

    // Undo a disable we just made; an item the user had already disabled stays disabled.
    let mut rollback = |rec: &DisabledRecord, state: &mut StartupState, log: &mut Logger| {
        if newly_disabled {
            if let Err(e) = enable_record(rec, log) {
                log.warn("log.startup.rollback_failed", e.to_string());
            }
            state.disabled.retain(|r| r.id != item_id);
            let _ = save_state(state);
        }
    };

    // Create the per-user delayed scheduled task.
    let user = current_user();
    if user.is_empty() {
        rollback(&rec, &mut state, log);
        return Err(AppError::new("err.command_failed", "Could not determine the current user"));
    }
    let xml = match delay_task_xml(&rec.command, seconds, &user) {
        Ok(x) => x,
        Err(e) => {
            rollback(&rec, &mut state, log);
            return Err(e);
        }
    };
    let xml_path = paths::state_dir().join(format!("delay-{}.xml", paths::timestamp_id()));
    paths::ensure_dir(&paths::state_dir())?;
    // schtasks expects UTF-16 LE with a BOM for XML files.
    let mut bytes: Vec<u8> = vec![0xFF, 0xFE];
    for unit in xml.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    if let Err(e) = fs::write(&xml_path, &bytes) {
        rollback(&rec, &mut state, log);
        return Err(e.into());
    }
    let short_hash = item_id.split(':').nth(1).unwrap_or(item_id);
    let task_name = format!("SwiftClean\\Delayed\\sc-{}", &short_hash[..short_hash.len().min(32)]);
    let create = run_cmd(log, "schtasks.exe", &["/Create", "/TN", &task_name, "/XML", &xml_path.to_string_lossy(), "/F"]);
    let _ = fs::remove_file(&xml_path);
    let create = match create {
        Ok(c) => c,
        Err(e) => {
            rollback(&rec, &mut state, log);
            return Err(e);
        }
    };
    if !create.ok {
        rollback(&rec, &mut state, log);
        return Err(AppError::new("err.command_failed", "Could not create the delayed launch task").detail(create.combined()));
    }
    state.delayed.push(DelayRecord { id: item_id.to_string(), seconds, task_name });
    save_state(&state)?;
    log.success("log.startup.delayed", format!("{} will launch after {} seconds", rec.name, seconds));
    Ok(StartupDelayResult { id: item_id.to_string(), seconds })
}

pub fn undelay(item_id: &str, log: &mut Logger) -> AppResult<StartupIdResult> {
    let mut state = load_state();
    let Some(d) = state.delayed.iter().find(|d| d.id == item_id).cloned() else {
        return Err(AppError::code("err.not_found_item"));
    };
    delete_delay_task(&d, log)?;
    state.delayed.retain(|x| x.id != item_id);
    save_state(&state)?;
    if let Some(rec) = state.disabled.iter().find(|r| r.id == item_id).cloned() {
        enable_record(&rec, log)?;
        state.disabled.retain(|r| r.id != item_id);
        save_state(&state)?;
        log.success("log.startup.undelayed", format!("Removed delay from {}", rec.name));
    }
    Ok(StartupIdResult { id: item_id.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_missing_executables_but_not_shell_builtins() {
        assert!(!missing_target("cmd.exe /c echo hi"));
        assert!(!missing_target("\"C:\\Windows\\System32\\cmd.exe\" /c echo hi"));
        assert!(missing_target("\"C:\\SwiftCleanMissingTest\\gone.exe\" --flag"));
        assert!(!missing_target("C:\\Program Files\\App\\app.exe --flag"));
    }
}

#[allow(dead_code)]
fn _unused(p: &Path, w: &win::OwnedHandle) {
    let _ = (p, w.raw());
}
