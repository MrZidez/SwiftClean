//! Self-updater apply step (runs inside the elevated helper).
//!
//! The non-elevated app downloads the portable ZIP and verifies its SHA-256.
//! The helper then extracts only `swiftclean.exe` and `swiftclean-helper.exe`
//! from it, renames the running binaries to `*.old` and places the new ones.

use crate::error::{AppError, AppResult};
use crate::paths;
use crate::types::UpdaterApplyResult;
use crate::util::Logger;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

fn is_allowed_zip_path(path: &Path) -> bool {
    let raw = path.to_string_lossy().to_string();
    if !paths::path_is_under(&raw, &paths::updates_dir().to_string_lossy()) {
        return false;
    }
    let Some(norm) = paths::normalize_path(&raw) else { return false };
    let updates = paths::updates_dir().to_string_lossy().to_string();
    let norm_s = norm.to_string_lossy().to_string();
    // Must be a strict descendant of the updates directory.
    norm_s.to_lowercase() != updates.to_lowercase() && paths::path_is_under(&norm_s, &updates)
}

fn find_entry(archive: &mut zip::ZipArchive<fs::File>, wanted: &str) -> Option<usize> {
    for i in 0..archive.len() {
        let Ok(file) = archive.by_index(i) else { continue };
        if file.is_dir() {
            continue;
        }
        let Ok(raw_name) = file.name() else { continue };
        let name = raw_name.replace('\\', "/");
        if name.contains("..") || name.starts_with('/') {
            continue;
        }
        // Accept files at the archive root only; this prevents path tricks.
        if name.eq_ignore_ascii_case(wanted) {
            return Some(i);
        }
    }
    None
}

fn extract_limited(archive: &mut zip::ZipArchive<fs::File>, index: usize, dest: &Path) -> AppResult<()> {
    let file = archive.by_index(index).map_err(|e| AppError::new("err.updater_extract", e.to_string()))?;
    if file.size() > MAX_FILE_BYTES {
        return Err(AppError::new("err.updater_extract", "File in update archive is too large"));
    }
    let mut limited = file.take(MAX_FILE_BYTES + 1);
    let mut data = Vec::new();
    limited.read_to_end(&mut data).map_err(|e| AppError::new("err.updater_extract", e.to_string()))?;
    if data.len() as u64 > MAX_FILE_BYTES {
        return Err(AppError::new("err.updater_extract", "File in update archive is too large"));
    }
    fs::write(dest, &data)?;
    Ok(())
}

struct Swap {
    target: PathBuf,
    old: PathBuf,
    backed_up: bool,
    placed: bool,
}

fn swap_file(src: &Path, target: &Path, log: &mut Logger) -> AppResult<Swap> {
    let old = target.with_file_name(format!(
        "{}.old",
        target.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "swiftclean".to_string())
    ));
    if old.exists() {
        let _ = fs::remove_file(&old);
    }
    let mut swap = Swap { target: target.to_path_buf(), old: old.clone(), backed_up: false, placed: false };
    if target.exists() {
        log.info("log.updater.rename", format!("Renaming {} to {}", target.display(), old.display()));
        fs::rename(target, &old).map_err(|e| AppError::new("err.updater_apply", format!("Could not rename {}: {}", target.display(), e)))?;
        swap.backed_up = true;
    }
    match fs::copy(src, target) {
        Ok(_) => {
            swap.placed = true;
            Ok(swap)
        }
        Err(e) => {
            if swap.backed_up {
                let _ = fs::rename(&old, target);
            }
            Err(AppError::new("err.updater_apply", format!("Could not copy new {}: {}", target.display(), e)))
        }
    }
}

fn rollback(swaps: &[Swap], log: &mut Logger) {
    for s in swaps.iter().rev() {
        if s.placed {
            let _ = fs::remove_file(&s.target);
        }
        if s.backed_up && s.old.exists() {
            if fs::rename(&s.old, &s.target).is_ok() {
                log.warn("log.updater.rollback", format!("Restored {}", s.target.display()));
            }
        }
    }
}

/// Applies a downloaded update ZIP. `target_dir` defaults to the directory of
/// the currently running executable.
pub fn apply(zip_path: &str, log: &mut Logger) -> AppResult<UpdaterApplyResult> {
    apply_to(zip_path, None, log)
}

/// Applies a downloaded update ZIP after re-verifying its SHA-256 inside the
/// elevated helper, so the archive cannot be swapped between the app's check
/// and extraction.
pub fn apply_verified(zip_path: &str, expected_sha256: Option<&str>, log: &mut Logger) -> AppResult<UpdaterApplyResult> {
    if let Some(expected) = expected_sha256.map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()) {
        let norm = paths::normalize_path(zip_path.trim().trim_matches('"'))
            .ok_or_else(|| AppError::new("err.invalid_request", "Invalid update archive path"))?;
        if !norm.is_file() {
            return Err(AppError::new("err.updater_apply", "The downloaded update archive was not found"));
        }
        let actual = crate::util::sha256_file(&norm)?;
        if actual.to_lowercase() != expected {
            log.warn("log.updater.hash_mismatch", format!("Update archive hash mismatch: expected {}, got {}", expected, actual));
            return Err(AppError::new("err.updater_verify", "The update archive failed its integrity check"));
        }
    }
    apply_to(zip_path, None, log)
}

pub fn apply_to(zip_path: &str, target_dir: Option<&Path>, log: &mut Logger) -> AppResult<UpdaterApplyResult> {
    let raw = zip_path.trim().trim_matches('"');
    let norm = paths::normalize_path(raw).ok_or_else(|| AppError::new("err.invalid_request", "Invalid update archive path"))?;
    if !is_allowed_zip_path(&norm) {
        return Err(AppError::new("err.invalid_request", "Update archives must be located in the SwiftClean updates folder"));
    }
    if !norm.is_file() {
        return Err(AppError::new("err.updater_apply", "The downloaded update archive was not found"));
    }

    let exe_dir = match target_dir {
        Some(d) => d.to_path_buf(),
        None => std::env::current_exe()
            .map_err(|e| AppError::new("err.updater_apply", e.to_string()))?
            .parent()
            .ok_or_else(|| AppError::new("err.updater_apply", "Could not determine the application folder"))?
            .to_path_buf(),
    };
    if !exe_dir.is_dir() {
        return Err(AppError::new("err.updater_apply", "The application folder does not exist"));
    }

    log.info("log.updater.apply", format!("Applying update from {} to {}", norm.display(), exe_dir.display()));

    let stage = paths::updates_dir().join(format!("staging-{}", paths::timestamp_id()));
    paths::ensure_dir(&stage)?;
    let result = (|| -> AppResult<UpdaterApplyResult> {
        let file = fs::File::open(&norm).map_err(|e| AppError::new("err.updater_extract", e.to_string()))?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| AppError::new("err.updater_extract", format!("Invalid update archive: {}", e)))?;

        let app_idx = find_entry(&mut archive, "swiftclean.exe")
            .ok_or_else(|| AppError::new("err.updater_extract", "swiftclean.exe is missing from the update archive"))?;
        let helper_idx = find_entry(&mut archive, "swiftclean-helper.exe")
            .ok_or_else(|| AppError::new("err.updater_extract", "swiftclean-helper.exe is missing from the update archive"))?;

        // Sanity check: the new files must be real Windows executables.
        let stage_app = stage.join("swiftclean.exe");
        let stage_helper = stage.join("swiftclean-helper.exe");
        extract_limited(&mut archive, app_idx, &stage_app)?;
        extract_limited(&mut archive, helper_idx, &stage_helper)?;
        for (label, path) in [("swiftclean.exe", &stage_app), ("swiftclean-helper.exe", &stage_helper)] {
            let mut head = [0u8; 2];
            let mut f = fs::File::open(path)?;
            let n = f.read(&mut head).unwrap_or(0);
            if n < 2 || &head != b"MZ" {
                return Err(AppError::new("err.updater_extract", format!("{} in the update archive is not a valid executable", label)));
            }
        }
        drop(archive);

        // Replace the helper first, then the main executable. The helper is
        // running, but Windows allows renaming a running executable.
        let mut targets: Vec<(PathBuf, PathBuf)> = Vec::new();
        targets.push((stage_helper.clone(), exe_dir.join("swiftclean-helper.exe")));
        // Tauri's sidecar naming keeps the target triple in installed builds.
        if let Ok(rd) = fs::read_dir(&exe_dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let lower = name.to_lowercase();
                if lower.starts_with("swiftclean-helper-") && lower.ends_with(".exe") && lower != "swiftclean-helper.exe" {
                    targets.push((stage_helper.clone(), e.path()));
                }
            }
        }
        targets.push((stage_app, exe_dir.join("swiftclean.exe")));

        let mut swaps: Vec<Swap> = Vec::new();
        for (src, dst) in &targets {
            match swap_file(src, dst, log) {
                Ok(s) => swaps.push(s),
                Err(e) => {
                    rollback(&swaps, log);
                    return Err(e);
                }
            }
        }
        log.success("log.updater.applied", format!("Update files placed in {}", exe_dir.display()));
        Ok(UpdaterApplyResult { applied: true })
    })();

    let _ = fs::remove_dir_all(&stage);
    if result.is_ok() {
        // Remove the downloaded archive now that it has been applied.
        let _ = fs::remove_file(&norm);
    }
    result
}

/// Removes stale `*.old` binaries left behind by a previous self-update.
pub fn cleanup_old_binaries(dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let lower = name.to_lowercase();
        if lower.ends_with(".exe.old") || lower.ends_with(".dll.old") {
            let _ = fs::remove_file(e.path());
        }
    }
}

#[allow(dead_code)]
fn _unused(_e: io::Error) {}
