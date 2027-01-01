use crate::error::{AppError, AppResult};
use crate::types::LogEvent;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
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
    run_ps_env(log, script, &[])
}

pub fn run_ps_env(log: &mut Logger, script: &str, envs: &[(&str, &str)]) -> AppResult<CmdOutput> {
    let full = format!(
        "$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[System.Text.Encoding]::UTF8; $OutputEncoding=[System.Text.Encoding]::UTF8; {}",
        script
    );
    run_cmd_env(
        log,
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full],
        envs,
    )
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
    if let Some(parent) = path.parent() {
        crate::paths::ensure_dir(parent)?;
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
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
