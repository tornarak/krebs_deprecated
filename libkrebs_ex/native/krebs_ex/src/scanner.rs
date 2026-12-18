use std::sync::RwLock;

use rustler;
use rustler::{Atom, LocalPid, ResourceArc};

use libkrebs::pattern_scan::ScanMatch;
use libkrebs::{mem::Reader, win::process::*};
use yeet_engine::*;

use crate::atoms;
use crate::erl_channel::ErlChannel;
use crate::pattern::*;

pub struct ScannerResource {
    pub scanner: RwLock<ScannerProcess>,
}

#[derive(NifStruct)]
#[module = "Libkrebs.Scanner.Impl"]
pub struct ScannerStruct {
    pub scanner_ref: ResourceArc<ScannerResource>,

    pub perms: u32,
    pub pid: u32,
    pub win_name: String,
}

impl ScannerStruct {
    pub fn scanner(&self) -> std::sync::RwLockReadGuard<yeet_engine::ScannerProcess> {
        self.scanner_ref.scanner.read().unwrap()
    }

    pub fn mut_scanner(&self) -> std::sync::RwLockWriteGuard<yeet_engine::ScannerProcess> {
        self.scanner_ref.scanner.write().unwrap()
    }
}

#[nif(schedule = "DirtyIo")]
pub fn open_process(pid: u32, read_size: usize) -> Result<ScannerStruct, String> {
    let scanner = ScannerProcess::new(pid, read_size)?;

    let proc_info = scanner.process_info();
    let perms = scanner.perms();

    Ok(ScannerStruct {
        scanner_ref: ResourceArc::new(ScannerResource {
            scanner: RwLock::new(scanner),
        }),

        perms: perms.bits(),
        pid: proc_info.pid,
        win_name: proc_info.name,
    })
}

#[nif(schedule = "DirtyIo")]
pub fn refresh_layout(s_scanner: ScannerStruct) -> Result<(), String> {
    s_scanner.mut_scanner().refresh_layout()
}

#[nif]
pub fn read_n_bytes(s_scanner: ScannerStruct, addr: u32, n: usize) -> Result<String, String> {
    let mut buf = vec![0x00u8; n];

    s_scanner
        .scanner()
        .read_to_buffer(addr, &mut buf)
        .map(|_| unsafe { String::from_utf8_unchecked(buf) })
        .map_err(|err| err.to_string())
}

#[nif]
pub fn get_cpp_string(s_scanner: ScannerStruct, addr: u32) -> Result<String, String> {
    s_scanner.scanner().get_string(addr)
}

#[nif]
pub fn get_cpp_vector(s_scanner: ScannerStruct, addr: u32) -> Result<String, String> {
    let scanner = s_scanner.scanner();
    let vec_struct: libkrebs::vcpp::vector::CppVector<()> =
        try_or_string!(scanner.read_to_type(addr));
    let mut buf = vec![0x00u8; vec_struct.byte_size()];

    scanner
        .read_to_buffer(vec_struct.first_addr, &mut buf)
        .map(|_| unsafe { String::from_utf8_unchecked(buf) })
        .map_err(|err| err.to_string())
}

#[nif]
pub fn is_in_memory(s_scanner: ScannerStruct, addr: u32, mem_type: Atom) -> bool {
    if mem_type == atoms::heap() {
        s_scanner.scanner().is_in_heap(addr)
    } else if mem_type == atoms::module() {
        s_scanner.scanner().is_in_module(addr)
    } else {
        panic!("Invalid Memory Type")
    }
}

#[nif(schedule = "DirtyCpu")]
pub fn scan_process(
    s_scanner: ScannerStruct,
    pattern: PatternStruct,
    recipient: LocalPid,
    scan_type: Atom,
    print: bool,
) -> Result<usize, String> {
    let inner_scanner = s_scanner.scanner();
    let inner_pattern = pattern.pattern();

    // For RAII on the `ErlChannel`, just in case
    let count: usize = {
        let chan: ErlChannel<MatchStruct> = ErlChannel::new(recipient);

        let send_closure = |scan_match: ScanMatch| -> Option<()> {
            let match_as_struct = MatchStruct::from(scan_match);

            match chan.send(match_as_struct) {
                Ok(()) => (), //println!("Sent!"),
                Err(send_err) => eprintln!("Error sending {}", send_err),
            }

            None
        };

        if scan_type == atoms::heap() {
            inner_scanner.scan_heap_until(inner_pattern, send_closure, print);
        } else if scan_type == atoms::module() {
            inner_scanner.scan_module_until(inner_pattern, send_closure, print);
        } else {
            chan.force_close().unwrap();
            return Err(String::from("Invalid Scan Type"));
        }

        chan.force_close().unwrap()
    };

    Ok(count)
}

#[nif(schedule = "DirtyIo")]
pub fn close_process(process: ScannerStruct) -> Result<(), Atom> {
    match process.scanner().close() {
        ClosedStatus::Success => Ok(()),
        ClosedStatus::Failure(_err_code) => Err(atoms::windows_error()),
        ClosedStatus::AlreadyClosed => Err(atoms::already_closed()),
    }
}
