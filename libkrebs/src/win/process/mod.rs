//! Wrappers around the most important functions for
//! dealing with Windows processes.

/// The upper bound of Windows user-space memory.
/// For more info, see [MSDN](https://docs.microsoft.com/en-us/windows-hardware/drivers/gettingstarted/virtual-address-spaces).
pub const WIN_MAX_USERSPACE_ADDR: u32 = 0x7FFFFFFF;

pub mod fetch;
mod module;
mod opened_process;
mod region;

pub use fetch::ProcessInfo;
pub use opened_process::{ClosedStatus, OpenedProcess};
