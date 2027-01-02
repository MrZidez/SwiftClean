//! Action logging: every visible action and OS command is appended to a daily
//! log file in `%APPDATA%\SwiftClean\logs` and pushed to the in-app console.

use chrono::Local;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use swiftclean_core::paths;
use swiftclean_core::types::LogEvent;
use tauri::{AppHandle, Emitter};

const LOG_RETENTION_DAYS: u64 = 30;

/// Deletes old daily action logs once per process start.
fn prune_old_logs(dir: &std::path::Path) {
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let max_age = Duration::from_secs(LOG_RETENTION_DAYS * 24 * 60 * 60);
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("actions-") || !name.ends_with(".log") {
            continue;
        }
        let old = e
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .map(|age| age > max_age)
            .unwrap_or(false);
        if old {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Appends an event to the daily action log file.
pub fn persist(ev: &LogEvent) {
    let dir = paths::log_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    prune_old_logs(&dir);
    let day = Local::now().format("%Y-%m-%d").to_string();
    let path = dir.join(format!("actions-{}.log", day));
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{}", ev.line());
    }
}

/// Persists an event and sends it to the frontend console.
pub fn emit(app: &AppHandle, ev: LogEvent) {
    persist(&ev);
    let _ = app.emit("sc://log", &ev);
}

pub fn make_event(source: &str, level: &str, code: &str, message: impl Into<String>, detail: Option<String>) -> LogEvent {
    LogEvent {
        ts: paths::now_ms(),
        source: source.to_string(),
        level: level.to_string(),
        code: code.to_string(),
        message: message.into(),
        detail: detail.filter(|d| !d.trim().is_empty()),
    }
}

pub fn simple(app: &AppHandle, source: &str, level: &str, code: &str, message: impl Into<String>, detail: Option<String>) {
    emit(app, make_event(source, level, code, message, detail));
}

/// Logs an operating-system command that the app is about to execute.
pub fn log_cmd(app: &AppHandle, message: impl Into<String>, detail: Option<String>) {
    simple(app, "app", "cmd", "log.cmd", message, detail);
}
