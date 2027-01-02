//! Bridge between the non-elevated app and the elevated helper sidecar.
//!
//! The helper is launched with `ShellExecuteExW` + `runas` and communicates
//! through files in `%LOCALAPPDATA%\SwiftClean\ipc\session-*`. Each request has
//! a `.req.json` file; the helper appends newline-delimited JSON events to a
//! `.events.ndjson` file (log entries followed by a final `done` entry).

use crate::logging;
use crate::AppState;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use swiftclean_core::error::{AppError, AppResult};
use swiftclean_core::paths;
use swiftclean_core::types::{HelperStatus, LogEvent};
use swiftclean_core::updater;
use swiftclean_core::util;
use swiftclean_core::win;
use tauri::{AppHandle, Manager};

#[derive(Default)]
pub struct HelperManager {
    session: Option<Arc<Session>>,
    counter: u64,
    busy: bool,
}

struct Session {
    dir: PathBuf,
    pid: u32,
    token: String,
    child: win::OwnedHandle,
}

impl Session {
    fn alive(&self) -> bool {
        self.child.is_alive()
    }
}

fn cleanup_session(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

/// Locates the helper executable next to the app or in the development folders.
pub fn helper_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let names = [
        "swiftclean-helper.exe",
        "swiftclean-helper-x86_64-pc-windows-msvc.exe",
        "binaries/swiftclean-helper.exe",
        "binaries/swiftclean-helper-x86_64-pc-windows-msvc.exe",
    ];
    for n in names {
        let p = dir.join(n);
        if p.is_file() {
            return Some(p);
        }
    }
    // Development fallbacks: running from `target/debug` or `target/release`.
    if let Some(root) = dir.parent().and_then(|p| p.parent()) {
        for n in [
            "src-tauri/binaries/swiftclean-helper.exe",
            "src-tauri/binaries/swiftclean-helper-x86_64-pc-windows-msvc.exe",
            "target/release/swiftclean-helper.exe",
        ] {
            let p = root.join(n);
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Cleans stale update binaries and old IPC sessions left by previous runs.
pub fn prepare_startup(_app: &AppHandle) {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            updater::cleanup_old_binaries(dir);
        }
    }
    let ipc = paths::ipc_dir();
    if let Ok(rd) = fs::read_dir(&ipc) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !name.starts_with("session-") || !e.path().is_dir() {
                continue;
            }
            let stale = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .map(|age| age > Duration::from_secs(600))
                .unwrap_or(false);
            if stale {
                let _ = fs::remove_dir_all(e.path());
            }
        }
    }
}

pub fn status(app: &AppHandle) -> HelperStatus {
    let state = app.state::<AppState>();
    let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(s) = &mgr.session {
        if s.alive() {
            return HelperStatus { active: true, pid: Some(s.pid) };
        }
        if let Some(old) = mgr.session.take() {
            cleanup_session(&old.dir);
        }
    }
    HelperStatus { active: false, pid: None }
}

pub fn start(app: &AppHandle) -> AppResult<HelperStatus> {
    let state = app.state::<AppState>();
    let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());

    if let Some(s) = &mgr.session {
        if s.alive() {
            return Ok(HelperStatus { active: true, pid: Some(s.pid) });
        }
        if let Some(old) = mgr.session.take() {
            cleanup_session(&old.dir);
        }
    }

    let Some(helper) = helper_path() else {
        return Err(AppError::new("err.helper_not_found", "swiftclean-helper.exe was not found next to the application"));
    };
    let dir = paths::ipc_dir().join(format!("session-{}-{}", paths::timestamp_id(), std::process::id()));
    paths::ensure_dir(&dir)?;
    let helper_str = helper.to_string_lossy().to_string();
    let dir_str = dir.to_string_lossy().to_string();
    let token = util::random_hex(32);
    let args = format!("--session \"{}\" --parent {} --token \"{}\"", dir_str, std::process::id(), token);

    logging::log_cmd(
        app,
        format!("\"{}\" --session \"{}\" --parent {} --token ****", helper_str, dir_str, std::process::id()),
        Some("Request administrator privileges (UAC)".to_string()),
    );

    let child = match win::shell_execute_ex(Some("runas"), &helper_str, Some(&args), win::SW_HIDE) {
        Ok(h) => h,
        Err(win::LaunchError::Cancelled) => {
            cleanup_session(&dir);
            logging::simple(app, "app", "warn", "log.helper.cancelled", "Elevation was cancelled by the user", None);
            return Err(AppError::code("err.elevation_cancelled"));
        }
        Err(win::LaunchError::Failed(code)) => {
            cleanup_session(&dir);
            logging::simple(app, "app", "error", "log.helper.start_failed", "Could not start the elevated helper", Some(format!("ShellExecuteEx error {}", code)));
            return Err(AppError::new("err.helper_start_failed", format!("Could not start the helper (error {})", code)));
        }
    };

    let ready = dir.join("helper.ready");
    let started = Instant::now();
    let mut pid: Option<u32> = None;
    while started.elapsed() < Duration::from_secs(45) {
        if let Ok(text) = fs::read_to_string(&ready) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                pid = v.get("pid").and_then(|p| p.as_u64()).map(|p| p as u32);
                if pid.is_some() {
                    break;
                }
            }
        }
        if !child.is_alive() {
            break;
        }
        thread::sleep(Duration::from_millis(40));
    }

    let Some(pid) = pid else {
        let reason = if !child.is_alive() {
            "The helper exited before it became ready".to_string()
        } else {
            "Timed out waiting for the helper to start".to_string()
        };
        child.terminate();
        let _ = child.wait(1000);
        cleanup_session(&dir);
        logging::simple(app, "app", "error", "log.helper.start_failed", reason.clone(), None);
        return Err(AppError::new("err.helper_start_failed", reason));
    };

    mgr.session = Some(Arc::new(Session { dir, pid, token, child }));
    logging::simple(app, "app", "success", "log.helper.started", "Elevated helper session started", Some(format!("pid {}", pid)));
    Ok(HelperStatus { active: true, pid: Some(pid) })
}

pub fn stop(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
    mgr.busy = false;
    if let Some(s) = mgr.session.take() {
        let _ = fs::write(s.dir.join("shutdown.flag"), "1");
        let mut exited = false;
        for _ in 0..50 {
            if s.child.wait(40) {
                exited = true;
                break;
            }
        }
        if !exited {
            s.child.terminate();
            let _ = s.child.wait(500);
        }
        cleanup_session(&s.dir);
        logging::simple(app, "app", "info", "log.helper.stopped", "Elevated helper session closed", Some(format!("pid {}", s.pid)));
    }
}

/// Called when the main window closes: make sure the helper is not orphaned.
pub fn shutdown(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
    mgr.busy = false;
    if let Some(s) = mgr.session.take() {
        let _ = fs::write(s.dir.join("shutdown.flag"), "1");
        let mut exited = false;
        for _ in 0..25 {
            if s.child.wait(40) {
                exited = true;
                break;
            }
        }
        if !exited {
            s.child.terminate();
            let _ = s.child.wait(300);
        }
        cleanup_session(&s.dir);
    }
}

fn timeout_for(op: &str) -> Duration {
    match op {
        "uninstall.run" => Duration::from_secs(20 * 60),
        "restore.restore" => Duration::from_secs(5 * 60),
        "updater.apply" => Duration::from_secs(10 * 60),
        "clean.delete" | "disk.delete_safe" | "debloat.remove_apps" | "uninstall.delete_leftovers" | "restore.create"
        | "restore.delete_all" | "restore.enable" => Duration::from_secs(20 * 60),
        _ => Duration::from_secs(10 * 60),
    }
}

struct EventReader {
    offset: u64,
    pending: Vec<u8>,
}

impl EventReader {
    fn new() -> Self {
        Self { offset: 0, pending: Vec::new() }
    }

    /// Reads only the new bytes appended to the event file and processes
    /// complete lines. Returns the final result once a `done` event is seen.
    fn poll(&mut self, path: &Path, app: &AppHandle) -> Option<AppResult<serde_json::Value>> {
        if let Ok(mut f) = fs::File::open(path) {
            if f.seek(SeekFrom::Start(self.offset)).is_ok() {
                let mut fresh = Vec::new();
                if f.read_to_end(&mut fresh).is_ok() && !fresh.is_empty() {
                    self.offset += fresh.len() as u64;
                    self.pending.extend_from_slice(&fresh);
                }
            }
        }
        while let Some(pos) = self.pending.iter().position(|b| *b == b'\n') {
            let line_bytes: Vec<u8> = self.pending.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line_bytes);
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else { continue };
            match v.get("type").and_then(|t| t.as_str()) {
                Some("log") => {
                    if let Some(evv) = v.get("event") {
                        if let Ok(ev) = serde_json::from_value::<LogEvent>(evv.clone()) {
                            logging::emit(app, ev);
                        }
                    }
                }
                Some("done") => {
                    let ok = v.get("ok").and_then(|b| b.as_bool()).unwrap_or(false);
                    if ok {
                        return Some(Ok(v.get("data").cloned().unwrap_or(serde_json::Value::Null)));
                    }
                    let err = v
                        .get("error")
                        .cloned()
                        .and_then(|e| serde_json::from_value::<AppError>(e).ok())
                        .unwrap_or_else(|| AppError::code("err.failed"));
                    return Some(Err(err));
                }
                _ => {}
            }
        }
        None
    }
}

/// Sends a whitelisted operation to the helper and waits for its result.
/// The helper mutex is only held for short bookkeeping, never for the whole
/// operation, so status queries and stopping stay responsive.
pub fn priv_op(app: &AppHandle, op: &str, params: serde_json::Value) -> AppResult<serde_json::Value> {
    let state = app.state::<AppState>();
    let (session, seq) = {
        let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(s) = &mgr.session {
            if !s.child.is_alive() {
                if let Some(old) = mgr.session.take() {
                    cleanup_session(&old.dir);
                }
            }
        }
        let Some(s) = mgr.session.clone() else {
            return Err(AppError::code("err.no_helper"));
        };
        if mgr.busy {
            return Err(AppError::code("err.helper_busy"));
        }
        mgr.busy = true;
        mgr.counter += 1;
        let counter = mgr.counter;
        let seq = format!("{:08}-{:06}", counter, paths::now_ms().rem_euclid(1_000_000));
        (s, seq)
    };

    let result: AppResult<serde_json::Value> = (|| {
        let req_path = session.dir.join(format!("{}.req.json", seq));
        let events_path = session.dir.join(format!("{}.events.ndjson", seq));

        let _ = fs::remove_file(&events_path);
        let request = serde_json::json!({ "op": op, "params": params, "token": session.token });
        let tmp = req_path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec(&request)?)?;
        if let Err(e) = fs::rename(&tmp, &req_path) {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }

        let timeout = timeout_for(op);
        let started = Instant::now();
        let mut reader = EventReader::new();

        loop {
            if let Some(res) = reader.poll(&events_path, app) {
                let _ = fs::remove_file(&events_path);
                let _ = fs::remove_file(&req_path);
                return res;
            }

            if !session.child.is_alive() {
                // One last read in case the helper wrote its result just before exiting.
                if let Some(res) = reader.poll(&events_path, app) {
                    let _ = fs::remove_file(&events_path);
                    let _ = fs::remove_file(&req_path);
                    return res;
                }
                let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
                if let Some(old) = mgr.session.take() {
                    cleanup_session(&old.dir);
                }
                logging::simple(app, "app", "warn", "log.helper.exited", "The helper process exited unexpectedly", Some(op.to_string()));
                return Err(AppError::code("err.helper_exited"));
            }

            if started.elapsed() >= timeout {
                {
                    let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
                    if let Some(old) = mgr.session.take() {
                        old.child.terminate();
                        let _ = old.child.wait(1000);
                        cleanup_session(&old.dir);
                    }
                }
                logging::simple(app, "app", "error", "log.helper.timeout", "Operation timed out and the helper session was closed", Some(op.to_string()));
                return Err(AppError::code("err.helper_timeout"));
            }
            thread::sleep(Duration::from_millis(20));
        }
    })();

    {
        let mut mgr = state.helper.lock().unwrap_or_else(|p| p.into_inner());
        mgr.busy = false;
        if let Some(s) = &mgr.session {
            if !s.child.is_alive() {
                if let Some(old) = mgr.session.take() {
                    cleanup_session(&old.dir);
                }
            }
        }
    }
    result
}

#[allow(dead_code)]
fn _unused(_d: &PathBuf) {}
