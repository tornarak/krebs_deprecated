use std::collections::HashMap;
use std::error::Error;
use std::fmt;

use lazy_static::lazy_static;

use winapi::um::errhandlingapi::GetLastError;

use super::perms::*;
use crate::mem;

pub type WinResult<T> = Result<T, WinError>;

#[derive(Clone)]
pub enum WinError {
    None,
    AccessDenied,
    ProcessAccessDenied {
        pid: u32,
        access_perms: ProcessPerms,
    },
    MemoryAccessDenied {
        mem_info: mem::Region,
    },
    InvalidHandle,
    PartialCopy,
    NullPointer,
    Misc(u32),
}

impl WinError {
    pub fn new(err_code: u32) -> WinError {
        use WinError::*;

        match err_code {
            0x00 => None,
            0x05 => AccessDenied,
            0x06 => InvalidHandle,
            0x12B => PartialCopy,
            _ => Misc(err_code),
        }
    }
}

impl Error for WinError {}

impl fmt::Debug for WinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WinError::Misc(code) => write!(f, "Misc({:#08X})", code),
            _ => write!(f, "{:?}", self),
        }
    }
}

impl fmt::Display for WinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WinError::Misc(code) => write!(f, "Windows Error: {:#08X} (see MSDN)", code),
            _ => write!(f, "Windows Error: {:?}", self),
        }
    }
}

/// Transparent wrapper around [GetLastError](https://docs.microsoft.com/en-us/windows/win32/api/errhandlingapi/nf-errhandlingapi-getlasterror).
pub fn last_error() -> WinError {
    WinError::new(unsafe { GetLastError() })
}

pub fn last_result<T>() -> WinResult<T> {
    Err(last_error())
}

pub fn last_result_or<T>(lest: T) -> WinResult<T> {
    let win_err = last_error();

    match win_err {
        WinError::None => Ok(lest),
        _ => Err(win_err),
    }
}
