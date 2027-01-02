//! Tauri commands exposed to the frontend. Read-only, non-privileged work runs
//! in this process; everything that changes machine state goes through the
//! elevated helper via `priv_op`.

use crate::bridge;
use crate::logging;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use swiftclean_core::error::{AppError, AppResult};
use swiftclean_core::types::*;
use swiftclean_core::util::{self, Logger, Throttle};
use swiftclean_core::{clean, disk, paths, power, startup, sysinfo, uninstall, win};
use tauri::{AppHandle, Emitter, WebviewWindow};

const RELEASES_LATEST: &str = "https://api.github.com/repos/MrZidez/SwiftClean/releases/latest";
const RELEASES_DOWNLOAD_PREFIX: &str = "https://github.com/MrZidez/SwiftClean/releases/download/";

fn settings_path() -> PathBuf {
    paths::app_data_dir().join("settings.json")
}

// ------------------------------------------------------------------ app / settings

#[tauri::command]
pub fn app_info() -> AppInfo {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .map(|d| d.to_string_lossy().to_string())
        .unwrap_or_default();
    AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        os_name: sysinfo::os_name(),
        os_build: sysinfo::os_build(),
        data_dir: paths::app_data_dir().to_string_lossy().to_string(),
        log_dir: paths::log_dir().to_string_lossy().to_string(),
        is_admin: win::is_process_elevated(),
        exe_dir,
    }
}

#[tauri::command]
pub fn detect_language() -> String {
    let langid = (unsafe { win::GetUserDefaultUILanguage() } as u32) & 0x03ff;
    let code = match langid {
        0x09 => "en",
        0x19 => "ru",
        0x04 => "zh",
        0x0a => "es",
        0x07 => "de",
        0x0c => "fr",
        0x16 => "pt",
        0x11 => "ja",
        0x12 => "ko",
        0x1f => "tr",
        _ => "en",
    };
    code.to_string()
}

#[tauri::command]
pub fn load_settings() -> Option<Value> {
    let text = fs::read_to_string(settings_path()).ok()?;
    serde_json::from_str::<Value>(&text).ok()
}

#[tauri::command]
pub fn save_settings(settings: Value) -> AppResult<()> {
    let data = serde_json::to_vec_pretty(&settings)?;
    util::atomic_write(&settings_path(), &data)
}

#[tauri::command]
pub fn set_backdrop(window: WebviewWindow, mode: String, dark: bool, glass: f64) -> AppResult<()> {
    #[cfg(target_os = "windows")]
    {
        use window_vibrancy::{apply_acrylic, apply_mica, clear_acrylic, clear_mica};
        let _ = clear_mica(&window);
        let _ = clear_acrylic(&window);
        match mode.as_str() {
            "mica" => {
                let _ = apply_mica(&window, Some(dark));
            }
            "acrylic" => {
                let g = (glass.clamp(0.0, 100.0) / 100.0) as f64;
                let alpha = ((g * 255.0).round() as u32).clamp(1, 255) as u8;
                let (r, gr, b) = if dark { (16u8, 18u8, 24u8) } else { (248u8, 249u8, 252u8) };
                let _ = apply_acrylic(&window, Some((r, gr, b, alpha)));
            }
            _ => {}
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (window, mode, dark, glass);
    }
    Ok(())
}

#[tauri::command]
pub fn log_ui(entry: LogEvent) {
    logging::persist(&entry);
}

fn allowed_external_url(target: &str) -> bool {
    if matches!(
        target,
        "https://github.com/MrZidez/SwiftClean" | "https://github.com/MrZidez" | "ms-settings:powersleep"
    ) {
        return true;
    }
    // Release pages and assets for the official repository only.
    if let Some(rest) = target.strip_prefix("https://github.com/MrZidez/SwiftClean/releases") {
        return rest.is_empty() || rest.starts_with('/');
    }
    false
}

#[tauri::command]
pub fn open_external(app: AppHandle, target: String) -> AppResult<()> {
    let resolved: String = match target.as_str() {
        "data" => paths::app_data_dir().to_string_lossy().to_string(),
        "logs" => paths::log_dir().to_string_lossy().to_string(),
        "exe" => std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_string_lossy().to_string()))
            .unwrap_or_default(),
        t if allowed_external_url(t) => t.to_string(),
        _ => return Err(AppError::new("err.invalid_request", format!("Opening '{}' is not allowed", target))),
    };
    if resolved.is_empty() {
        return Err(AppError::new("err.not_found", "The target folder does not exist"));
    }
    if matches!(target.as_str(), "data" | "logs") {
        paths::ensure_dir(Path::new(&resolved))?;
    }
    logging::log_cmd(&app, format!("ShellExecute open: {}", resolved), None);
    if !win::shell_open(&resolved) {
        return Err(AppError::new("err.command_failed", format!("Could not open {}", resolved)));
    }
    Ok(())
}

#[tauri::command]
pub fn reveal_path(app: AppHandle, path: String) -> AppResult<()> {
    let norm = paths::normalize_path(&path).ok_or_else(|| AppError::new("err.invalid_request", "Invalid path"))?;
    if !norm.exists() {
        return Err(AppError::new("err.not_found", "The path no longer exists").detail(norm.to_string_lossy().to_string()));
    }
    let norm_s = norm.to_string_lossy().to_string();
    let (program, args): (&str, Vec<String>) = if norm.is_dir() {
        ("explorer.exe", vec![norm_s.clone()])
    } else {
        ("explorer.exe", vec![format!("/select,{}", norm_s)])
    };
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    logging::log_cmd(&app, util::cmd_display(program, &arg_refs), Some("Reveal in File Explorer".to_string()));
    use std::os::windows::process::CommandExt;
    std::process::Command::new(program)
        .args(&args)
        .creation_flags(util::CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| AppError::new("err.command_failed", format!("Could not open Explorer: {}", e)))?;
    Ok(())
}

// ------------------------------------------------------------------ helper

#[tauri::command]
pub fn helper_status(app: AppHandle) -> HelperStatus {
    bridge::status(&app)
}

#[tauri::command(async)]
pub fn helper_start(app: AppHandle) -> AppResult<HelperStatus> {
    bridge::start(&app)
}

#[tauri::command]
pub fn helper_stop(app: AppHandle) {
    bridge::stop(&app);
}

#[tauri::command(async)]
pub fn priv_op(app: AppHandle, op: String, params: Option<Value>) -> AppResult<Value> {
    bridge::priv_op(&app, &op, params.unwrap_or_else(|| json!({})))
}

// ------------------------------------------------------------------ system / power / cleaner

#[tauri::command]
pub fn system_overview() -> SystemOverview {
    sysinfo::system_overview()
}

#[tauri::command(async)]
pub fn power_overview(app: AppHandle) -> PowerOverview {
    let mut sink = |ev: LogEvent| logging::emit(&app, ev);
    let mut log = Logger::new("app", &mut sink);
    power::overview(&mut log)
}

#[tauri::command(async)]
pub fn cleaner_scan(app: AppHandle) -> AppResult<CleanScan> {
    if bridge::status(&app).active {
        match bridge::priv_op(&app, "clean.scan", json!({})) {
            Ok(v) => return serde_json::from_value::<CleanScan>(v).map_err(|e| AppError::new("err.parse", e.to_string())),
            Err(e) if matches!(e.code.as_str(), "err.no_helper" | "err.helper_exited" | "err.helper_timeout") => {
                // Fall back to a non-elevated scan when the helper just went away.
            }
            Err(e) => return Err(e),
        }
    }
    Ok(clean::scan(false))
}

#[tauri::command(async)]
pub fn disk_scan(app: AppHandle, path: String, scan_id: String) -> AppResult<DiskReport> {
    let mut throttle = Throttle::new(120);
    let result = disk::scan(&path, |files, bytes, current| {
        if throttle.ready() {
            let _ = app.emit(
                "disk://progress",
                DiskProgress { scan_id: scan_id.clone(), files, bytes, current: current.to_string() },
            );
        }
    })?;
    let _ = app.emit(
        "disk://progress",
        DiskProgress { scan_id: scan_id.clone(), files: result.total_files, bytes: result.total_bytes, current: String::new() },
    );
    Ok(result)
}

// ------------------------------------------------------------------ read-only system lists

#[tauri::command(async)]
pub fn startup_scan(app: AppHandle) -> StartupScan {
    let mut sink = |ev: LogEvent| logging::emit(&app, ev);
    let mut log = Logger::new("app", &mut sink);
    startup::scan(&mut log)
}

#[tauri::command(async)]
pub fn uninstall_list() -> Vec<InstalledApp> {
    uninstall::list()
}

// ------------------------------------------------------------------ updater

fn agent() -> ureq::Agent {
    // `ureq` does not pick up its `native-tls` feature automatically: the TLS connector
    // has to be attached explicitly so HTTPS requests use Windows' SChannel stack.
    let connector = native_tls::TlsConnector::new().expect("initialize native TLS connector");
    ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(connector))
        .user_agent("SwiftClean-Updater")
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .build()
}

fn friendly_net_error(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("GitHub returned HTTP status {}", code),
        ureq::Error::Transport(t) => format!("Network error: {}", t),
    }
}

fn parse_version(v: &str) -> Vec<u64> {
    let s = v.trim().trim_start_matches(['v', 'V']);
    let core = s.split(['-', '+']).next().unwrap_or(s);
    let mut parts: Vec<u64> = core
        .split('.')
        .map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse::<u64>().unwrap_or(0))
        .collect();
    while parts.len() < 3 {
        parts.push(0);
    }
    parts
}

fn is_newer(latest: &str, current: &str) -> bool {
    let latest_is_pre = latest.trim().contains('-');
    let current_is_stable = !current.trim().contains('-');
    match parse_version(latest).cmp(&parse_version(current)) {
        std::cmp::Ordering::Greater => true,
        // A prerelease of the same version is never newer; a stable release does supersede
        // a prerelease that carries the same version number.
        std::cmp::Ordering::Equal => !latest_is_pre && !current_is_stable,
        std::cmp::Ordering::Less => false,
    }
}

fn empty_update_info(current: &str, error: Option<String>) -> UpdateInfo {
    UpdateInfo {
        current_version: current.to_string(),
        latest_version: None,
        has_update: false,
        published_at: None,
        notes: String::new(),
        release_url: None,
        portable_url: None,
        portable_name: None,
        checksums_url: None,
        error,
    }
}

#[tauri::command(async)]
pub fn updater_check(app: AppHandle) -> UpdateInfo {
    let current = env!("CARGO_PKG_VERSION").to_string();
    logging::simple(&app, "app", "info", "log.updater.check", "Checking GitHub for a newer SwiftClean release", None);

    let resp = match agent().get(RELEASES_LATEST).set("Accept", "application/vnd.github+json").call() {
        Ok(r) => r,
        Err(ureq::Error::Status(404, _)) => {
            let msg = "No published SwiftClean releases were found on GitHub yet".to_string();
            logging::simple(&app, "app", "info", "log.updater.check_failed", "No published releases found yet", None);
            return empty_update_info(&current, Some(msg));
        }
        Err(e) => {
            let msg = friendly_net_error(&e);
            logging::simple(&app, "app", "warn", "log.updater.check_failed", "Update check failed", Some(msg.clone()));
            return empty_update_info(&current, Some(msg));
        }
    };
    let json: Value = match resp.into_json::<Value>() {
        Ok(v) => v,
        Err(e) => {
            let msg = e.to_string();
            logging::simple(&app, "app", "warn", "log.updater.check_failed", "Update check failed", Some(msg.clone()));
            return empty_update_info(&current, Some(msg));
        }
    };

    let tag = json.get("tag_name").and_then(|t| t.as_str()).unwrap_or("").trim().to_string();
    if tag.is_empty() {
        return empty_update_info(&current, Some("The latest release has no version tag".to_string()));
    }
    let latest = tag.trim_start_matches(['v', 'V']).to_string();

    let mut portable_url = None;
    let mut portable_name = None;
    let mut checksums_url = None;
    if let Some(assets) = json.get("assets").and_then(|a| a.as_array()) {
        for asset in assets {
            let name = asset.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let url = asset.get("browser_download_url").and_then(|u| u.as_str()).unwrap_or("").to_string();
            if name.ends_with("_x64-portable.zip") {
                portable_name = Some(name.to_string());
                portable_url = Some(url);
            } else if name.eq_ignore_ascii_case("SHA256SUMS.txt") {
                checksums_url = Some(url);
            }
        }
    }

    let has_update = is_newer(&latest, &current);
    let info = UpdateInfo {
        current_version: current.clone(),
        latest_version: Some(latest.clone()),
        has_update,
        published_at: json.get("published_at").and_then(|v| v.as_str()).map(|s| s.to_string()),
        notes: json.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        release_url: json.get("html_url").and_then(|v| v.as_str()).map(|s| s.to_string()),
        portable_url,
        portable_name,
        checksums_url,
        error: None,
    };
    if has_update {
        logging::simple(&app, "app", "info", "log.updater.available", format!("SwiftClean v{} is available", latest), Some(format!("Current version: v{}", current)));
    } else {
        logging::simple(&app, "app", "info", "log.updater.up_to_date", format!("SwiftClean v{} is up to date", current), None);
    }
    info
}

#[tauri::command(async)]
pub fn updater_download(app: AppHandle, url: String, name: String) -> AppResult<String> {
    if !url.starts_with(RELEASES_DOWNLOAD_PREFIX) {
        return Err(AppError::new("err.invalid_request", "Unexpected update download URL"));
    }
    let valid_name = !name.is_empty()
        && name.len() <= 128
        && name.ends_with(".zip")
        && name.contains("portable")
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !valid_name {
        return Err(AppError::new("err.invalid_request", "Unexpected update asset name"));
    }

    let dir = paths::updates_dir();
    paths::ensure_dir(&dir)?;
    let dest = dir.join(&name);
    let part = dir.join(format!("{}.part", name));
    let _ = fs::remove_file(&dest);
    let _ = fs::remove_file(&part);
    logging::log_cmd(&app, format!("GET {}", url), Some(format!("Downloading update to {}", dest.display())));

    let resp = agent().get(&url).call().map_err(|e| AppError::new("err.update_download", e.to_string()))?;
    let total = resp.header("Content-Length").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut file = fs::File::create(&part)?;
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut throttle = Throttle::new(100);
    let _ = app.emit("updater://progress", UpdateProgress { downloaded: 0, total, phase: "download".to_string() });
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                drop(file);
                let _ = fs::remove_file(&part);
                return Err(AppError::new("err.update_download", e.to_string()));
            }
        };
        if n == 0 {
            break;
        }
        if let Err(e) = file.write_all(&buf[..n]) {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err(e.into());
        }
        downloaded += n as u64;
        if downloaded > 500 * 1024 * 1024 {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err(AppError::new("err.update_download", "The update archive is unexpectedly large"));
        }
        if throttle.ready() {
            let _ = app.emit("updater://progress", UpdateProgress { downloaded, total, phase: "download".to_string() });
        }
    }
    drop(file);
    if total > 0 && downloaded != total {
        let _ = fs::remove_file(&part);
        return Err(AppError::new("err.update_download", "The download was incomplete"));
    }
    fs::rename(&part, &dest)?;
    let _ = app.emit(
        "updater://progress",
        UpdateProgress { downloaded, total: if total > 0 { total } else { downloaded }, phase: "verify".to_string() },
    );

    // Verify the archive against SHA256SUMS.txt from the same release.
    let base = url
        .rsplit_once('/')
        .map(|(b, _)| b.to_string())
        .ok_or_else(|| AppError::new("err.invalid_request", "Invalid update URL"))?;
    let sums_url = format!("{}/SHA256SUMS.txt", base);
    logging::log_cmd(&app, format!("GET {}", sums_url), Some("Fetching release checksums".to_string()));
    let sums_text = match agent().get(&sums_url).call() {
        Ok(r) => match r.into_string() {
            Ok(t) => t,
            Err(e) => {
                let _ = fs::remove_file(&dest);
                return Err(AppError::new("err.update_checksum", format!("Could not read SHA256SUMS.txt: {}", e)));
            }
        },
        Err(e) => {
            let _ = fs::remove_file(&dest);
            return Err(AppError::new("err.update_checksum", format!("Could not download SHA256SUMS.txt: {}", e)));
        }
    };

    let mut expected: Option<String> = None;
    for line in sums_text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(fname) = parts.next() else { continue };
        let fname = fname.trim_start_matches('*');
        if fname.eq_ignore_ascii_case(&name) && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            expected = Some(hash.to_lowercase());
            break;
        }
    }
    let Some(expected) = expected else {
        let _ = fs::remove_file(&dest);
        return Err(AppError::new("err.update_checksum", "SHA256SUMS.txt does not list this update archive"));
    };
    let actual = match util::sha256_file(&dest) {
        Ok(a) => a,
        Err(e) => {
            let _ = fs::remove_file(&dest);
            return Err(e);
        }
    };
    if !actual.eq_ignore_ascii_case(&expected) {
        let _ = fs::remove_file(&dest);
        logging::simple(&app, "app", "error", "log.updater.checksum_failed", "Update archive checksum verification failed", Some(format!("expected {}, got {}", expected, actual)));
        return Err(AppError::new("err.update_checksum", "The downloaded update archive failed SHA-256 verification"));
    }

    logging::simple(&app, "app", "success", "log.updater.downloaded", format!("Update downloaded and verified ({} bytes)", downloaded), Some(dest.to_string_lossy().to_string()));
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command(async)]
pub fn updater_install(app: AppHandle, zip_path: String) -> AppResult<()> {
    let norm = paths::normalize_path(&zip_path).ok_or_else(|| AppError::new("err.invalid_request", "Invalid update archive path"))?;
    let updates = paths::updates_dir().to_string_lossy().to_string();
    let norm_s = norm.to_string_lossy().to_string();
    if norm_s.to_lowercase() == updates.to_lowercase() || !paths::path_is_under(&norm_s, &updates) {
        return Err(AppError::new("err.invalid_request", "Updates must be installed from the SwiftClean updates folder"));
    }
    if !norm.is_file() {
        return Err(AppError::new("err.not_found", "The downloaded update archive was not found"));
    }

    if !bridge::status(&app).active {
        bridge::start(&app)?;
    }

    let sha256 = util::sha256_file(&norm)?;
    let _ = app.emit("updater://progress", UpdateProgress { downloaded: 0, total: 0, phase: "apply".to_string() });
    bridge::priv_op(&app, "updater.apply", json!({ "zipPath": norm_s, "sha256": sha256 }))?;
    bridge::stop(&app);

    let exe = std::env::current_exe().map_err(|e| AppError::new("err.updater_apply", e.to_string()))?;
    if let Some(dir) = exe.parent() {
        swiftclean_core::updater::cleanup_old_binaries(dir);
    }

    logging::simple(&app, "app", "info", "log.updater.restart", "Restarting SwiftClean with the new version", None);
    std::process::Command::new(&exe)
        .spawn()
        .map_err(|e| AppError::new("err.updater_apply", format!("Could not start the new version: {}", e)))?;
    let handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        handle.exit(0);
    });
    Ok(())
}
