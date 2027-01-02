//! Disk Analyzer: read-only folder scanner plus strictly validated deletion of
//! entries classified as Safe.

use crate::clean;
use crate::error::{AppError, AppResult};
use crate::paths;
use crate::types::{DiskClass, DiskDeleteResult, DiskEntry, DiskReport};
use crate::util::Logger;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub const OLD_SIZE_BYTES: u64 = 100 * 1024 * 1024;
pub const OLD_AGE_DAYS: i64 = 180;
const MAX_TOP_FOLDERS: usize = 150;
const MAX_TOP_FILES: usize = 150;
const MAX_OLD_LARGE: usize = 300;
const MAX_RECORDED_DIRS: usize = 80_000;
const MAX_VISITED: u64 = 4_000_000;

fn mtime_ms(meta: &fs::Metadata) -> Option<i64> {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
}

/// Classifies a path for display and for the deletion safety check.
pub fn classify(path: &str, is_dir: bool) -> (DiskClass, String) {
    let p = path.replace('/', "\\");
    let lower = p.trim_end_matches('\\').to_lowercase();
    let sysroot = paths::system_root().to_string_lossy().to_lowercase();
    let sysroot = sysroot.trim_end_matches('\\').to_string();
    let pf = paths::program_files().to_string_lossy().to_lowercase();
    let pf86 = paths::program_files_x86().to_string_lossy().to_lowercase();
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string()).to_lowercase();
    let windir = format!("{}\\windows", paths::system_drive().to_lowercase());
    let old = format!("{}\\windows.old", paths::system_drive().to_lowercase());

    // 1. Known safe temporary / cache locations win over the broad system rules.
    if clean::is_safe_disk_path(&p) && !is_protected_root(&lower) {
        let hint = if lower.contains("\\temp\\") || lower.ends_with("\\temp") || lower.contains("\\windows\\temp") {
            "disk.hint.temp"
        } else {
            "disk.hint.cache"
        };
        return (DiskClass::Safe, hint.to_string());
    }

    // 2. Windows.old and similar backups are review items.
    if lower == old || lower.starts_with(&format!("{}\\", old)) {
        return (DiskClass::Review, "disk.hint.backup".to_string());
    }

    // 3. Protected areas.
    let is_protected = is_protected_root(&lower);
    if is_protected {
        return (DiskClass::Protected, protected_hint(&lower, &sysroot, &windir, &pf, &pf86, &pd));
    }

    // 4. Regular files and folders: recommend based on extension / location.
    if is_dir {
        return (DiskClass::Review, "disk.hint.userdata".to_string());
    }
    let ext = lower.rsplit('.').next().unwrap_or("");
    let hint = match ext {
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "tiff" | "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" => "disk.hint.media",
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "cab" => "disk.hint.archive",
        "iso" | "img" | "vhd" | "vhdx" | "vmdk" | "wim" | "esd" => "disk.hint.iso",
        "msi" | "msp" | "msu" | "exe" | "dll" | "sys" => "disk.hint.other",
        _ => "disk.hint.other",
    };
    (DiskClass::Review, hint.to_string())
}

fn is_protected_root(lower: &str) -> bool {
    let sysroot = paths::system_root().to_string_lossy().to_lowercase();
    let sysroot = sysroot.trim_end_matches('\\');
    let pf = paths::program_files().to_string_lossy().to_lowercase();
    let pf = pf.trim_end_matches('\\');
    let pf86 = paths::program_files_x86().to_string_lossy().to_lowercase();
    let pf86 = pf86.trim_end_matches('\\');
    let pd = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".to_string()).to_lowercase();
    let pd = pd.trim_end_matches('\\');
    let drive = paths::system_drive().to_lowercase();
    let p = lower.trim_end_matches('\\');
    if p == sysroot || p.starts_with(&format!("{}\\", sysroot)) {
        return true;
    }
    if p == pf || p.starts_with(&format!("{}\\", pf)) || p == pf86 || p.starts_with(&format!("{}\\", pf86)) {
        return true;
    }
    if p == pd || p.starts_with(&format!("{}\\", pd)) {
        return true;
    }
    let top_special = [
        format!("{}\\$recycle.bin", drive),
        format!("{}\\system volume information", drive),
        format!("{}\\recovery", drive),
        format!("{}\\boot", drive),
        format!("{}\\perflogs", drive),
    ];
    for t in &top_special {
        if p == t || p.starts_with(&format!("{}\\", t)) {
            return true;
        }
    }
    // Protected files sitting directly in the drive root.
    if let Some(rest) = p.strip_prefix(&format!("{}\\", drive)) {
        if !rest.contains('\\') {
            let n = rest.to_lowercase();
            if n == "pagefile.sys" || n == "hiberfil.sys" || n == "swapfile.sys" || n == "bootmgr" || n == "bootnxt" || n == "bootstat.dat" {
                return true;
            }
        }
    }
    false
}

fn protected_hint(lower: &str, sysroot: &str, _windir: &str, pf: &str, pf86: &str, pd: &str) -> String {
    let p = lower.trim_end_matches('\\');
    if p.contains("package cache") || p.contains("\\installer") {
        return "disk.hint.installer".to_string();
    }
    if p == pf.trim_end_matches('\\') || p.starts_with(&format!("{}\\", pf.trim_end_matches('\\'))) || p == pf86.trim_end_matches('\\') || p.starts_with(&format!("{}\\", pf86.trim_end_matches('\\'))) {
        return "disk.hint.program".to_string();
    }
    if p == pd.trim_end_matches('\\') || p.starts_with(&format!("{}\\", pd.trim_end_matches('\\'))) {
        return "disk.hint.system".to_string();
    }
    if p == sysroot || p.starts_with(&format!("{}\\", sysroot)) {
        return "disk.hint.os".to_string();
    }
    "disk.hint.system".to_string()
}

struct WalkState<'a> {
    top_files: Vec<DiskEntry>,
    dirs: Vec<DiskEntry>,
    old_large: Vec<DiskEntry>,
    truncated: bool,
    visited: u64,
    dirs_capped: bool,
    on_progress: &'a mut dyn FnMut(u64, u64, &str),
    last_report: Instant,
    current: String,
}

impl<'a> WalkState<'a> {
    fn record_file(&mut self, path: &Path, meta: &fs::Metadata, modified: Option<i64>, total_files: &mut u64, total_bytes: &mut u64) {
        let size = meta.len();
        *total_files += 1;
        *total_bytes += size;
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let path_str = path.to_string_lossy().to_string();
        let (cls, hint) = classify(&path_str, false);
        let entry = DiskEntry {
            path: path_str.clone(),
            name,
            size_bytes: size,
            files: 1,
            modified,
            is_dir: false,
            cls,
            hint_key: hint,
        };
        self.top_files.push(entry.clone());
        if self.top_files.len() > MAX_TOP_FILES * 2 {
            self.top_files.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
            self.top_files.truncate(MAX_TOP_FILES);
        }
        if size >= OLD_SIZE_BYTES {
            if let Some(m) = modified {
                let age_ms = paths::now_ms() - m;
                if age_ms > OLD_AGE_DAYS * 24 * 3600 * 1000 {
                    self.old_large.push(entry);
                    if self.old_large.len() > MAX_OLD_LARGE * 2 {
                        self.old_large.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
                        self.old_large.truncate(MAX_OLD_LARGE);
                    }
                }
            }
        }
    }
}

/// Recursively walks `dir`, returning (bytes, files, latest_modified_ms).
fn walk(dir: &Path, st: &mut WalkState, total_files: &mut u64, total_bytes: &mut u64) -> (u64, u64, Option<i64>) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    let mut latest: Option<i64> = None;
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0, None);
    };
    for entry in rd.flatten() {
        if st.visited >= MAX_VISITED {
            st.truncated = true;
            break;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if crate::util::is_reparse_point(&meta) {
            continue;
        }
        st.visited += 1;
        let modified = mtime_ms(&meta);
        if meta.is_dir() {
            let (b, f, m) = walk(&path, st, total_files, total_bytes);
            bytes += b;
            files += f;
            if let Some(x) = m {
                latest = Some(latest.map_or(x, |cur| cur.max(x)));
            }
            let path_str = path.to_string_lossy().to_string();
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let (cls, hint) = classify(&path_str, true);
            let dir_entry = DiskEntry {
                path: path_str.clone(),
                name,
                size_bytes: b,
                files: f,
                modified: modified.or(latest),
                is_dir: true,
                cls,
                hint_key: hint,
            };
            if st.dirs.len() < MAX_RECORDED_DIRS {
                st.dirs.push(dir_entry);
            } else {
                st.dirs_capped = true;
                st.truncated = true;
            }
            st.current = path_str;
        } else if meta.is_file() {
            bytes += meta.len();
            files += 1;
            st.record_file(&path, &meta, modified, total_files, total_bytes);
            if let Some(x) = modified {
                latest = Some(latest.map_or(x, |cur| cur.max(x)));
            }
            if let Some(parent) = path.parent() {
                st.current = parent.to_string_lossy().to_string();
            }
        }
        if st.last_report.elapsed().as_millis() >= 120 {
            st.last_report = Instant::now();
            (st.on_progress)(*total_files, *total_bytes, &st.current);
        }
    }
    (bytes, files, latest)
}

/// Scans `root` and returns the largest folders/files plus old large files.
pub fn scan(root: &str, mut on_progress: impl FnMut(u64, u64, &str)) -> AppResult<DiskReport> {
    let normalized = paths::normalize_path(root).ok_or_else(|| AppError::code("err.invalid_path"))?;
    let root_str = normalized.to_string_lossy().to_string();
    let meta = fs::metadata(&normalized).map_err(|e| AppError::new("err.not_found", format!("{}: {}", root_str, e)))?;
    if !meta.is_dir() {
        return Err(AppError::new("err.invalid_path", format!("Not a folder: {}", root_str)));
    }
    let start = Instant::now();
    let mut total_files = 0u64;
    let mut total_bytes = 0u64;
    let mut st = WalkState {
        top_files: Vec::new(),
        dirs: Vec::new(),
        old_large: Vec::new(),
        truncated: false,
        visited: 0,
        dirs_capped: false,
        on_progress: &mut on_progress,
        last_report: Instant::now(),
        current: root_str.clone(),
    };
    let (bytes, files, _) = walk(&normalized, &mut st, &mut total_files, &mut total_bytes);
    (st.on_progress)(total_files, total_bytes.max(bytes), &root_str);

    // Direct children with no sub-folders still deserve to be listed as folders.
    if st.dirs.is_empty() {
        if let Ok(rd) = fs::read_dir(&normalized) {
            for e in rd.flatten() {
                let path = e.path();
                let Ok(m) = fs::symlink_metadata(&path) else { continue };
                if m.is_dir() && !crate::util::is_reparse_point(&m) {
                    let path_str = path.to_string_lossy().to_string();
                    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    let (cls, hint) = classify(&path_str, true);
                    st.dirs.push(DiskEntry {
                        path: path_str,
                        name,
                        size_bytes: 0,
                        files: 0,
                        modified: mtime_ms(&m),
                        is_dir: true,
                        cls,
                        hint_key: hint,
                    });
                }
            }
        }
    }

    st.dirs.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    st.dirs.truncate(MAX_TOP_FOLDERS);
    st.top_files.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    st.top_files.truncate(MAX_TOP_FILES);
    st.old_large.sort_by(|a, b| b.modified.cmp(&a.modified).then(b.size_bytes.cmp(&a.size_bytes)));
    st.old_large.truncate(MAX_OLD_LARGE);
    let _ = st.dirs_capped;

    Ok(DiskReport {
        root: root_str,
        total_bytes: total_bytes.max(bytes),
        total_files: total_files.max(files),
        duration_ms: start.elapsed().as_millis() as u64,
        top_folders: st.dirs,
        top_files: st.top_files,
        old_large: st.old_large,
        truncated: st.truncated,
    })
}

fn is_safe_root_itself(lower: &str) -> bool {
    let l = lower.trim_end_matches('\\');
    for root in clean::safe_disk_roots() {
        let r = root.path.to_string_lossy().replace('/', "\\").to_lowercase();
        if l == r.trim_end_matches('\\') {
            return true;
        }
    }
    false
}

/// Re-validates every path in the privileged helper and deletes only entries
/// classified as Safe. Anything else is reported in `failed`.
pub fn delete_safe(paths_in: &[String], log: &mut Logger) -> AppResult<DiskDeleteResult> {
    if paths_in.is_empty() {
        return Err(AppError::code("err.invalid_request"));
    }
    if paths_in.len() > 500 {
        return Err(AppError::new("err.invalid_request", "Too many paths in one request"));
    }
    let mut result = DiskDeleteResult { freed_bytes: 0, deleted_files: 0, removed: Vec::new(), failed: Vec::new() };
    let mut seen: HashSet<String> = HashSet::new();
    for raw in paths_in {
        let Some(norm) = paths::normalize_path(raw) else {
            result.failed.push(format!("{}: invalid path", raw));
            continue;
        };
        let norm_str = norm.to_string_lossy().to_string();
        let key = norm_str.to_lowercase();
        if !seen.insert(key.clone()) {
            continue;
        }
        let lower = key.trim_end_matches('\\');
        if is_protected_disk_path(lower) || is_safe_root_itself(lower) || !clean::is_safe_disk_path(&norm_str) {
            log.warn("log.disk.rejected", format!("Refused to delete non-safe path: {}", norm_str));
            result.failed.push(format!("{}: not classified as Safe", norm_str));
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&norm) else {
            // A previously deleted parent in the same request already removed it.
            let already_gone = result
                .removed
                .iter()
                .any(|r| key.starts_with(&format!("{}\\", r.to_lowercase().trim_end_matches('\\'))));
            if already_gone {
                continue;
            }
            result.failed.push(format!("{}: item no longer exists", norm_str));
            continue;
        };
        if crate::util::is_reparse_point(&meta) {
            log.warn("log.disk.rejected", format!("Refused to delete a reparse point: {}", norm_str));
            result.failed.push(format!("{}: symbolic links and junctions are not deleted", norm_str));
            continue;
        }
        // A path inside a parent that is also being deleted is still safe; deleting
        // an already removed child later is harmless and reported as skipped.
        log.info("log.disk.delete", format!("Deleting safe item: {}", norm_str));
        let (bytes, files, err) = clean::remove_path(&norm);
        if let Some(e) = err {
            result.failed.push(e);
            continue;
        }
        if !norm.exists() {
            result.freed_bytes += bytes;
            result.deleted_files += files;
            result.removed.push(norm_str.clone());
            log.success("log.disk.deleted", format!("{}: removed {} files, freed {} bytes", norm_str, files, bytes));
        } else {
            result.failed.push(format!("{}: could not be removed completely", norm_str));
        }
    }
    Ok(result)
}

fn is_protected_disk_path(lower: &str) -> bool {
    // `clean::is_safe_disk_path` already restricts to safe roots, but double-check
    // that the path is not the Windows folder or another obviously critical root.
    let sysroot = paths::system_root().to_string_lossy().to_lowercase();
    let s = sysroot.trim_end_matches('\\');
    let l = lower.trim_end_matches('\\');
    if l == s || l.len() <= 3 {
        return true;
    }
    if l.contains("\\windows\\installer") || l.contains("\\package cache") || l.contains("\\system32") || l.contains("\\syswow64") {
        return true;
    }
    false
}

/// Helper for tests and diagnostics: returns the classification of a path.
pub fn class_of(path: &str) -> (DiskClass, String) {
    let is_dir = Path::new(path).is_dir();
    classify(path, is_dir)
}

#[allow(dead_code)]
fn _unused(_p: PathBuf, _t: SystemTime) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_system_locations() {
        assert!(is_protected_disk_path(r"c:\windows"));
        assert!(is_protected_disk_path(r"c:\windows\installer\foo"));
        assert!(is_protected_disk_path(r"c:\windows\system32\config"));
        assert!(is_protected_disk_path(r"d:\programdata\package cache\x"));
        assert!(!is_protected_disk_path(r"c:\users\me\appdata\local\temp\foo"));
    }

    #[test]
    fn classifies_temp_as_safe_or_review() {
        let (class, reason) = classify(r"C:\Users\me\AppData\Local\Temp\x.tmp", false);
        assert!(matches!(class, DiskClass::Safe | DiskClass::Review), "unexpected class {:?} ({})", class, reason);
        let (class, _) = classify(r"C:\Windows\System32\ntoskrnl.exe", false);
        assert_eq!(class, DiskClass::Protected);
    }
}
