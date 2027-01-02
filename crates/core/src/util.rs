use crate::error::{AppError, AppResult};
use crate::types::LogEvent;
use sha2::{Digest, Sha256};
use std::ffi::c_void;
use std::fs::File;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub type Sink<'a> = &'a mut dyn FnMut(LogEvent);

/// Small logging helper that stamps events with the given source.
pub struct Logger<'a> {
    pub source: &'static str,
    sink: &'a mut dyn FnMut(LogEvent),
}

impl<'a> Logger<'a> {
    pub fn new(source: &'static str, sink: &'a mut dyn FnMut(LogEvent)) -> Self {
        Self { source, sink }
    }

    pub fn emit(&mut self, level: &str, code: &str, message: impl Into<String>, detail: Option<String>) {
        let ev = LogEvent {
            ts: crate::paths::now_ms(),
            source: self.source.to_string(),
            level: level.to_string(),
            code: code.to_string(),
            message: message.into(),
            detail: detail.filter(|d| !d.trim().is_empty()),
        };
        (self.sink)(ev);
    }

    pub fn info(&mut self, code: &str, message: impl Into<String>) {
        self.emit("info", code, message, None);
    }

    pub fn success(&mut self, code: &str, message: impl Into<String>) {
        self.emit("success", code, message, None);
    }

    pub fn warn(&mut self, code: &str, message: impl Into<String>) {
        self.emit("warn", code, message, None);
    }

    pub fn error(&mut self, code: &str, message: impl Into<String>, detail: Option<String>) {
        self.emit("error", code, message, detail);
    }

    /// Logs an operating-system command that is about to be executed.
    pub fn cmd(&mut self, message: impl Into<String>, detail: Option<String>) {
        self.emit("cmd", "log.cmd", message, detail);
    }
}

pub struct CmdOutput {
    pub ok: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOutput {
    /// Combined stdout + stderr, trimmed — useful for error details and UI output.
    pub fn combined(&self) -> String {
        let mut s = self.stdout.trim().to_string();
        let e = self.stderr.trim();
        if !e.is_empty() {
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str(e);
        }
        s
    }
}

pub fn quote_arg(arg: &str) -> String {
    if arg.is_empty() {
        return "\"\"".to_string();
    }
    if arg.chars().any(|c| c.is_whitespace() || c == '"') {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        arg.to_string()
    }
}

/// Builds a readable command line for the action console.
pub fn cmd_display(program: &str, args: &[&str]) -> String {
    let mut parts = vec![quote_arg(program)];
    parts.extend(args.iter().map(|a| quote_arg(a)));
    parts.join(" ")
}

fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// Runs a command without showing a console window and logs the command line first.
pub fn run_cmd(log: &mut Logger, program: &str, args: &[&str]) -> AppResult<CmdOutput> {
    run_cmd_env(log, program, args, &[])
}

pub fn run_cmd_env(log: &mut Logger, program: &str, args: &[&str], envs: &[(&str, &str)]) -> AppResult<CmdOutput> {
    log.cmd(cmd_display(program, args), None);
    let mut cmd = Command::new(program);
    cmd.args(args).creation_flags(CREATE_NO_WINDOW);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().map_err(|e| {
        let err = AppError::new("err.command_failed", format!("{}: {}", program, e));
        log.error("log.cmd.failed", format!("Failed to start {}", program), Some(e.to_string()));
        err
    })?;
    Ok(CmdOutput {
        ok: out.status.success(),
        code: out.status.code(),
        stdout: decode(&out.stdout),
        stderr: decode(&out.stderr),
    })
}

/// Runs Windows PowerShell with UTF-8 output and a hidden window.
pub fn run_ps(log: &mut Logger, script: &str) -> AppResult<CmdOutput> {
    run_ps_named(log, "powershell-script", script, &[])
}

pub fn run_ps_env(log: &mut Logger, script: &str, envs: &[(&str, &str)]) -> AppResult<CmdOutput> {
    run_ps_named(log, "powershell-script", script, envs)
}

/// Runs a PowerShell script stored in a temporary `.ps1` file. The script body
/// (which may contain secrets or long commands) is never written to the action
/// log; only the operation label is logged.
pub fn run_ps_named(log: &mut Logger, label: &str, script: &str, envs: &[(&str, &str)]) -> AppResult<CmdOutput> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = crate::paths::local_app_dir().join("run");
    crate::paths::ensure_dir(&dir)?;
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = dir.join(format!("sc-{}-{}-{}.ps1", std::process::id(), seq, nanos));
    let full = format!(
        "\u{FEFF}$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8; {}\r\n",
        script
    );
    std::fs::write(&path, full.as_bytes())?;
    let path_s = path.to_string_lossy().to_string();
    let safe_label: String = label.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')).collect();
    log.cmd(
        format!("powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File <{}>", safe_label),
        Some("PowerShell operation".to_string()),
    );
    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", &path_s])
        .creation_flags(CREATE_NO_WINDOW);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let result = cmd.output();
    let _ = std::fs::remove_file(&path);
    let out = result.map_err(|e| {
        let err = AppError::new("err.command_failed", format!("powershell.exe: {}", e));
        log.error("log.cmd.failed", "Failed to start powershell.exe", Some(e.to_string()));
        err
    })?;
    Ok(CmdOutput {
        ok: out.status.success(),
        code: out.status.code(),
        stdout: decode(&out.stdout),
        stderr: decode(&out.stderr),
    })
}

#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(hAlgorithm: *mut c_void, pbBuffer: *mut u8, cbBuffer: u32, dwFlags: u32) -> i32;
}

/// Returns a cryptographically random lowercase hex string (per-process session tokens etc.).
pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    let status = unsafe { BCryptGenRandom(std::ptr::null_mut(), buf.as_mut_ptr(), bytes as u32, 0x0000_0002) };
    if status != 0 {
        // Fallback: should practically never happen on Windows 10/11.
        let seed = format!("{}-{}-{:?}", std::process::id(), crate::paths::now_ms(), Instant::now());
        let mut hasher = Sha256::new();
        hasher.update(seed.as_bytes());
        let digest = hasher.finalize();
        for (i, b) in buf.iter_mut().enumerate() {
            *b = digest[i % digest.len()];
        }
    }
    hex::encode(buf)
}

/// Extracts the first JSON object/array from PowerShell output that may contain noise.
pub fn parse_ps_json(text: &str) -> Option<serde_json::Value> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(t) {
        return Some(v);
    }
    let start = t.find(['{', '['])?;
    let end = t.rfind(['}', ']'])?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<serde_json::Value>(&t[start..=end]).ok()
}

/// Reads the reparse point attribute without following links (works for symlinks and junctions).
pub fn is_reparse_point(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

/// Expands `%VAR%` references using the current process environment.
pub fn expand_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(rel_end) = chars[i + 1..].iter().position(|c| *c == '%') {
                let name: String = chars[i + 1..i + 1 + rel_end].iter().collect();
                if !name.is_empty() && !name.contains(' ') {
                    if let Ok(val) = std::env::var(&name) {
                        out.push_str(&val);
                        i = i + rel_end + 2;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn is_valid_guid(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 36 {
        return false;
    }
    for (i, c) in b.iter().enumerate() {
        match i {
            8 | 13 | 18 | 23 => {
                if *c != b'-' {
                    return false;
                }
            }
            _ => {
                if !c.is_ascii_hexdigit() {
                    return false;
                }
            }
        }
    }
    true
}

pub fn sha256_file(path: &Path) -> AppResult<String> {
    let mut f = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Writes a file atomically: write to a sibling temp file, then rename over the target.
pub fn atomic_write(path: &Path, data: &[u8]) -> AppResult<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    if let Some(parent) = path.parent() {
        crate::paths::ensure_dir(parent)?;
    }
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = path.with_extension(format!("tmp-{}-{}-{}", std::process::id(), seq, nanos));
    std::fs::write(&tmp, data)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}

/// Formats a millisecond timestamp as an ISO-8601 UTC string.
pub fn iso_from_ms(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_default()
}

/// Formats a Windows FILETIME (100 ns ticks since 1601) as Unix milliseconds.
pub fn unix_ms_from_filetime(ft: u64) -> Option<i64> {
    if ft == 0 {
        return None;
    }
    const EPOCH_DIFF_100NS: i64 = 116_444_736_000_000_000;
    let ticks = ft as i64 - EPOCH_DIFF_100NS;
    Some(ticks / 10_000)
}

/// A tiny rate limiter used for progress callbacks.
pub struct Throttle {
    last: Instant,
    every: Duration,
}

impl Throttle {
    pub fn new(every_ms: u64) -> Self {
        Self { last: Instant::now() - Duration::from_secs(5), every: Duration::from_millis(every_ms) }
    }

    pub fn ready(&mut self) -> bool {
        if self.last.elapsed() >= self.every {
            self.last = Instant::now();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_with_powershell_noise() {
        let v = parse_ps_json("WARNING: something\r\n{\"sku\":48,\"ids\":[\"a\"]}\r\n").unwrap();
        assert_eq!(v["sku"], 48);
        assert!(parse_ps_json("").is_none());
        assert!(parse_ps_json("no json here").is_none());
    }

    #[test]
    fn expands_known_and_unknown_env_vars() {
        let out = expand_env_vars("100% not a var");
        assert_eq!(out, "100% not a var");
        let path = expand_env_vars("%SystemRoot%\\Temp");
        assert!(!path.contains("%SystemRoot%"));
    }

    #[test]
    fn validates_guids() {
        assert!(is_valid_guid("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"));
        assert!(!is_valid_guid("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635"));
        assert!(!is_valid_guid("zzzzzzzz-e8bf-4a96-9a85-a6e23a8c635c"));
    }

    #[test]
    fn random_tokens_are_long_and_distinct() {
        let a = random_hex(32);
        let b = random_hex(32);
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn quotes_arguments() {
        assert_eq!(quote_arg("plain"), "plain");
        assert_eq!(quote_arg("with space"), "\"with space\"");
        assert_eq!(quote_arg(""), "\"\"");
    }

    #[test]
    fn powershell_runs_from_file_without_logging_script_body() {
        let mut events = Vec::new();
        let (out, logs) = {
            let mut sink = |ev: crate::types::LogEvent| events.push(ev);
            let mut log = Logger::new("test", &mut sink);
            let out = run_ps_named(&mut log, "unit-test", "Write-Output 'secret-body-marker'; exit 0", &[]).unwrap();
            (out, events)
        };
        assert!(out.ok);
        assert!(out.stdout.contains("secret-body-marker"));
        assert!(logs.iter().all(|e| !e.message.contains("secret-body-marker")));
        assert!(logs.iter().any(|e| e.message.contains("unit-test")));
    }
}
