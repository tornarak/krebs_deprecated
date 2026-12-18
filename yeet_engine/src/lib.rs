//! A simple abstraction for scanning a process's memory,
//! built on top of [libkrebs](https://github.com/krebs-dev/libkrebs).

mod memory_layout;
mod scanner_process;

#[macro_use]
extern crate libkrebs;

use memory_layout::MemoryLayout;
pub use scanner_process::ScannerProcess;
