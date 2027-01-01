//! Thin, explicit bindings to the handful of Win32 APIs SwiftClean needs.
//!
//! Calling the C ABI directly keeps the dependency tree small and auditable.

#![allow(non_snake_case, non_upper_case_globals, clippy::missing_safety_doc)]

use std::ffi::c_void;

pub type HANDLE = *mut c_void;
pub type BOOL = i32;
pub type DWORD = u32;
pub type UINT = u32;
pub type WCHAR = u16;
pub type HRESULT = i32;
pub type LPCWSTR = *const WCHAR;
pub type LPWSTR = *mut WCHAR;

pub const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

pub const PROCESS_TERMINATE: u32 = 0x0001;
pub const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
pub const SYNCHRONIZE: u32 = 0x0010_0000;
pub const WAIT_OBJECT_0: u32 = 0;
pub const WAIT_TIMEOUT: u32 = 0x102;
pub const STILL_ACTIVE: u32 = 259;

pub const SEE_MASK_NOCLOSEPROCESS: u32 = 0x0000_0040;
pub const SEE_MASK_FLAG_NO_UI: u32 = 0x0000_0400;
pub const SEE_MASK_NOASYNC: u32 = 0x0000_0100;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const ERROR_CANCELLED: u32 = 1223;

pub const TOKEN_QUERY: u32 = 0x0008;
pub const TOKEN_ELEVATION_CLASS: u32 = 20;

pub const COINIT_APARTMENTTHREADED: u32 = 0x2;
pub const COINIT_DISABLE_OLE1DDE: u32 = 0x4;

pub const ALL_PROCESSOR_GROUPS: u16 = 0xFFFF;

#[repr(C)]
pub struct MEMORYSTATUSEX {
    pub dwLength: u32,
    pub dwMemoryLoad: u32,
    pub ullTotalPhys: u64,
    pub ullAvailPhys: u64,
    pub ullTotalPageFile: u64,
    pub ullAvailPageFile: u64,
    pub ullTotalVirtual: u64,
    pub ullAvailVirtual: u64,
    pub ullAvailExtendedVirtual: u64,
}

#[repr(C)]
pub struct SYSTEM_POWER_STATUS {
    pub ACLineStatus: u8,
    pub BatteryFlag: u8,
    pub BatteryLifePercent: u8,
    pub SystemStatusFlag: u8,
    pub BatteryLifeTime: u32,
    pub BatteryFullLifeTime: u32,
}

#[repr(C)]
pub struct SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX_HEADER {
    pub Relationship: u32,
    pub Size: u32,
}

#[repr(C)]
pub struct SHELLEXECUTEINFOW {
    pub cbSize: u32,
    pub fMask: u32,
    pub hwnd: *mut c_void,
    pub lpVerb: LPCWSTR,
    pub lpFile: LPCWSTR,
    pub lpParameters: LPCWSTR,
    pub lpDirectory: LPCWSTR,
    pub nShow: i32,
    pub hInstApp: *mut c_void,
    pub lpIDList: *mut c_void,
    pub lpClass: LPCWSTR,
    pub hkeyClass: *mut c_void,
    pub dwHotKey: u32,
    pub hIconOrMonitor: *mut c_void,
    pub hProcess: HANDLE,
}

#[repr(C)]
pub struct TOKEN_ELEVATION {
    pub TokenIsElevated: u32,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(hObject: HANDLE) -> BOOL;
    pub fn OpenProcess(dwDesiredAccess: DWORD, bInheritHandle: BOOL, dwProcessId: DWORD) -> HANDLE;
    pub fn WaitForSingleObject(hHandle: HANDLE, dwMilliseconds: DWORD) -> DWORD;
    pub fn GetExitCodeProcess(hProcess: HANDLE, lpExitCode: *mut DWORD) -> BOOL;
    pub fn TerminateProcess(hProcess: HANDLE, uExitCode: UINT) -> BOOL;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn GetTickCount64() -> u64;
    pub fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> BOOL;
    pub fn GetSystemPowerStatus(lpSystemPowerStatus: *mut SYSTEM_POWER_STATUS) -> BOOL;
    pub fn GetLogicalProcessorInformationEx(
        RelationshipType: u32,
        Buffer: *mut c_void,
        ReturnedLength: *mut DWORD,
    ) -> BOOL;
    pub fn GetActiveProcessorCount(GroupNumber: u16) -> DWORD;
    pub fn GetLogicalDriveStringsW(nBufferLength: DWORD, lpBuffer: LPWSTR) -> DWORD;
    pub fn GetDriveTypeW(lpRootPathName: LPCWSTR) -> UINT;
    pub fn GetDiskFreeSpaceExW(
        lpDirectoryName: LPCWSTR,
        lpFreeBytesAvailableToCaller: *mut u64,
        lpTotalNumberOfBytes: *mut u64,
        lpTotalNumberOfFreeBytes: *mut u64,
    ) -> BOOL;
    pub fn GetVolumeInformationW(
        lpRootPathName: LPCWSTR,
        lpVolumeNameBuffer: LPWSTR,
        nVolumeNameSize: DWORD,
        lpVolumeSerialNumber: *mut DWORD,
        lpMaximumComponentLength: *mut DWORD,
        lpFileSystemFlags: *mut DWORD,
        lpFileSystemNameBuffer: LPWSTR,
        nFileSystemNameSize: DWORD,
    ) -> BOOL;
    pub fn GetUserDefaultUILanguage() -> u16;
    pub fn GetUserDefaultLocaleName(lpLocaleName: LPWSTR, cchLocaleName: i32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteExW(pExecInfo: *mut SHELLEXECUTEINFOW) -> BOOL;
    pub fn ShellExecuteW(
        hwnd: *mut c_void,
        lpOperation: LPCWSTR,
        lpFile: LPCWSTR,
        lpParameters: LPCWSTR,
        lpDirectory: LPCWSTR,
        nShowCmd: i32,
    ) -> HANDLE;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoInitializeEx(pvReserved: *mut c_void, dwCoInit: DWORD) -> HRESULT;
    pub fn CoUninitialize();
}

#[link(name = "advapi32")]
extern "system" {
    pub fn OpenProcessToken(ProcessHandle: HANDLE, DesiredAccess: DWORD, TokenHandle: *mut HANDLE) -> BOOL;
    pub fn GetTokenInformation(
        TokenHandle: HANDLE,
        TokenInformationClass: u32,
        TokenInformation: *mut c_void,
        TokenInformationLength: DWORD,
        ReturnLength: *mut DWORD,
    ) -> BOOL;
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Wrapper around a Win32 process handle.
pub struct OwnedHandle(isize);

impl OwnedHandle {
    pub fn raw(&self) -> HANDLE {
        self.0 as HANDLE
    }

    pub fn is_alive(&self) -> bool {
        unsafe { WaitForSingleObject(self.raw(), 0) == WAIT_TIMEOUT }
    }

    /// Waits up to `ms` milliseconds; returns true when the process has exited.
    pub fn wait(&self, ms: u32) -> bool {
        unsafe { WaitForSingleObject(self.raw(), ms) != WAIT_TIMEOUT }
    }

    pub fn exit_code(&self) -> Option<u32> {
        let mut code: u32 = 0;
        let ok = unsafe { GetExitCodeProcess(self.raw(), &mut code) };
        if ok == 0 {
            None
        } else if code == STILL_ACTIVE && self.is_alive() {
            None
        } else {
            Some(code)
        }
    }

    pub fn terminate(&self) {
        unsafe {
            TerminateProcess(self.raw(), 1);
        }
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if self.0 != 0 && self.0 as HANDLE != INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(self.raw());
            }
        }
    }
}

/// Opens a handle to another process for waiting on its exit.
pub fn open_process(pid: u32, access: u32) -> Option<OwnedHandle> {
    let h = unsafe { OpenProcess(access, 0, pid) };
    if h.is_null() || h == INVALID_HANDLE_VALUE {
        None
    } else {
        Some(OwnedHandle(h as isize))
    }
}

/// Returns true when the current process token is elevated.
pub fn is_process_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION_CLASS,
            &mut elevation as *mut _ as *mut c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

pub enum LaunchError {
    Cancelled,
    Failed(u32),
}

/// Launches an executable through the shell. With `runas` Windows shows a UAC prompt.
/// On success the returned handle owns the new process and can be waited on.
pub fn shell_execute_ex(verb: Option<&str>, file: &str, params: Option<&str>, show: i32) -> Result<OwnedHandle, LaunchError> {
    unsafe {
        let _ = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
        let verb_w = verb.map(wide);
        let file_w = wide(file);
        let params_w = params.map(wide);
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC;
        info.lpVerb = verb_w.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null());
        info.lpFile = file_w.as_ptr();
        info.lpParameters = params_w.as_ref().map(|p| p.as_ptr()).unwrap_or(std::ptr::null());
        info.nShow = show;
        let ok = ShellExecuteExW(&mut info);
        if ok == 0 {
            let err = GetLastError();
            if err == ERROR_CANCELLED {
                return Err(LaunchError::Cancelled);
            }
            return Err(LaunchError::Failed(err));
        }
        if info.hProcess.is_null() {
            return Err(LaunchError::Failed(0));
        }
        Ok(OwnedHandle(info.hProcess as isize))
    }
}

/// Opens a file, folder or URL with the default shell handler. Returns true on success.
pub fn shell_open(target: &str) -> bool {
    unsafe {
        let op = wide("open");
        let file = wide(target);
        let r = ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
        (r as isize) > 32
    }
}

pub fn get_tick_count64() -> u64 {
    unsafe { GetTickCount64() }
}
