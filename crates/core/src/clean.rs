//! Smart Cleaner: a fixed allowlist of well-known temporary and cache locations.
//!
//! Nothing outside these locations can ever be scanned or deleted. The list is
//! intentionally small so that it can be audited line by line.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::types::{CleanCategory, CleanCategoryResult, CleanItem, CleanResult, CleanScan};
use crate::util::Logger;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub struct CategoryDef {
    pub id: &'static str,
    pub name_key: &'static str,
    pub desc_key: &'static str,
    pub risk: &'static str,
    pub needs_admin: bool,
}

pub const CATEGORIES: &[CategoryDef] = &[
    CategoryDef { id: "user_temp", name_key: "cleaner.cat.user_temp.name", desc_key: "cleaner.cat.user_temp.desc", risk: "safe", needs_admin: false },
    CategoryDef { id: "windows_temp", name_key: "cleaner.cat.windows_temp.name", desc_key: "cleaner.cat.windows_temp.desc", risk: "low", needs_admin: true },
    CategoryDef { id: "thumbnails", name_key: "cleaner.cat.thumbnails.name", desc_key: "cleaner.cat.thumbnails.desc", risk: "safe", needs_admin: false },
    CategoryDef { id: "browser_cache", name_key: "cleaner.cat.browser_cache.name", desc_key: "cleaner.cat.browser_cache.desc", risk: "low", needs_admin: false },
    CategoryDef { id: "windows_update", name_key: "cleaner.cat.windows_update.name", desc_key: "cleaner.cat.windows_update.desc", risk: "medium", needs_admin: true },
    CategoryDef { id: "delivery_optimization", name_key: "cleaner.cat.delivery_optimization.name", desc_key: "cleaner.cat.delivery_optimization.desc", risk: "low", needs_admin: true },
    CategoryDef { id: "error_reports", name_key: "cleaner.cat.error_reports.name", desc_key: "cleaner.cat.error_reports.desc", risk: "low", needs_admin: true },
    CategoryDef { id: "old_install", name_key: "cleaner.cat.old_install.name", desc_key: "cleaner.cat.old_install.desc", risk: "medium", needs_admin: true },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RootKind {
    /// Every file and subfolder inside the root; the root itself is kept.
    Contents,
    /// The root folder itself is deleted (Windows.old).
    WholeTree,
    /// Only files whose name matches the thumbnail/icon cache pattern.
    ThumbCache,
}

#[derive(Clone)]
pub struct RootSpec {
    pub path: PathBuf,
    pub kind: RootKind,
}

/// Cache folder names used by Chromium-based browsers.
const CHROMIUM_CACHES: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "ShaderCache",
    "GrShaderCache",
    "GraphiteDawnCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
];

fn chromium_profile_dirs(user_data: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(user_data) else { return out };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let is_profile = name == "Default" || name == "Guest Profile" || name.starts_with("Profile ");
        if is_profile && entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            out.push(entry.path());
        }
    }
    out
}

fn chromium_roots(base: &Path) -> Vec<RootSpec> {
    let mut out = Vec::new();
    for profile in chromium_profile_dirs(base) {
        for cache in CHROMIUM_CACHES {
            let p = profile.join(cache);
            if p.is_dir() {
                out.push(RootSpec { path: p, kind: RootKind::Contents });
            }
        }
    }
    out
}

fn browser_cache_roots() -> Vec<RootSpec> {
    let mut out = Vec::new();
    if let Some(local) = paths::local_appdata() {
        out.extend(chromium_roots(&local.join(r"Google\Chrome\User Data")));
        out.extend(chromium_roots(&local.join(r"Microsoft\Edge\User Data")));
        out.extend(chromium_roots(&local.join(r"BraveSoftware\Brave-Browser\User Data")));
        out.extend(chromium_roots(&local.join(r"Vivaldi\User Data")));
        // Chromium-based Opera (newer versions keep caches under LocalAppData).
        let opera_local = local.join(r"Opera Software\Opera Stable");
        for cache in CHROMIUM_CACHES {
            let p = opera_local.join(cache);
            if p.is_dir() {
                out.push(RootSpec { path: p, kind: RootKind::Contents });
            }
        }
        // Firefox: cache2 lives in each profile under LocalAppData\Mozilla\Firefox\Profiles.
        let ff = local.join(r"Mozilla\Firefox\Profiles");
        if let Ok(rd) = fs::read_dir(&ff) {
            for entry in rd.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    let p = entry.path().join("cache2");
                    if p.is_dir() {
                        out.push(RootSpec { path: p, kind: RootKind::Contents });
                    }
                }
            }
        }
        // Chromium "User Data" for Chrome Beta / Dev / Canary, Edge Beta / Dev, Brave Beta / Nightly.
        out.extend(chromium_roots(&local.join(r"Google\Chrome Beta\User Data")));
        out.extend(chromium_roots(&local.join(r"Google\Chrome Dev\User Data")));
        out.extend(chromium_roots(&local.join(r"Google\Chrome SxS\User Data")));
        out.extend(chromium_roots(&local.join(r"Microsoft\Edge Beta\User Data")));
        out.extend(chromium_roots(&local.join(r"Microsoft\Edge Dev\User Data")));
        out.extend(chromium_roots(&local.join(r"BraveSoftware\Brave-Browser-Beta\User Data")));
        out.extend(chromium_roots(&local.join(r"BraveSoftware\Brave-Browser-Nightly\User Data")));
    }
    if let Some(roaming) = paths::roaming_appdata() {
        // Older Opera versions store the cache in Roaming.
        let opera = roaming.join(r"Opera Software\Opera Stable");
        for cache in ["Cache", "Code Cache", "GPUCache"] {
            let p = opera.join(cache);
            if p.is_dir() {
                out.push(RootSpec { path: p, kind: RootKind::Contents });
            }
        }
    }
    out
}

fn category_roots(id: &str) -> Vec<RootSpec> {
    let sysroot = paths::system_root();
    match id {
        "user_temp" => {
            let mut roots = Vec::new();
            if let Some(t) = paths::local_temp_dir() {
                roots.push(RootSpec { path: t, kind: RootKind::Contents });
            }
            roots
        }
        "windows_temp" => vec![RootSpec { path: sysroot.join("Temp"), kind: RootKind::Contents }],
        "thumbnails" => {
            let mut roots = Vec::new();
            if let Some(local) = paths::local_appdata() {
                roots.push(RootSpec { path: local.join(r"Microsoft\Windows\Explorer"), kind: RootKind::ThumbCache });
            }
            roots
        }
        "browser_cache" => browser_cache_roots(),
        "windows_update" => {
            let mut roots = vec![RootSpec { path: sysroot.join(r"SoftwareDistribution\Download"), kind: RootKind::Contents }];
            let wu_logs = sysroot.join(r"Logs\WindowsUpdate");
            if wu_logs.is_dir() {
                roots.push(RootSpec { path: wu_logs, kind: RootKind::Contents });
            }
            roots
        }
        "delivery_optimization" => vec![RootSpec {
            path: sysroot.join(r"ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache"),
            kind: RootKind::Contents,
        }],
        "error_reports" => {
            let mut roots = Vec::new();
            if let Some(pd) = std::env::var_os("ProgramData") {
                let base = PathBuf::from(pd).join(r"Microsoft\Windows\WER");
                for sub in ["ReportArchive", "ReportQueue", "Temp"] {
                    let p = base.join(sub);
                    if p.is_dir() {
                        roots.push(RootSpec { path: p, kind: RootKind::Contents });
                    }
                }
            }
            roots
        }
        "old_install" => {
            let mut roots = Vec::new();
            let old = PathBuf::from(format!("{}\\Windows.old", paths::system_drive()));
            if old.is_dir() {
                roots.push(RootSpec { path: old, kind: RootKind::WholeTree });
            }
            roots
        }
        _ => Vec::new(),
    }
}

fn is_thumb_cache_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    (lower.starts_with("thumbcache_") && lower.ends_with(".db")) || (lower.starts_with("iconcache_") && lower.ends_with(".db"))
}

fn walk_measure(root: &Path, kind: RootKind) -> (u64, u64) {
    match kind {
        RootKind::ThumbCache => {
            let mut bytes = 0u64;
            let mut files = 0u64;
            if let Ok(rd) = fs::read_dir(root) {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if !is_thumb_cache_file(&name) {
                        continue;
                    }
                    if let Ok(meta) = e.metadata() {
                        if meta.is_file() {
                            bytes += meta.len();
                            files += 1;
                        }
                    }
                }
            }
            (bytes, files)
        }
        RootKind::WholeTree => walk_dir(root, false),
        RootKind::Contents => walk_dir(root, true),
    }
}

/// Returns (bytes, files). Never follows reparse points (symlinks/junctions).
fn walk_dir(dir: &Path, skip_root_meta: bool) -> (u64, u64) {
    let mut bytes = 0u64;
    let mut files = 0u64;
    let Ok(rd) = fs::read_dir(dir) else {
        return (0, 0);
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else { continue };
        if crate::util::is_reparse_point(&meta) {
            continue;
        }
        if meta.is_dir() {
            let (b, f) = walk_dir(&path, false);
            bytes += b;
            files += f;
        } else if meta.is_file() {
            bytes += meta.len();
            files += 1;
        }
    }
    let _ = skip_root_meta;
    (bytes, files)
}

fn measure_category(def: &CategoryDef) -> CleanCategory {
    let roots = category_roots(def.id);
    let mut items = Vec::new();
    let mut total_bytes = 0u64;
    let mut total_files = 0u64;
    let mut any_existing = false;
    for root in roots {
        if !root.path.exists() {
            continue;
        }
        any_existing = true;
        let (b, f) = walk_measure(&root.path, root.kind);
        total_bytes += b;
        total_files += f;
        if b > 0 || f > 0 {
            items.push(CleanItem { root: root.path.to_string_lossy().to_string(), size_bytes: b, files: f });
        }
    }
    items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    CleanCategory {
        id: def.id.to_string(),
        name_key: def.name_key.to_string(),
        desc_key: def.desc_key.to_string(),
        risk: def.risk.to_string(),
        needs_admin: def.needs_admin,
        available: any_existing,
        size_bytes: total_bytes,
        files: total_files,
        items,
    }
}

pub fn scan(is_admin: bool) -> CleanScan {
    let start = Instant::now();
    let categories: Vec<CleanCategory> = CATEGORIES.iter().map(measure_category).collect();
    let total_bytes = categories.iter().map(|c| c.size_bytes).sum();
    let total_files = categories.iter().map(|c| c.files).sum();
    CleanScan {
        categories,
        total_bytes,
        total_files,
        scanned_at: paths::now_ms(),
        duration_ms: start.elapsed().as_millis() as u64,
        is_admin,
    }
}

struct DeleteStats {
    freed_bytes: u64,
    deleted_files: u64,
    skipped_files: u64,
    errors: Vec<String>,
}

/// Deletes matching files in `dir` without following reparse points. Empty
/// subdirectories are removed afterwards.
fn delete_contents(dir: &Path, kind: RootKind, keep_root: bool, stats: &mut DeleteStats) -> bool {
    let mut all_removed = true;
    if matches!(kind, RootKind::ThumbCache) {
        let mut all_removed = true;
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if !is_thumb_cache_file(&name) {
                    continue;
                }
                let path = e.path();
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    all_removed = false;
                    continue;
                };
                if meta.is_file() {
                    let len = meta.len();
                    match fs::remove_file(&path) {
                        Ok(()) => {
                            stats.freed_bytes += len;
                            stats.deleted_files += 1;
                        }
                        Err(_) => {
                            stats.skipped_files += 1;
                            all_removed = false;
                        }
                    }
                }
            }
        }
        return all_removed;
    }

    let entries: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd.flatten().collect(),
        Err(_) => {
            stats.skipped_files += 1;
            return false;
        }
    };
    // First pass: delete files (including files inside subdirectories).
    for entry in &entries {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            all_removed = false;
            continue;
        };
        if crate::util::is_reparse_point(&meta) {
            // Never traverse or delete through a junction/symlink; the folder
            // cannot be considered empty, so keep it in place.
            all_removed = false;
            continue;
        }
        if meta.is_file() {
            let len = meta.len();
            match fs::remove_file(&path) {
                Ok(()) => {
                    stats.freed_bytes += len;
                    stats.deleted_files += 1;
                }
                Err(_) => {
                    stats.skipped_files += 1;
                    all_removed = false;
                }
            }
        } else if meta.is_dir() {
            let sub_ok = delete_contents(&path, RootKind::Contents, false, stats);
            if sub_ok {
                if let Err(e) = fs::remove_dir(&path) {
                    if path.exists() {
                        all_removed = false;
                        if stats.errors.len() < 30 {
                            stats.errors.push(format!("{}: {}", path.display(), e));
                        }
                    }
                }
            } else {
                all_removed = false;
            }
        }
    }
    if !keep_root && all_removed {
        if let Err(e) = fs::remove_dir(dir) {
            if dir.exists() {
                all_removed = false;
                if stats.errors.len() < 30 {
                    stats.errors.push(format!("{}: {}", dir.display(), e));
                }
            }
        }
    }
    all_removed
}

/// Deletes the selected categories. All paths come from the fixed allowlist.
pub fn delete(categories: &[String], log: &mut Logger) -> AppResult<CleanResult> {
    if categories.is_empty() {
        return Err(AppError::code("err.invalid_category"));
    }
    for id in categories {
        if !CATEGORIES.iter().any(|c| c.id == id) {
            return Err(AppError::new("err.invalid_category", format!("Unknown category: {}", id)));
        }
    }

    let mut result = CleanResult {
        freed_bytes: 0,
        deleted_files: 0,
        skipped_files: 0,
        per_category: Vec::new(),
        errors: Vec::new(),
    };

    for id in categories {
        let def = CATEGORIES.iter().find(|c| c.id == id).unwrap();
        let mut stats = DeleteStats { freed_bytes: 0, deleted_files: 0, skipped_files: 0, errors: Vec::new() };
        log.info("log.clean.start", format!("Cleaning category: {}", def.id));

        for root in category_roots(def.id) {
            if !root.path.exists() {
                continue;
            }
            let existed = root.path.exists();
            let (before_bytes, before_files) = walk_measure(&root.path, root.kind);
            let keep_root = !matches!(root.kind, RootKind::WholeTree);
            let _ = delete_contents(&root.path, root.kind, keep_root, &mut stats);
            let (after_bytes, after_files) = if existed && root.path.exists() { walk_measure(&root.path, root.kind) } else { (0, 0) };
            let freed = before_bytes.saturating_sub(after_bytes);
            let removed = before_files.saturating_sub(after_files);
            if freed > 0 || removed > 0 {
                log.success(
                    "log.clean.root",
                    format!("{}: removed {} files, freed {} bytes", root.path.display(), removed, freed),
                );
            }
            if after_files > 0 {
                log.warn(
                    "log.clean.skipped",
                    format!("{}: {} files could not be removed (in use or access denied)", root.path.display(), after_files),
                );
            }
        }

        if stats.skipped_files > 0 {
            log.warn("log.clean.skipped", format!("{}: {} files skipped", def.id, stats.skipped_files));
        }
        log.success(
            "log.clean.done",
            format!("{}: freed {} bytes, deleted {} files, skipped {}", def.id, stats.freed_bytes, stats.deleted_files, stats.skipped_files),
        );

        result.freed_bytes += stats.freed_bytes;
        result.deleted_files += stats.deleted_files;
        result.skipped_files += stats.skipped_files;
        result.errors.extend(stats.errors);
        result.per_category.push(CleanCategoryResult {
            id: def.id.to_string(),
            freed_bytes: stats.freed_bytes,
            deleted_files: stats.deleted_files,
            skipped_files: stats.skipped_files,
        });
    }

    Ok(result)
}

/// Safe roots used by the Disk Analyzer: strict sub-paths of these folders may
/// be classified as Safe and deleted through `disk.delete_safe`.
pub fn safe_disk_roots() -> Vec<RootSpec> {
    let mut roots = Vec::new();
    if let Some(t) = paths::local_temp_dir() {
        roots.push(RootSpec { path: t, kind: RootKind::Contents });
    }
    let sysroot = paths::system_root();
    roots.push(RootSpec { path: sysroot.join("Temp"), kind: RootKind::Contents });
    roots.extend(browser_cache_roots());
    roots.push(RootSpec {
        path: sysroot.join(r"ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache"),
        kind: RootKind::Contents,
    });
    roots.push(RootSpec { path: sysroot.join(r"SoftwareDistribution\Download"), kind: RootKind::Contents });
    if let Some(pd) = std::env::var_os("ProgramData") {
        let base = PathBuf::from(pd).join(r"Microsoft\Windows\WER");
        for sub in ["ReportArchive", "ReportQueue", "Temp"] {
            roots.push(RootSpec { path: base.join(sub), kind: RootKind::Contents });
        }
    }
    for r in &mut roots {
        r.kind = RootKind::Contents;
    }
    roots
}

/// True when `path` is strictly inside a known safe cache/temp root (and is not
/// the root folder itself).
pub fn is_safe_disk_path(normalized_path: &str) -> bool {
    let p = normalized_path.replace('/', "\\");
    let lower = p.trim_end_matches('\\').to_lowercase();
    for root in safe_disk_roots() {
        let r = root.path.to_string_lossy().replace('/', "\\");
        let rl = r.trim_end_matches('\\').to_lowercase();
        if rl.len() < 8 {
            continue;
        }
        if lower.starts_with(&format!("{}\\", rl)) {
            return true;
        }
    }
    false
}

/// Measures a folder without following links (used by the uninstaller leftovers scan).
pub fn dir_stats(path: &Path) -> (u64, u64) {
    let Ok(meta) = fs::symlink_metadata(path) else { return (0, 0) };
    if crate::util::is_reparse_point(&meta) {
        return (0, 0);
    }
    if meta.is_file() {
        return (meta.len(), 1);
    }
    if meta.is_dir() {
        return walk_dir(path, false);
    }
    (0, 0)
}

/// Recursively deletes a file or directory without following reparse points.
/// Returns (freed bytes, deleted files, first error).
pub fn remove_path(path: &Path) -> (u64, u64, Option<String>) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return (0, 0, None);
    };
    if crate::util::is_reparse_point(&meta) {
        return (0, 0, Some(format!("{}: reparse point skipped", path.display())));
    }
    if meta.is_file() {
        let len = meta.len();
        return match fs::remove_file(path) {
            Ok(()) => (len, 1, None),
            Err(e) => (0, 0, Some(format!("{}: {}", path.display(), e))),
        };
    }
    if meta.is_dir() {
        let mut bytes = 0u64;
        let mut files = 0u64;
        let mut first_err: Option<String> = None;
        let Ok(rd) = fs::read_dir(path) else {
            return (0, 0, Some(format!("{}: access denied", path.display())));
        };
        for e in rd.flatten() {
            let (b, f, err) = remove_path(&e.path());
            bytes += b;
            files += f;
            if first_err.is_none() {
                first_err = err;
            }
        }
        if first_err.is_none() {
            if let Err(e) = fs::remove_dir(path) {
                if path.exists() {
                    first_err = Some(format!("{}: {}", path.display(), e));
                }
            }
        }
        return (bytes, files, first_err);
    }
    (0, 0, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_disk_paths_are_strictly_inside_temp_roots() {
        if let Some(temp) = paths::local_temp_dir() {
            let inside = temp.join("swiftclean-unit-test").join("nested").to_string_lossy().to_string();
            assert!(is_safe_disk_path(&inside));
            let root = temp.to_string_lossy().to_string();
            assert!(!is_safe_disk_path(&root));
        }
        assert!(!is_safe_disk_path(r"C:\Windows\System32\drivers\etc\hosts"));
        assert!(!is_safe_disk_path(r"C:\Users\Default\Documents\file.txt"));
        assert!(!is_safe_disk_path(""));
    }

    #[test]
    fn categories_are_unique_and_known() {
        let mut ids: Vec<&str> = CATEGORIES.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), before);
        assert!(CATEGORIES.iter().all(|c| !c.id.is_empty() && c.name_key.starts_with("cleaner.cat.")));
    }
}
