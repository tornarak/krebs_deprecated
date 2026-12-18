/* IMPORTS */

// std imports

use std::fmt;
use std::ptr::{null, null_mut};

// winapi imports

// types
use winapi::shared::minwindef::*;
use winapi::shared::windef::{HWND, HWND__};

// functions
use winapi::um::winuser::{FindWindowW, GetWindowThreadProcessId};

// internal imports

use super::super::error::*;
use super::super::misc_wrappers;

// types
use misc_wrappers::WSTR;

// functions
use misc_wrappers::str_to_wstr;

/* CONSTANTS */

const NO_HWND: HWND = null_mut::<HWND__>();

/* WINDOW FETCHER */

/// Returns the HWND of the window with the given name.
///
/// # Errors
///
/// If the window cannot be found, returns an error with the result of [`last_error`](misc_wrappers::last_error).
pub fn get_hwnd_by_name(name: &str) -> WinResult<Option<HWND>> {
    let w_name: WSTR = str_to_wstr(name);
    let hwnd_call = unsafe { FindWindowW(null(), w_name.as_ptr()) };

    if let NO_HWND = hwnd_call {
        last_result_or(None)
    } else {
        Ok(Some(hwnd_call))
    }
}

/// Returns the PID of the process with the given HWND.
pub fn get_pid_from_hwnd(win_hwnd: HWND) -> Option<DWORD> {
    let mut pid_buffer: DWORD = 0x0;

    unsafe {
        GetWindowThreadProcessId(win_hwnd, &mut pid_buffer);
    }

    if pid_buffer == 0 {
        None
    } else {
        Some(pid_buffer)
    }
}

/* Struct representing a process, with all the info we need for various WINAPI functions */

/// Information about a process.
#[derive(Clone)]
pub struct ProcessInfo {
    hwnd: HWND,
    /// The process's name (can be a placeholder).
    pub name: String,
    /// The process's PID.
    pub pid: DWORD,
}

unsafe impl Send for ProcessInfo {}
unsafe impl Sync for ProcessInfo {}

impl ProcessInfo {
    /// Creates a [`ProcessInfo`] object from the process with the given name.
    ///
    /// # Errors
    ///
    /// Returns an error if the given process cannot be found, or if its PID cannot be determined from the handle.
    pub fn from_window_name(win_name: &str) -> WinResult<Option<ProcessInfo>> {
        let opt_win_hwnd = get_hwnd_by_name(win_name)?;

        if let Some(hwnd) = opt_win_hwnd {
            let opt_win_pid = get_pid_from_hwnd(hwnd);

            if let Some(pid) = opt_win_pid {
                Ok(Some(ProcessInfo {
                    hwnd,
                    name: String::from(win_name),
                    pid,
                }))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    /// Creates a [`ProcessInfo`] object from the process with the given PID.
    ///
    /// # Errors
    ///
    /// Returns an error if the given process cannot be found.
    pub fn from_pid(pid: DWORD) -> ProcessInfo {
        ProcessInfo {
            hwnd: null_mut(),
            name: format!("(PID {})", pid),
            pid,
        }
    }
}

impl fmt::Display for ProcessInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            r#"[Process "{}" (PID {}, HWND {:#08p})]"#,
            self.name, self.pid, self.hwnd
        )
    }
}
