use std::error::Error;
use std::fs::File;
use std::io::{Read, Seek, Write};

use libc::pid_t;

use crate::mem::{MemAddress, Module, Region};
use crate::mem::{ProcMap, Reader, Writer};

use super::proc_maps::*;

pub struct OpenedProcess {
    pid: pid_t,
    exe_path: String,
    mem_handle: File,
}

impl OpenedProcess {
    pub fn new(pid: pid_t) -> OpenedProcess {
        let proc_mem_path = format!("/proc/{}/mem", pid);
        let proc_exe_link = format!("/proc/{}/exe", pid);

        OpenedProcess {
            pid,
            exe_path: std::fs::read_link(proc_exe_link)
                .expect("PID not found in /proc/ fs")
                .into_os_string()
                .into_string()
                .unwrap(),
            mem_handle: File::open(proc_mem_path).expect("PID not found in /proc/ fs"),
        }
    }

    fn parse_proc_maps_file(&self) -> Result<Vec<ProcMapsRow>, Box<dyn Error>> {
        let proc_maps_path = format!("/proc/{}/maps", self.pid);

        let proc_maps_lines: Vec<String> = {
            let mut file = File::open(proc_maps_path).unwrap();
            let mut file_data = String::new();
            file.read_to_string(&mut file_data).unwrap();

            file_data.split('\n').map(str::to_string).collect()
        };

        let mut proc_maps_rows: Vec<ProcMapsRow> = proc_maps_lines
            .iter()
            .filter(|l| l.len() > 0)
            .map(|row_str| {
                // println!("{}", row_str);
                let row_fields: Vec<&str> = row_str.split_whitespace().collect();

                let (range_str, perms_str, _offset, _dev, _inode, pathname_str) =
                    if row_fields.len() == 5 {
                        (
                            row_fields[0],
                            row_fields[1],
                            row_fields[2],
                            row_fields[3],
                            row_fields[4],
                            "",
                        )
                    } else if row_fields.len() == 6 {
                        (
                            row_fields[0],
                            row_fields[1],
                            row_fields[2],
                            row_fields[3],
                            row_fields[4],
                            row_fields[5],
                        )
                    } else {
                        return Err(format!(
                            "Unexpected row with {} fields: {}",
                            row_fields.len(),
                            row_str
                        ));
                    };

                let range = get_addr_range(range_str)?;
                let perms = get_perms(perms_str)?;
                let pathname = pathname_str.to_string();

                Ok(ProcMapsRow {
                    range,
                    perms,
                    pathname,
                })
            })
            .map(Result::unwrap)
            .collect();

        // just in case...
        proc_maps_rows.sort_by_key(|r| r.range);

        Ok(proc_maps_rows)
    }
}

impl Reader for OpenedProcess {
    unsafe fn read_n_bytes(
        &mut self,
        base_addr: MemAddress,
        buffer: &mut [u8],
        size: usize,
    ) -> std::io::Result<usize> {
        debug_assert!(buffer.len() <= size);

        self.mem_handle
            .seek(std::io::SeekFrom::Start(base_addr as u64))
            .unwrap();

        self.mem_handle.read(&mut buffer[..size])
    }
}

impl Writer for OpenedProcess {
    unsafe fn write_n_bytes(
        &mut self,
        base_addr: MemAddress,
        bytes: &[u8],
        size: usize,
    ) -> std::io::Result<usize> {
        debug_assert!(bytes.len() <= size);

        self.mem_handle
            .seek(std::io::SeekFrom::Start(base_addr as u64))
            .unwrap();

        dbg!(self.mem_handle.write(&bytes[..size]))
    }
}

impl ProcMap for OpenedProcess {
    fn get_regions(&self) -> Result<Vec<Region>, Box<dyn Error>> {
        let proc_maps_rows = self.parse_proc_maps_file()?;
        Ok(proc_maps_rows_to_regions(&proc_maps_rows))
    }

    fn get_modules(&self) -> Result<Vec<Module>, Box<dyn Error>> {
        let proc_maps_rows = self.parse_proc_maps_file()?;
        Ok(proc_maps_rows_to_modules(&proc_maps_rows))
    }
}
