//! Manual C++ integration test.
//!
//! Scans for a known std::string.
//!
//! Be sure to compile the solution so you have
//! an actual process to test on.

use std::io;
use std::sync::{Arc, Mutex};

extern crate libkrebs;
#[cfg(unix)]
use libkrebs::gcc;
use libkrebs::mem::{self, Reader};
use libkrebs::mem::{region, ProcMap};
use libkrebs::pattern_scan::{BytePattern, Simd32Pattern};
#[cfg(unix)]
use libkrebs::unix::OpenedProcess;
#[cfg(win)]
use libkrebs::vcpp;
#[cfg(win)]
use libkrebs::win::process::{fetch, OpenedProcess};

fn main() {
    // The fact that our chosen string is only 14 bytes (incl. null) gives us an advantage.
    // If it were much longer, it wouldn't be stored in the internal buffer, making scans
    // much more difficult.
    #[cfg(win)]
    let string_siggy = Simd32Pattern::from(vcpp::string::str_to_pattern("Hello, World!"));
    #[cfg(unix)]
    let string_siggy = Simd32Pattern::from(gcc::string::str_to_pattern("Hello, World!"));

    let stdin = io::stdin();
    let mut o_proc = ask_until_process(&stdin);

    // println!("Print @ Address:");
    // let mut break_addr = 0;
    // let mut addr_str = String::new();
    // stdin.read_line(&mut addr_str).unwrap();
    // if let Ok(addr) = usize::from_str_radix(&addr_str.trim(), 16) {
    //     let mut boit_buffer: [u8; 32] = [0; 32];
    //     let boits = o_proc.read_to_buffer(addr, &mut boit_buffer);
    //     dbg!(boit_buffer);
    //     break_addr = addr;
    // }

    // All pages of the host process's address space
    // (including the free ones, which make up most of it).
    // Addresses above 0x7FFFFFFF are reserved by Windows.
    let mem_blocks = o_proc.get_regions().expect("Error getting regions");

    // We wrap the opened process in a mutex, because various
    // Windows APIs (such as error handling) rely on linear
    // sequencing of events.
    let wrapped_o_proc = Arc::new(Mutex::new(o_proc));

    // Create our buffer. It reads one megabyte at a time (less if the range is smaller).
    // `mem::Buffer`s are easily parallelizable.
    let mut buf = mem::Buffer::new(wrapped_o_proc, 1024 * 1024);

    let valid_blocks: Vec<mem::Region> = mem_blocks
        .into_iter()
        .filter(|x| {
            // Obviously, we're not scanning free memory.
            x.state == region::State::COMMITTED
                // We want to scan private memory, not mapped files.
                && x.mem_type == region::MemType::PRIVATE
                // Don't touch the guard pages.
                && (x.perms & (region::Perms::GUARD | region::Perms::NOPE)).is_empty()
        })
        .collect();

    for block in valid_blocks.iter() {
        println!(
            "Scanning block from {} (type {:?}, perms {})",
            block.range,
            block.mem_type,
            block.perms.to_string()
        );

        let (str_scan_result, _scan_time) = buf.find_one(&string_siggy, block.range);

        match str_scan_result {
            Some(scan_match) => {
                println!("Matched {:?} at {:#08X}", scan_match.value, scan_match.addr);
                break;
            }
            None => println!("Nothing in {}", block.range),
        }
    }
}

pub fn ask_until_process(stdin: &io::Stdin) -> OpenedProcess {
    let mut read_proc_opt: Option<OpenedProcess>;

    loop {
        read_proc_opt = ask_for_process(&stdin);
        if let Some(procc) = read_proc_opt {
            return procc;
        } else {
            println!("Could not find process")
        }
        println!()
    }
}

pub fn ask_for_process(stdin: &io::Stdin) -> Option<OpenedProcess> {
    let mut input = String::new();
    println!("Type the process PID:");
    stdin.read_line(&mut input).expect("bruh wtf");

    let pid = input.trim().parse::<u64>();
    let pid: u64 = if let Err(_) = pid {
        return None;
    } else {
        pid.unwrap()
    };

    println!("SEARCHING FOR {}", pid);

    #[cfg(windows)]
    {
        let proc_info = fetch::ProcessInfo::from_pid(pid);
        if let Ok(Some(open_proc)) = OpenedProcess::from_proc_info(proc_info, None) {
            println!("Opened {}", open_proc);
            Some(open_proc)
        } else {
            None
        }
    }

    #[cfg(unix)]
    Some(OpenedProcess::new(pid as i32))
}
