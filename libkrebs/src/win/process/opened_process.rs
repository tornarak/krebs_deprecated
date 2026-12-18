/* IMPORTS */

// std imports

use std::fmt;
use std::io;
use std::mem;
use std::ptr::null_mut;

// winapi imports

// types
use winapi::ctypes::*;
use winapi::shared::minwindef::*;
use winapi::um::winnt::*;

// functions
use winapi::um::handleapi::CloseHandle;
use winapi::um::memoryapi::{ReadProcessMemory, VirtualQueryEx, WriteProcessMemory}; //, VirtualProtectEx};
use winapi::um::processthreadsapi::OpenProcess;
use winapi::um::psapi::{EnumProcessModules, GetModuleBaseNameW, GetModuleInformation, MODULEINFO};

// internal imports

use super::super::error::*;
use super::super::misc_wrappers;
use super::super::perms::*;

use super::fetch::ProcessInfo;
use super::module::ModuleInfo;
use super::region::MemBlock;

// types
use crate::mem::{AddressRange, Module, ProcMap, Reader, Region, Writer};
use misc_wrappers::WSTR;

// functions
use misc_wrappers::wstr_to_str;

/* CONSTANTS */

const NO_HANDLE: HANDLE = null_mut::<c_void>();
use super::WIN_MAX_USERSPACE_ADDR;

/* Opened Process */

/// A process that has been opened with [OpenProcess](https://docs.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-openprocess).
/// Permissions are specified when the object is created.
#[derive(Clone)]
pub struct OpenedProcess {
    /// A [`ProcessInfo`] with info about the opened process.
    pub proc_info: ProcessInfo,
    access_handle: HANDLE,
    /// The current access level.
    pub access_perms: ProcessPerms,
    /// For future use.
    pub open: bool,
}

unsafe impl Send for OpenedProcess {}
unsafe impl Sync for OpenedProcess {}

impl OpenedProcess {
    /// Creates an [`OpenedProcess`] from a [`ProcessInfo`] struct and a given set of permissions.
    ///
    /// Permissions default to PROCESS_ALL_ACCESS.
    ///
    /// # Errors
    ///
    /// Returns an error if it cannot obtain a handle. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    pub fn from_proc_info(
        proc_info: ProcessInfo,
        access_perms: Option<ProcessPerms>,
    ) -> WinResult<Option<OpenedProcess>> {
        let pid = proc_info.pid;
        let access_perms = access_perms.unwrap_or(ProcessPerms::PROCESS_ALL_ACCESS);
        let bitmask: u32 = access_perms.bits();
        // println!("Opening process with access bitmask {:08X}", bitmask);

        let access_handle: HANDLE = unsafe { OpenProcess(bitmask, 0, pid) };
        if access_handle != NO_HANDLE {
            Ok(Some(OpenedProcess {
                proc_info,
                access_handle,
                access_perms,
                open: true,
            }))
        } else {
            match last_result() {
                Err(WinError::AccessDenied) => {
                    Err(WinError::ProcessAccessDenied { pid, access_perms })
                }
                r => r,
            }
        }
    }

    pub fn force_close(&mut self) -> ClosedStatus {
        if self.open {
            if unsafe { CloseHandle(self.access_handle) } != 0 {
                self.open = false;
                ClosedStatus::Success
            } else {
                ClosedStatus::Failure(last_error())
            }
        } else {
            ClosedStatus::AlreadyClosed
        }
    }

    /// A wrapper for [VirtualQueryEx](https://docs.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-virtualqueryex).
    /// Returns a [`MEMORY_BASIC_INFORMATION`](winapi::um::winnt::MEMORY_BASIC_INFORMATION) struct.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying Windows function fails. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    pub fn virtual_query(&self, base_addr: DWORD) -> WinResult<MemBlock> {
        assert!(
            self.access_perms.contains(ProcessPerms::QUERY_INFORMATION),
            "Process Handle must have the QUERY_INFORMATION flag on"
        );
        let mut mem_basic_info: MEMORY_BASIC_INFORMATION = MEMORY_BASIC_INFORMATION::default();
        let size: usize = std::mem::size_of::<MEMORY_BASIC_INFORMATION>();

        let num_bytes: usize = unsafe {
            VirtualQueryEx(
                self.access_handle,
                base_addr as LPCVOID,
                &mut mem_basic_info,
                size,
            )
        };

        if num_bytes == 0 || mem_basic_info.RegionSize == 0 {
            last_result()
        } else {
            Ok(MemBlock::from(mem_basic_info))
        }
    }

    //  /// Iterates over the given range and calls [`virtual_query`](OpenedProcess::virtual_query) to see if every page in that range has the given access flags.
    //  ///
    //  /// # Errors
    //  ///
    //  /// Propagates errors from [`virtual_query`](OpenedProcess::virtual_query).
    //  pub fn range_has_access_flags(
    //      &self,
    //      range: AddressRange,
    //      flags: DWORD,
    //  ) -> WinResult<DWORD> {
    //      let mut query_addr = range.start_addr;
    //
    //      loop {
    //          let mem_info = self.virtual_query(query_addr)?;
    //
    //          if (mem_info.protection.bits() & flags) == 0 {
    //              return Err(WinError::MemoryAccessDenied { mem_info });
    //          } else {
    //              if query_addr + mem_info.range.size() >= range.end_addr {
    //                  return Ok(query_addr + mem_info.range.size());
    //              } else {
    //                  query_addr += mem_info.range.size() + 1;
    //              }
    //          }
    //      }
    //  }

    /// Effectively a wrapper for [EnumProcessModules](https://docs.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-enumprocessmodules).
    ///
    /// Might not return modules that are inserted with certain DLL injectors.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying windows function fails. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    pub fn get_module_handles(&self) -> WinResult<Vec<HINSTANCE>> {
        const MOD_SIZE: usize = mem::size_of::<HINSTANCE>();

        let mut bytes_needed: u32 = 0;
        let probe_call = unsafe {
            EnumProcessModules(
                self.access_handle,
                null_mut(),
                0,
                &mut bytes_needed as *mut DWORD,
            )
        };

        if probe_call == 0 || bytes_needed == 0 {
            return last_result();
        }

        let mut call_vec: Vec<HINSTANCE> = vec![null_mut(); bytes_needed as usize / MOD_SIZE];
        let mut mem_needed: DWORD = 0;

        let call_result = unsafe {
            EnumProcessModules(
                self.access_handle,
                call_vec.as_mut_ptr() as *mut HINSTANCE,
                bytes_needed,
                &mut mem_needed,
            )
        };

        debug_assert!(mem_needed == bytes_needed);

        if call_result == 0 {
            last_result()
        } else {
            Ok(call_vec.into_iter().filter(|x| *x != null_mut()).collect())
        }
    }

    /// Returns the name of the given module.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying windows function fails. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    pub fn get_module_name(&self, mod_handle: HMODULE) -> WinResult<String> {
        let mut str_buffer: WSTR = vec![0; MAX_PATH];
        let str_len = unsafe {
            GetModuleBaseNameW(
                self.access_handle,
                mod_handle,
                str_buffer.as_mut_ptr(),
                (MAX_PATH - 1) as u32,
            )
        };

        let (end_ind, _) = str_buffer
            .iter()
            .enumerate()
            .find(|(_i, x)| **x == 0)
            .unwrap_or((MAX_PATH - 1, &0));

        if str_len == 0 {
            last_result()
        } else {
            Ok(wstr_to_str(&str_buffer[..end_ind]))
        }
    }
}

impl Reader for OpenedProcess {
    /// Effectively a wrapper for [ReadProcessMemory](https://docs.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-readprocessmemory).
    ///
    /// Returns the number of bytes read.
    ///
    /// # Errors
    ///
    /// Errors if the underlying Windows function errors. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    #[allow(unused_unsafe)]
    unsafe fn read_n_bytes(
        &mut self,
        base_addr: DWORD,
        buffer: &mut [u8],
        size: usize,
    ) -> io::Result<usize> {
        let mut num_bytes: usize = 0;

        let succ: BOOL = unsafe {
            ReadProcessMemory(
                self.access_handle,
                base_addr as LPCVOID,
                (buffer as *mut [u8]) as LPVOID,
                size,
                &mut num_bytes,
            )
        };

        if succ == 0 {
            Err(io::Error::new(
                io::ErrorKind::Other,
                last_error().to_string(),
            ))
        } else {
            Ok(num_bytes)
        }
    }
}

impl Writer for OpenedProcess {
    /// Effectively a wrapper for [WriteProcessMemory](https://docs.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-writeprocessmemory).
    ///
    /// Returns the number of bytes written.
    ///
    /// # Errors
    ///
    /// Errors if the underlying Windows function errors. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    #[allow(unused_unsafe)]
    unsafe fn write_n_bytes(
        &mut self,
        base_addr: DWORD,
        bytes: &[u8],
        size: usize,
    ) -> io::Result<usize> {
        let mut num_bytes: usize = 0;

        let succ: BOOL = unsafe {
            WriteProcessMemory(
                self.access_handle,
                base_addr as LPVOID,
                (bytes as *const [u8]) as LPCVOID,
                size,
                &mut num_bytes,
            )
        };

        if succ == 0 {
            Err(io::Error::new(
                io::ErrorKind::Other,
                last_error().to_string(),
            ))
        } else {
            Ok(num_bytes)
        }
    }
}

impl ProcMap for OpenedProcess {
    /// Returns a vector of address ranges that represent the committed pages of the process's
    /// virtual memory.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`virtual_query`](OpenedProcess::virtual_query).
    fn get_regions(&self) -> Result<Vec<Region>, Box<dyn std::error::Error>> {
        let mut ret: Vec<MemBlock> = vec![];
        let mut query_addr = 0;

        while query_addr <= WIN_MAX_USERSPACE_ADDR {
            let mem_info = self.virtual_query(query_addr)?;
            let kernel_space = mem_info.range.end_addr as DWORD >= WIN_MAX_USERSPACE_ADDR;

            if kernel_space {
                break;
            }

            ret.push(mem_info);
            query_addr += mem_info.range.size() as DWORD + 1;
        }

        Ok(ret.into_iter().map(MemBlock::into).collect())
    }

    /// Returns all modules in the given process.
    ///
    /// Might not return modules that are inserted with certain DLL injectors.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying windows function fails. The error will contain the return value of [`last_error`](misc_wrappers::last_error).
    fn get_modules(&self) -> Result<Vec<Module>, Box<dyn std::error::Error>> {
        const MOD_INFO_SIZE: usize = mem::size_of::<MODULEINFO>();
        let mut mod_handles = self.get_module_handles()?;

        let mut structs = vec![MODULEINFO::default(); mod_handles.len()];

        let write_results: Vec<BOOL> = {
            mod_handles
                .iter_mut()
                .zip(structs.iter_mut())
                .map(|(handle, struct_p)| unsafe {
                    GetModuleInformation(
                        self.access_handle,
                        *handle as HINSTANCE,
                        struct_p,
                        MOD_INFO_SIZE as u32,
                    )
                })
                .collect()
        };

        let writes: Vec<(HMODULE, MODULEINFO, BOOL)> = mod_handles
            .into_iter()
            .zip(structs.into_iter())
            .zip(write_results.into_iter())
            .map(|((a, b), c)| (a, b, c))
            .collect();

        println!("Got {} modules", writes.len());

        // GetModuleInformation returns 0 on failure
        match writes.iter().find(|(_, _, code)| *code == 0) {
            Some(_) => last_result().map_err(|err| -> Box<dyn std::error::Error> { Box::new(err) }),
            None => Ok(writes
                .into_iter()
                .map(|(handle, info, _)| (info, handle))
                .map(|(info, handle)| -> Result<ModuleInfo, WinError> {
                    Ok(ModuleInfo {
                        name: self.get_module_name(handle)?,
                        range: AddressRange::new(
                            info.lpBaseOfDll as u32,
                            info.lpBaseOfDll as u32 + info.SizeOfImage,
                        ),
                        entry_point: info.EntryPoint as u32,
                        handle,
                    })
                })
                //              .inspect(|x| println!("{:?}", x))
                .filter_map(Result::ok)
                .map(ModuleInfo::into)
                .collect()),
        }
    }
}

#[derive(Debug)]
pub enum ClosedStatus {
    Success,
    Failure(WinError),
    AlreadyClosed,
}

impl Drop for OpenedProcess {
    fn drop(&mut self) {
        let succ = self.force_close();

        println!(
            "Handle {:#08p} to process {} {}",
            self.access_handle,
            self.proc_info.name,
            match succ {
                ClosedStatus::Success => String::from("closed successfully"),
                ClosedStatus::Failure(win_err) => format!("failed to close {:?}", win_err),
                ClosedStatus::AlreadyClosed => String::from("has already been closed"),
            }
        );
    }
}

impl fmt::Display for OpenedProcess {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            r#"[{} {} (Handle {:#08p}, Access {})]"#,
            if self.open { "Open" } else { "Closed" },
            self.proc_info,
            self.access_handle,
            self.access_perms.to_string()
        )
    }
}
