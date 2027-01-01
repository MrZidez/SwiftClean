use crate::error::{AppError, AppResult};
use std::path::{Path, PathBuf};

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|p| !p.as_os_str().is_empty())
}

/// `%APPDATA%\SwiftClean` — user settings, backups and logs.
pub fn app_data_dir() -> PathBuf {
    env_path("APPDATA").unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Roaming")).join("SwiftClean")
}

/// `%LOCALAPPDATA%\SwiftClean` — IPC sessions and downloaded updates.
pub fn local_app_dir() -> PathBuf {
    env_path("LOCALAPPDATA").unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local")).join("SwiftClean")
}

pub fn log_dir() -> PathBuf {
    app_data_dir().join("logs")
}

pub fn backups_dir() -> PathBuf {
    app_data_dir().join("backups")
}

pub fn updates_dir() -> PathBuf {
    local_app_dir().join("updates")
}

pub fn ipc_dir() -> PathBuf {
    local_app_dir().join("ipc")
}

/// `%ProgramData%\SwiftClean` — machine-wide state written by the helper.
pub fn program_data_dir() -> PathBuf {
    env_path("ProgramData").unwrap_or_else(|| PathBuf::from(r"C:\ProgramData")).join("SwiftClean")
}

/// `%ProgramData%\SwiftClean\state` — original values for core parking, startup backups, etc.
pub fn state_dir() -> PathBuf {
    program_data_dir().join("state")
}

pub fn ensure_dir(path: &Path) -> AppResult<()> {
    std::fs::create_dir_all(path).map_err(|e| AppError::new("err.io", format!("{}: {}", path.display(), e)))
}

pub fn local_temp_dir() -> Option<PathBuf> {
    env_path("TEMP").or_else(|| env_path("TMP"))
}

pub fn user_profile_dir() -> Option<PathBuf> {
    env_path("USERPROFILE")
}

pub fn system_root() -> PathBuf {
    env_path("SystemRoot").unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
}

pub fn program_files() -> PathBuf {
    env_path("ProgramFiles").unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
}

pub fn program_files_x86() -> PathBuf {
    env_path("ProgramFiles(x86)").unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"))
}

pub fn roaming_appdata() -> Option<PathBuf> {
    env_path("APPDATA")
}

pub fn local_appdata() -> Option<PathBuf> {
    env_path("LOCALAPPDATA")
}

pub fn system_drive() -> String {
    let root = system_root();
    let s = root.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' {
        s[..2].to_string()
    } else {
        "C:".to_string()
    }
}

/// Lexically normalizes a path: resolves `.` and `..`, strips the `\\?\` prefix,
/// and removes trailing separators (except for drive roots like `C:\`).
pub fn normalize_path(input: &str) -> Option<PathBuf> {
    let trimmed = input.trim().trim_matches('"');
    if trimmed.is_empty() || trimmed.contains('\0') {
        return None;
    }
    let replaced = trimmed.replace('/', "\\");
    // Strip the verbatim prefix; `\\?\UNC\server\share` maps back to `\\server\share`.
    let stripped: String = if let Some(rest) = replaced.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", rest)
    } else if let Some(rest) = replaced.strip_prefix(r"\\?\unc\") {
        format!(r"\\{}", rest)
    } else {
        replaced.strip_prefix(r"\\?\").unwrap_or(&replaced).to_string()
    };

    // Split the path into an absolute root (drive, UNC share or leading `\`) and the
    // remaining components, so pushing components never turns `C:\foo` into `C:foo`.
    let mut prefix = String::new();
    let rest: &str;
    if let Some(after) = stripped.strip_prefix(r"\\") {
        let mut pieces = after.splitn(3, '\\');
        let server = pieces.next().unwrap_or("");
        let share = pieces.next().unwrap_or("");
        if server.is_empty() || share.is_empty() {
            return None;
        }
        prefix = format!(r"\\{}\{}", server, share);
        rest = pieces.next().unwrap_or("");
    } else if stripped.len() >= 2
        && stripped.as_bytes()[0].is_ascii_alphabetic()
        && stripped.as_bytes()[1] == b':'
    {
        prefix = format!("{}:\\", &stripped[..1]);
        rest = stripped[2..].trim_start_matches('\\');
    } else if let Some(after) = stripped.strip_prefix('\\') {
        prefix = "\\".to_string();
        rest = after;
    } else {
        rest = stripped.as_str();
    }

    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('\\') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let joined = parts.join("\\");
    let result = if prefix.is_empty() {
        joined
    } else if joined.is_empty() {
        prefix
    } else if prefix.ends_with('\\') {
        format!("{}{}", prefix, joined)
    } else {
        format!("{}\\{}", prefix, joined)
    };
    if result.is_empty() {
        None
    } else {
        Some(PathBuf::from(result))
    }
}

/// Returns true when `path` equals `base` or is located underneath it (case-insensitive).
pub fn path_is_under(path: &str, base: &str) -> bool {
    let p = path.replace('/', "\\").to_lowercase();
    let b = base.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    if b.is_empty() {
        return false;
    }
    p == b || p.starts_with(&format!("{}\\", b))
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn now_iso() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, false)
}

pub fn timestamp_id() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S-%3f").to_string()
}

#[cfg(test)]
mod tests {
    use super::normalize_path;
    use std::path::PathBuf;

    fn norm(s: &str) -> Option<PathBuf> {
        normalize_path(s)
    }

    #[test]
    fn drive_absolute_paths_keep_their_root() {
        assert_eq!(norm(r"C:\Users\Alice\AppData\Local"), Some(PathBuf::from(r"C:\Users\Alice\AppData\Local")));
        assert_eq!(norm("c:/users/alice/./app/../data"), Some(PathBuf::from(r"c:\users\alice\data")));
        assert_eq!(norm(r"C:\"), Some(PathBuf::from(r"C:\")));
        assert_eq!(norm("C:"), Some(PathBuf::from(r"C:\")));
        assert_eq!(norm(r"C:\foo\..\.."), Some(PathBuf::from(r"C:\")));
        assert_eq!(norm(r"\\?\C:\Windows\Temp"), Some(PathBuf::from(r"C:\Windows\Temp")));
    }

    #[test]
    fn unc_and_rooted_paths() {
        assert_eq!(norm(r"\\server\share\dir\sub"), Some(PathBuf::from(r"\\server\share\dir\sub")));
        assert_eq!(norm(r"\\server\share"), Some(PathBuf::from(r"\\server\share")));
        assert_eq!(norm(r"\\?\UNC\server\share\dir"), Some(PathBuf::from(r"\\server\share\dir")));
        assert_eq!(norm(r"\Windows\Temp"), Some(PathBuf::from(r"\Windows\Temp")));
        assert_eq!(norm(r"\\server"), None);
    }

    #[test]
    fn relative_paths_and_junk() {
        assert_eq!(norm(r"foo\bar\..\baz"), Some(PathBuf::from(r"foo\baz")));
        assert_eq!(norm("  \"C:\\Program Files\\App\"  "), Some(PathBuf::from(r"C:\Program Files\App")));
        assert_eq!(norm(""), None);
        assert_eq!(norm("   "), None);
        assert_eq!(norm("."), None);
        assert_eq!(norm(".."), None);
        assert_eq!(norm("C:\\bad\0name"), None);
    }
}
