//! Classic desktop program uninstaller with cautious leftover discovery.

use crate::clean;
use crate::error::{AppError, AppResult};
use crate::paths;
use crate::reg::{self, View};
use crate::types::{InstalledApp, LeftoverCandidate, LeftoverDeleteResult, LeftoverList, UninstallRunResult};
use crate::util::{expand_env_vars, Logger};
use crate::win;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use winreg::enums::{HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER};

const UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

fn app_id(hive: &str, key: &str) -> String {
    let mut h = Sha256::new();
    h.update(format!("{}|{}", hive, key.to_lowercase()).as_bytes());
    let digest = h.finalize();
    format!("{}-{}", hive, hex::encode(&digest[..8]))
}

fn format_install_date(raw: &str) -> String {
    let d = raw.trim();
    if d.len() == 8 && d.chars().all(|c| c.is_ascii_digit()) {
        format!("{}-{}-{}", &d[0..4], &d[4..6], &d[6..8])
    } else {
        d.to_string()
    }
}

fn read_hive(root: winreg::HKEY, hive: &str, view: View, out: &mut Vec<InstalledApp>) {
    let Some(base) = reg::open_read(root, UNINSTALL_KEY, view) else { return };
    for sub in base.enum_keys().flatten() {
        let Some(key) = reg::open_read(root, &format!("{}\\{}", UNINSTALL_KEY, sub), view) else { continue };
        let get_s = |name: &str| -> String {
            match key.get_value::<String, _>(name) {
                Ok(v) => v.trim().to_string(),
                Err(_) => String::new(),
            }
        };
        let name = get_s("DisplayName");
        if name.is_empty() {
            continue;
        }
        let mut uninstall = get_s("UninstallString");
        let quiet = get_s("QuietUninstallString");
        let windows_installer = key.get_value::<u32, _>("WindowsInstaller").unwrap_or(0) == 1;
        if uninstall.is_empty() {
            if !quiet.is_empty() {
                uninstall = quiet;
            } else if windows_installer && sub.starts_with('{') {
                uninstall = format!("MsiExec.exe /I{}", sub);
            }
        }
        if uninstall.is_empty() {
            continue;
        }
        let system_component = key.get_value::<u32, _>("SystemComponent").unwrap_or(0) == 1
            || {
                let rt = get_s("ReleaseType");
                !rt.is_empty() && (rt.contains("Update") || rt.contains("Hotfix") || rt.contains("Security"))
            }
            || {
                let parent = get_s("ParentKeyName");
                !parent.is_empty()
            }
            || {
                let lower = sub.to_lowercase();
                lower.starts_with("kb") && lower[2..].chars().all(|c| c.is_ascii_digit())
            };
        let size_kb = key.get_value::<u32, _>("EstimatedSize").ok();
        let id = app_id(hive, &sub);
        out.push(InstalledApp {
            id,
            name,
            publisher: get_s("Publisher"),
            version: get_s("DisplayVersion"),
            install_date: format_install_date(&get_s("InstallDate")),
            install_location: get_s("InstallLocation"),
            uninstall_string: uninstall,
            size_bytes: size_kb.map(|kb| kb as u64 * 1024),
            hive: hive.to_string(),
            key: sub,
            system_component,
        });
    }
}

pub fn list() -> Vec<InstalledApp> {
    let mut out = Vec::new();
    read_hive(HKEY_LOCAL_MACHINE, "hklm", View::Default, &mut out);
    read_hive(HKEY_LOCAL_MACHINE, "hklm32", View::Wow64_32, &mut out);
    read_hive(HKEY_CURRENT_USER, "hkcu", View::Default, &mut out);
    // De-duplicate identical names installed in multiple scopes? Keep all; ids are unique.
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.publisher.cmp(&b.publisher)));
    out
}

fn find_app(id: &str) -> AppResult<InstalledApp> {
    list().into_iter().find(|a| a.id == id).ok_or_else(|| AppError::code("err.app_not_found"))
}

/// Splits a Windows command line into executable and arguments, honouring quotes.
fn split_command(cmd: &str) -> (String, String) {
    let s = cmd.trim();
    if let Some(rest) = s.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            let exe = rest[..end].to_string();
            let args = rest[end + 1..].trim().to_string();
            return (exe, args);
        }
    }
    match s.find(|c: char| c.is_whitespace()) {
        Some(idx) => (s[..idx].to_string(), s[idx..].trim().to_string()),
        None => (s.to_string(), String::new()),
    }
}

fn msi_to_uninstall(args: &str) -> String {
    let lower = args.to_lowercase();
    if let Some(pos) = lower.find("/i") {
        let mut out = String::new();
        out.push_str(&args[..pos]);
        out.push_str("/X");
        out.push_str(&args[pos + 2..]);
        return out;
    }
    args.to_string()
}

pub fn run_uninstaller(app_id: &str, log: &mut Logger) -> AppResult<UninstallRunResult> {
    let app = find_app(app_id)?;
    let expanded = expand_env_vars(&app.uninstall_string);
    let (exe_raw, args_raw) = split_command(&expanded);
    if exe_raw.is_empty() {
        return Err(AppError::new("err.uninstall_failed", "Empty uninstall command"));
    }
    let exe_lower = exe_raw.to_lowercase();
    let is_msi = exe_lower.ends_with("msiexec.exe") || exe_lower == "msiexec";
    let exe = if is_msi { "msiexec.exe".to_string() } else { exe_raw.clone() };
    let args = if is_msi { msi_to_uninstall(&args_raw) } else { args_raw.clone() };

    log.cmd(
        format!("{} {}", exe, args),
        Some(format!("Uninstaller for {} (visible desktop window)", app.name)),
    );
    let handle = match win::shell_execute_ex(Some("open"), &exe, if args.is_empty() { None } else { Some(args.as_str()) }, win::SW_SHOWNORMAL) {
        Ok(h) => h,
        Err(win::LaunchError::Cancelled) => return Err(AppError::code("err.elevation_cancelled")),
        Err(win::LaunchError::Failed(code)) => {
            return Err(AppError::new("err.uninstall_failed", format!("Could not start the uninstaller (error {})", code)).detail(format!("{} {}", exe, args)));
        }
    };

    log.info("log.uninstall.started", format!("Uninstaller launched for {}; waiting for it to finish", app.name));
    let start = Instant::now();
    let timeout = Duration::from_secs(15 * 60);
    let mut finished = false;
    while start.elapsed() < timeout {
        if handle.wait(250) {
            finished = true;
            break;
        }
    }
    if finished {
        let exit_code = handle.exit_code().map(|c| c as i32);
        log.success("log.uninstall.finished", format!("Uninstaller exited with code {:?}", exit_code));
        Ok(UninstallRunResult { app_id: app_id.to_string(), launched: true, exit_code, timed_out: false })
    } else {
        log.warn("log.uninstall.timeout", format!("Uninstaller for {} is still running after 15 minutes", app.name));
        Ok(UninstallRunResult { app_id: app_id.to_string(), launched: true, exit_code: None, timed_out: true })
    }
}

// ------------------------------------------------------------------ leftovers

const GENERIC_TOKENS: &[&str] = &[
    "microsoft", "corporation", "corp", "inc", "incorporated", "ltd", "limited", "llc", "gmbh", "co", "company",
    "software", "technologies", "technology", "tech", "studio", "studios", "labs", "lab", "systems", "system",
    "the", "and", "for", "windows", "win", "app", "apps", "application", "applications", "version", "x64", "x86",
    "64", "32", "bit", "edition", "pro", "premium", "free", "player", "suite", "update", "updater", "desktop",
    "client", "server", "service", "services", "driver", "drivers", "package", "setup", "installer", "helper",
    "browser", "runtime", "platform", "framework", "tools", "tool", "utility", "utilities", "program", "programs",
    "enterprise", "home", "personal", "standard", "professional", "ultimate", "classic", "plus", "official",
];

fn normalized_tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_alphanumeric() {
            cur.push(c.to_ascii_lowercase());
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn distinctive_tokens(s: &str) -> Vec<String> {
    normalized_tokens(s)
        .into_iter()
        .filter(|t| t.len() >= 3 && !GENERIC_TOKENS.contains(&t.as_str()) && !t.chars().all(|c| c.is_ascii_digit()))
        .collect()
}

fn norm_name(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect()
}

fn is_protected_base(path: &Path) -> bool {
    let s = path.to_string_lossy().replace('/', "\\").to_lowercase();
    let s = s.trim_end_matches('\\');
    let sysroot = paths::system_root().to_string_lossy().to_lowercase();
    let sysroot = sysroot.trim_end_matches('\\');
    if s.len() <= 3 {
        return true;
    }
    if s == sysroot || s == format!("{}\\system32", sysroot) || s == format!("{}\\syswow64", sysroot) {
        return true;
    }
    if s.contains("\\windows\\installer") || s.ends_with("\\package cache") || s.ends_with("\\programdata\\microsoft") {
        return true;
    }
    false
}

fn matches_app(dir_norm: &str, app_tokens: &[String], publisher_tokens: &[String]) -> bool {
    for t in app_tokens {
        if t.len() >= 3 && dir_norm.contains(t.as_str()) {
            return true;
        }
    }
    for t in publisher_tokens {
        if t.len() >= 4 && dir_norm.contains(t.as_str()) {
            return true;
        }
    }
    false
}

pub fn leftovers(app_id: &str, log: &mut Logger) -> AppResult<LeftoverList> {
    let app = find_app(app_id)?;
    let app_tokens = distinctive_tokens(&app.name);
    let publisher_tokens = distinctive_tokens(&app.publisher);
    if app_tokens.is_empty() && publisher_tokens.is_empty() {
        return Ok(LeftoverList { candidates: vec![] });
    }
    let install_base: Option<PathBuf> = if !app.install_location.trim().is_empty() {
        paths::normalize_path(&expand_env_vars(&app.install_location)).filter(|p| p.is_dir() && !is_protected_base(p))
    } else {
        None
    };

    let mut found: Vec<LeftoverCandidate> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // 1. The recorded installation folder itself, if the uninstaller left it behind.
    if let Some(base) = &install_base {
        let pb = base.to_string_lossy().replace('/', "\\");
        let lower = pb.trim_end_matches('\\').to_lowercase();
        let is_roaming = paths::roaming_appdata().map(|p| p.to_string_lossy().to_lowercase() == lower).unwrap_or(false);
        let is_local = paths::local_appdata().map(|p| p.to_string_lossy().to_lowercase() == lower).unwrap_or(false);
        let is_pd = std::env::var("ProgramData").map(|p| p.to_lowercase() == lower).unwrap_or(false);
        if !is_roaming && !is_local && !is_pd && seen.insert(lower.clone()) {
            let (size, files) = clean::dir_stats(base);
            found.push(LeftoverCandidate {
                path: base.to_string_lossy().to_string(),
                size_bytes: size,
                files,
                reason: "uninstall.leftoverReason.install".to_string(),
            });
        }
    }

    // 2. Top-level folders/files in AppData and ProgramData whose name matches the app.
    let bases: Vec<PathBuf> = {
        let mut v = Vec::new();
        if let Some(p) = paths::roaming_appdata() {
            v.push(p);
        }
        if let Some(p) = paths::local_appdata() {
            v.push(p);
        }
        if let Some(pd) = std::env::var_os("ProgramData") {
            v.push(PathBuf::from(pd));
        }
        v
    };
    for base in bases {
        let Ok(rd) = fs::read_dir(&base) else { continue };
        for e in rd.flatten() {
            let Ok(meta) = fs::symlink_metadata(e.path()) else { continue };
            if crate::util::is_reparse_point(&meta) {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_string();
            let lower_name = name.to_lowercase();
            // Never offer Windows, shared OS folders, our own data, or package caches.
            if matches!(
                lower_name.as_str(),
                "microsoft" | "windows" | "packages" | "temp" | "tmp" | "programs" | "swiftclean" | "common files" | "package cache" | "system32" | "system volume information"
            ) {
                continue;
            }
            let norm = norm_name(&name);
            if norm.len() < 3 {
                continue;
            }
            if !matches_app(&norm, &app_tokens, &publisher_tokens) {
                continue;
            }
            let path = e.path();
            let key = path.to_string_lossy().replace('/', "\\").to_lowercase();
            if !seen.insert(key) {
                continue;
            }
            let (size, files) = clean::dir_stats(&path);
            found.push(LeftoverCandidate {
                path: path.to_string_lossy().to_string(),
                size_bytes: size,
                files,
                reason: "uninstall.leftoverReason.data".to_string(),
            });
        }
    }

    found.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes).then(a.path.cmp(&b.path)));
    found.truncate(60);
    log.info("log.uninstall.leftovers", format!("Found {} leftover candidate(s) for {}", found.len(), app.name));
    Ok(LeftoverList { candidates: found })
}

pub fn delete_leftovers(app_id: &str, paths_in: &[String], log: &mut Logger) -> AppResult<LeftoverDeleteResult> {
    if paths_in.is_empty() {
        return Err(AppError::code("err.invalid_request"));
    }
    let app = find_app(app_id)?;
    // Recompute candidates and accept only paths that are present in the fresh list.
    let allowed: HashSet<String> = leftovers(app_id, log)?
        .candidates
        .into_iter()
        .map(|c| c.path.replace('/', "\\").trim_end_matches('\\').to_lowercase())
        .collect();
    let mut result = LeftoverDeleteResult { freed_bytes: 0, deleted_files: 0, errors: Vec::new() };
    let mut seen: HashSet<String> = HashSet::new();
    for raw in paths_in {
        let Some(norm) = paths::normalize_path(raw) else {
            result.errors.push(format!("{}: invalid path", raw));
            continue;
        };
        let norm_str = norm.to_string_lossy().to_string();
        let lower = norm_str.replace('/', "\\").trim_end_matches('\\').to_lowercase();
        if !seen.insert(lower.clone()) {
            continue;
        }
        if is_protected_base(&norm) || !allowed.contains(&lower) {
            log.warn("log.uninstall.leftover_rejected", format!("Refused leftover path: {}", norm_str));
            result.errors.push(format!("{}: not a validated leftover for {}", norm_str, app.name));
            continue;
        }
        log.info("log.uninstall.leftover_delete", format!("Deleting leftover: {}", norm_str));
        let (bytes, files, err) = clean::remove_path(&norm);
        result.freed_bytes += bytes;
        result.deleted_files += files;
        if let Some(e) = err {
            result.errors.push(e);
        }
    }
    log.success(
        "log.uninstall.leftovers_deleted",
        format!("Deleted {} leftover files, freed {} bytes", result.deleted_files, result.freed_bytes),
    );
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quoted_and_unquoted_commands() {
        let (exe, args) = split_command("\"C:\\Program Files\\App\\uninstall.exe\" /S /quiet");
        assert_eq!(exe, "C:\\Program Files\\App\\uninstall.exe");
        assert_eq!(args, "/S /quiet");
        let (exe, args) = split_command("MsiExec.exe /X{1234}");
        assert_eq!(exe, "MsiExec.exe");
        assert_eq!(args, "/X{1234}");
        assert_eq!(split_command("tool.exe"), ("tool.exe".to_string(), String::new()));
    }

    #[test]
    fn formats_install_dates() {
        assert_eq!(format_install_date("20250131"), "2025-01-31");
        assert_eq!(format_install_date("2025-01-31"), "2025-01-31");
        assert_eq!(format_install_date(""), "");
    }
}
