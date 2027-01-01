//! Small registry helpers built on `winreg`. All reads are explicit; writes are
//! only performed by whitelisted helper operations that snapshot originals first.

use crate::error::{AppError, AppResult};
use winreg::enums::*;
use winreg::{RegKey, HKEY};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Default,
    Wow64_32,
}

fn read_flags(view: View) -> u32 {
    match view {
        View::Default => KEY_READ,
        View::Wow64_32 => KEY_READ | KEY_WOW64_32KEY,
    }
}

fn write_flags(view: View) -> u32 {
    match view {
        View::Default => KEY_READ | KEY_WRITE,
        View::Wow64_32 => KEY_READ | KEY_WRITE | KEY_WOW64_32KEY,
    }
}

pub fn open_read(root: HKEY, path: &str, view: View) -> Option<RegKey> {
    RegKey::predef(root).open_subkey_with_flags(path, read_flags(view)).ok()
}

pub fn open_write(root: HKEY, path: &str, view: View) -> AppResult<RegKey> {
    RegKey::predef(root)
        .create_subkey_with_flags(path, write_flags(view))
        .map(|(k, _)| k)
        .map_err(|e| AppError::new("err.access_denied", format!("Registry {}: {}", path, e)))
}

pub fn get_string(root: HKEY, path: &str, name: &str, view: View) -> Option<String> {
    let key = open_read(root, path, view)?;
    match key.get_value::<String, _>(name) {
        Ok(v) => Some(v),
        Err(_) => key.get_raw_value(name).ok().and_then(|raw| {
            // REG_EXPAND_SZ / REG_SZ raw bytes are UTF-16LE.
            if raw.bytes.len() >= 2 && raw.bytes.len() % 2 == 0 {
                let units: Vec<u16> = raw.bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                let end = units.iter().position(|c| *c == 0).unwrap_or(units.len());
                Some(String::from_utf16_lossy(&units[..end]))
            } else {
                None
            }
        }),
    }
}

pub fn get_u32(root: HKEY, path: &str, name: &str, view: View) -> Option<u32> {
    let key = open_read(root, path, view)?;
    key.get_value::<u32, _>(name).ok()
}

pub fn key_exists(root: HKEY, path: &str, view: View) -> bool {
    open_read(root, path, view).is_some()
}

pub fn value_exists(root: HKEY, path: &str, name: &str, view: View) -> bool {
    match open_read(root, path, view) {
        Some(key) => key.get_raw_value(name).is_ok(),
        None => false,
    }
}

pub fn set_u32(root: HKEY, path: &str, name: &str, value: u32, view: View) -> AppResult<()> {
    let key = open_write(root, path, view)?;
    key.set_value(name, &value).map_err(|e| AppError::new("err.access_denied", format!("Registry {}\\{}: {}", path, name, e)))
}

pub fn set_string(root: HKEY, path: &str, name: &str, value: &str, view: View) -> AppResult<()> {
    let key = open_write(root, path, view)?;
    key.set_value(name, &value).map_err(|e| AppError::new("err.access_denied", format!("Registry {}\\{}: {}", path, name, e)))
}

pub fn delete_value(root: HKEY, path: &str, name: &str, view: View) -> AppResult<()> {
    let key = open_write(root, path, view)?;
    match key.delete_value(name) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(AppError::new("err.access_denied", format!("Registry {}\\{}: {}", path, name, e))),
    }
}

pub fn delete_key_if_empty(root: HKEY, path: &str, _view: View) -> AppResult<()> {
    let key = RegKey::predef(root);
    match key.delete_subkey(path) {
        Ok(()) => Ok(()),
        Err(_) => Ok(()),
    }
}

pub fn delete_tree(root: HKEY, path: &str, _view: View) -> AppResult<()> {
    let key = RegKey::predef(root);
    match key.delete_subkey_all(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(AppError::new("err.access_denied", format!("Registry {}: {}", path, e))),
    }
}

/// Lists immediate subkey names under `path`.
pub fn enum_subkeys(root: HKEY, path: &str, view: View) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(key) = open_read(root, path, view) {
        for name in key.enum_keys().flatten() {
            out.push(name);
        }
    }
    out
}

/// Lists (name, raw value) pairs stored directly under `path`.
pub fn enum_values(root: HKEY, path: &str, view: View) -> Vec<(String, winreg::RegValue<'_>)> {
    let mut out = Vec::new();
    if let Some(key) = open_read(root, path, view) {
        for item in key.enum_values().flatten() {
            out.push(item);
        }
    }
    out
}

/// Decodes a raw registry value into a display string.
pub fn raw_to_string(raw: &winreg::RegValue) -> String {
    match raw.vtype {
        REG_SZ | REG_EXPAND_SZ | REG_MULTI_SZ => {
            if raw.bytes.len() >= 2 {
                let units: Vec<u16> = raw.bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                let end = units.iter().position(|c| *c == 0).unwrap_or(units.len());
                String::from_utf16_lossy(&units[..end])
            } else {
                String::new()
            }
        }
        REG_DWORD => {
            if raw.bytes.len() >= 4 {
                u32::from_le_bytes([raw.bytes[0], raw.bytes[1], raw.bytes[2], raw.bytes[3]]).to_string()
            } else {
                String::new()
            }
        }
        _ => String::new(),
    }
}
