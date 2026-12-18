//! A library that provides a utility similar to [Cheat Engine](https://cheatengine.org/aboutce.php).
//!
//! With libkrebs, you can read from a foreign process's memory with [`win::process`], scan a
//! continuous buffer with [`mem_buffer`], and create complex scan signatures (patterns) with
//! [`pattern_scan`]. The library also contains signatures for common C++ data structures ([`vcpp`]).
//!
//! For a comprehensive example of using libkrebs to scan a running process's memory, see the
//! [C++ integration test](https://github.com/krebs-dev/libkrebs_cpp_integration_test).
//!
//! TODO:
//!
//! * Better Documentation with examples

#![feature(slice_group_by)]
#![feature(portable_simd)]

#[macro_use]
extern crate bitflags;
extern crate core_simd;
#[macro_use]
extern crate maplit;
#[cfg(unix)]
extern crate libc;
#[cfg(windows)]
extern crate winapi;

#[macro_use]
mod macros;

pub mod gcc;
pub mod mem;
pub mod pattern_scan;
#[cfg(unix)]
pub mod unix;
pub mod util;
pub mod vcpp;
#[cfg(windows)]
pub mod win;

mod boros;
pub use boros::Boros;
mod verifiable;
pub use verifiable::Verifiable;
