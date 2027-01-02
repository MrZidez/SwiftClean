//! SwiftClean privileged helper.
//!
//! The helper is started elevated by the main app and communicates exclusively
//! through files in a per-session IPC folder. Every operation is whitelisted
//! and every action is appended to the session event stream as it happens.

#![windows_subsystem = "windows"]

use serde::Deserialize;
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;
use swiftclean_core::error::{AppError, AppResult};
use swiftclean_core::paths;
use swiftclean_core::types::LogEvent;
use swiftclean_core::util::Logger;
use swiftclean_core::win;
use swiftclean_core::{clean, debloat, disk, license, power, presets, restore, startup, uninstall, updater};

struct Session {
    dir: PathBuf,
    log_file: PathBuf,
    token: String,
}

impl Session {
    fn append(events: &Path, line: &str) {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(events) {
            let _ = f.write_all(line.as_bytes());
            let _ = f.write_all(b"\n");
            let _ = f.flush();
        }
    }
}

fn parent_alive(handle: &Option<win::OwnedHandle>) -> bool {
    match handle {
        Some(h) => h.is_alive(),
        None => false,
    }
}

fn parse_args() -> Option<(PathBuf, u32, String)> {
    let args: Vec<String> = std::env::args().collect();
    let mut session: Option<String> = None;
    let mut parent: Option<u32> = None;
    let mut token: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--session" => {
                session = args.get(i + 1).cloned();
                i += 2;
            }
            "--parent" => {
                parent = args.get(i + 1).and_then(|p| p.parse::<u32>().ok());
                i += 2;
            }
            "--token" => {
                token = args.get(i + 1).cloned();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let raw = session?;
    let token = token.filter(|t| t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit()))?;
    let dir = paths::normalize_path(&raw)?;
    let ipc = paths::ipc_dir().to_string_lossy().to_string();
    let dir_s = dir.to_string_lossy().to_string();
    // The session directory must be a strict subfolder of the IPC root.
    if !paths::path_is_under(&dir_s, &ipc) || dir_s.to_lowercase() == ipc.to_lowercase() || !dir.is_dir() {
        return None;
    }
    Some((dir, parent.unwrap_or(0), token))
}

fn main() {
    let Some((dir, parent_pid, token)) = parse_args() else {
        std::process::exit(2);
    };
    if !win::is_process_elevated() {
        let _ = fs::write(dir.join("helper.error"), "not elevated");
        std::process::exit(3);
    }

    let log_file = dir.join("helper-events.log");
    let session = Session { dir: dir.clone(), log_file, token };

    let ready = json!({
        "pid": std::process::id(),
        "version": env!("CARGO_PKG_VERSION"),
        "elevated": true
    });
    let _ = fs::write(dir.join("helper.ready"), ready.to_string());

    let parent = if parent_pid != 0 {
        win::open_process(parent_pid, win::SYNCHRONIZE | win::PROCESS_QUERY_LIMITED_INFORMATION)
    } else {
        None
    };

    loop {
        if dir.join("shutdown.flag").exists() {
            break;
        }
        if !parent_alive(&parent) {
            break;
        }

        let mut requests: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.ends_with(".req.json") && !name.starts_with('.') {
                    requests.push(e.path());
                }
            }
        }
        requests.sort();

        for req_path in requests {
            process_request(&session, &req_path);
        }
        thread::sleep(Duration::from_millis(25));
    }
    let _ = fs::write(dir.join("helper.stopped"), "");
}

#[derive(Deserialize)]
struct Req {
    op: String,
    #[serde(default)]
    params: Option<Value>,
    #[serde(default)]
    token: String,
}

fn write_done_line(events: &Path, id: &str, result: AppResult<Value>) {
    let line = match result {
        Ok(value) => json!({ "type": "done", "id": id, "ok": true, "data": value }),
        Err(e) => json!({ "type": "done", "id": id, "ok": false, "error": e }),
    };
    Session::append(events, &line.to_string());
}

fn process_request(session: &Session, req_path: &Path) {
    let file_name = req_path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let id = file_name.trim_end_matches(".req.json").to_string();
    let events_path = session.dir.join(format!("{}.events.ndjson", id));

    let text = match fs::read_to_string(req_path) {
        Ok(t) => t,
        Err(_) => {
            // Never retry a request file forever; drop it if it cannot be read.
            let _ = fs::remove_file(req_path);
            return;
        }
    };

    let req: Result<Req, _> = serde_json::from_str(&text);
    let (op, params) = match req {
        Ok(r) => {
            if r.token != session.token {
                let err = AppError::new("err.invalid_request", "Unauthorized helper request");
                write_done_line(&events_path, &id, Err(err));
                let _ = fs::remove_file(req_path);
                return;
            }
            (r.op, r.params.unwrap_or(Value::Null))
        }
        Err(e) => {
            let err = AppError::new("err.parse", format!("Malformed helper request: {}", e));
            write_done_line(&events_path, &id, Err(err));
            let _ = fs::remove_file(req_path);
            return;
        }
    };

    let result = {
        let events_for_sink = events_path.clone();
        let log_path = session.log_file.clone();
        let mut sink = move |ev: LogEvent| {
            let text = ev.line();
            let line = json!({ "type": "log", "event": ev }).to_string();
            Session::append(&events_for_sink, &line);
            Session::append(&log_path, &text);
        };
        let mut log = Logger::new("helper", &mut sink);
        if !authorized(&op) {
            Err(AppError::new("err.invalid_request", format!("Operation '{}' is not permitted", op)))
        } else {
            dispatch(&op, &params, &mut log)
        }
    };
    write_done_line(&events_path, &id, result);

    let _ = fs::remove_file(req_path);
}

// ------------------------------------------------------------------ whitelist

fn authorized(op: &str) -> bool {
    matches!(
        op,
        "clean.scan"
            | "clean.delete"
            | "disk.delete_safe"
            | "restore.list"
            | "restore.enable"
            | "restore.create"
            | "restore.delete_all"
            | "restore.restore"
            | "restore.open_ui"
            | "presets.apply"
            | "presets.backups"
            | "presets.revert"
            | "power.set_scheme"
            | "power.set_core_parking"
            | "power.reset_core_parking"
            | "debloat.list_apps"
            | "debloat.remove_apps"
            | "debloat.telemetry_status"
            | "debloat.telemetry_apply"
            | "uninstall.run"
            | "uninstall.leftovers"
            | "uninstall.delete_leftovers"
            | "startup.toggle"
            | "startup.delay"
            | "startup.undelay"
            | "license.status"
            | "license.install_key"
            | "license.activate"
            | "license.hwid"
            | "license.detail"
            | "license.open_slui"
            | "updater.apply"
    )
}

fn bad_params(e: serde_json::Error) -> AppError {
    AppError::new("err.invalid_request", format!("Invalid parameters: {}", e))
}

fn to_value<T: serde::Serialize>(v: T) -> AppResult<Value> {
    Ok(serde_json::to_value(v)?)
}

fn dispatch(op: &str, params: &Value, log: &mut Logger) -> AppResult<Value> {
    match op {
        // ---------------------------------------------------------- cleaner
        "clean.scan" => to_value(clean::scan(true)),
        "clean.delete" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                categories: Vec<String>,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(clean::delete(&p.categories, log)?)
        }

        // ---------------------------------------------------------- disk analyzer
        "disk.delete_safe" => {
            #[derive(Deserialize)]
            struct P {
                paths: Vec<String>,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(disk::delete_safe(&p.paths, log)?)
        }

        // ---------------------------------------------------------- restore points
        "restore.list" => to_value(restore::list(log)?),
        "restore.enable" => to_value(restore::enable(log)?),
        "restore.create" => {
            #[derive(Deserialize)]
            struct P {
                description: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(restore::create(&p.description, log)?)
        }
        "restore.delete_all" => to_value(restore::delete_all(log)?),
        "restore.restore" => {
            #[derive(Deserialize)]
            struct P {
                sequence: u32,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(restore::restore(p.sequence, log)?)
        }
        "restore.open_ui" => {
            restore::open_ui(log)?;
            Ok(json!({}))
        }

        // ---------------------------------------------------------- presets
        "presets.apply" => {
            #[derive(Deserialize)]
            struct P {
                preset: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(presets::apply(&p.preset, log)?)
        }
        "presets.backups" => to_value(presets::backups()?),
        "presets.revert" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                backup_id: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(presets::revert(&p.backup_id, log)?)
        }

        // ---------------------------------------------------------- power plans
        "power.set_scheme" => {
            #[derive(Deserialize)]
            struct P {
                guid: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(power::set_scheme(&p.guid, log)?)
        }
        "power.set_core_parking" => {
            #[derive(Deserialize)]
            struct P {
                #[serde(default)]
                ac: Option<u32>,
                #[serde(default)]
                dc: Option<u32>,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(power::set_core_parking(p.ac, p.dc, log)?)
        }
        "power.reset_core_parking" => to_value(power::reset_core_parking(log)?),

        // ---------------------------------------------------------- debloater
        "debloat.list_apps" => to_value(debloat::list_apps(log)?),
        "debloat.remove_apps" => {
            #[derive(Deserialize)]
            struct P {
                names: Vec<String>,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(debloat::remove_apps(&p.names, log)?)
        }
        "debloat.telemetry_status" => to_value(debloat::telemetry_status()),
        "debloat.telemetry_apply" => {
            #[derive(Deserialize)]
            struct P {
                disable: bool,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(debloat::telemetry_apply(p.disable, log)?)
        }

        // ---------------------------------------------------------- uninstaller
        "uninstall.run" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                app_id: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(uninstall::run_uninstaller(&p.app_id, log)?)
        }
        "uninstall.leftovers" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                app_id: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(uninstall::leftovers(&p.app_id, log)?)
        }
        "uninstall.delete_leftovers" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                app_id: String,
                paths: Vec<String>,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(uninstall::delete_leftovers(&p.app_id, &p.paths, log)?)
        }

        // ---------------------------------------------------------- startup manager
        "startup.toggle" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                item_id: String,
                enabled: bool,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(startup::toggle(&p.item_id, p.enabled, log)?)
        }
        "startup.delay" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                item_id: String,
                seconds: u32,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(startup::delay(&p.item_id, p.seconds, log)?)
        }
        "startup.undelay" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                item_id: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(startup::undelay(&p.item_id, log)?)
        }

        // ---------------------------------------------------------- license
        "license.status" => to_value(license::status(log)?),
        "license.install_key" => {
            #[derive(Deserialize)]
            struct P {
                key: String,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(license::install_key(&p.key, log)?)
        }
        "license.activate" => to_value(license::activate(log)?),
        "license.hwid" => to_value(license::hwid_activate(log)?),
        "license.detail" => to_value(license::detail(log)?),
        "license.open_slui" => {
            license::open_slui(log)?;
            Ok(json!({}))
        }

        // ---------------------------------------------------------- updater
        "updater.apply" => {
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            struct P {
                zip_path: String,
                #[serde(default)]
                sha256: Option<String>,
            }
            let p: P = serde_json::from_value(params.clone()).map_err(bad_params)?;
            to_value(updater::apply_verified(&p.zip_path, p.sha256.as_deref(), log)?)
        }

        other => Err(AppError::new("err.invalid_request", format!("Unknown operation: {}", other))),
    }
}
