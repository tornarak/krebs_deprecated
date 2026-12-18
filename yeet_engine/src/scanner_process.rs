//! # Terminology
//!
//! The terminology here is a bit different from normal usage.
//!
//! ## Heap
//!
//! By "heap", I actually mean "all writable memory after the executable".
//!
//! ## Module
//!
//! By "module", I actually mean "all writable memory inside of the executable".

use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use rayon::prelude::*;

use libkrebs::mem::{Buffer, Reader, Region, ScanTime};
use libkrebs::pattern_scan::*;
use libkrebs::vcpp::string::*;
use libkrebs::vcpp::vector::*;
use libkrebs::win::process::{fetch::*, ClosedStatus, OpenedProcess};

use super::*;

pub trait MatchPredicate<U: Sync + Send>: Sync + Send + Fn(ScanMatch) -> Option<U> {}
impl<T: Sync + Send + Fn(ScanMatch) -> Option<U>, U: Sync + Send> MatchPredicate<U> for T {}

/// A wrapper around an [`OpenedProcess`] that handles scanning,
/// memory layout, and buffer allocation.
pub struct ScannerProcess {
    o_proc: Arc<Mutex<OpenedProcess>>,
    mem_layout: MemoryLayout,
    read_size: usize,
}

impl ScannerProcess {
    /// Creates a new [`ScannerProcess`], attaching to the process with the given PID.
    ///
    /// `read_size` is the size of the buffers that will be used during a scan.
    /// The optimal size I found during testing was between 512 KB and 2 MB.
    ///
    /// # Errors
    ///
    /// Returns an error if the process cannot be opened, or the memory layout
    /// cannot be determined.
    pub fn new(pid: u32, read_size: usize) -> Result<Self, String> {
        let r_proc = ProcessInfo::from_pid(pid);
        let opened_r_proc = try_or_string!(OpenedProcess::from_proc_info(r_proc, None))
            .expect("Unable to find process");

        Ok(Self::from_proc(opened_r_proc, read_size)?)
    }

    /// Creates a new [`ScannerProcess`] from an [`OpenedProcess`].
    pub fn from_proc(o_proc: OpenedProcess, read_size: usize) -> Result<Self, String> {
        let mem_layout = MemoryLayout::new(&o_proc)?;

        Ok(Self {
            o_proc: Arc::new(Mutex::new(o_proc)),
            mem_layout,
            read_size,
        })
    }

    fn process(&self) -> std::sync::MutexGuard<OpenedProcess> {
        self.o_proc.lock().unwrap()
    }

    /// Returns the internal [`OpenedProcess`]'s [`ProcessInfo`].
    pub fn process_info(&self) -> ProcessInfo {
        self.process().proc_info.clone()
    }

    /// Returns the access permissions that the process was opened with.
    pub fn perms(&self) -> libkrebs::win::perms::ProcessPerms {
        self.process().access_perms
    }

    /// Forces the process to close.
    ///
    /// This is normally handled automatically by RAII.
    pub fn close(&self) -> ClosedStatus {
        self.process().force_close()
    }

    /// Reads a VC++ [std::string](https://www.cplusplus.com/reference/string/string/) from the
    /// given address, if there is one.
    ///
    /// # Errors
    ///
    /// Returns an error if the read or deserialization fails.
    pub fn get_string(&self, string_addr: u32) -> Result<String, String> {
        let unk: CppUnknownString = try_or_string!(self.read_to_type(string_addr));
        let val: CppStringValue = CppStringValue::from_unk(unk)?;

        match val {
            CppStringValue::Short(shorty) => shorty.to_string(),
            CppStringValue::Long(longy) => longy.to_string(&*self),
        }
    }

    /// Reads a VC++ [std::vector](https://www.cplusplus.com/reference/vector/vector/) from the
    /// given address, if there is one.
    ///
    /// # Errors
    ///
    /// Returns an error if the read or deserialization fails.
    pub fn get_vector<T: Copy + Clone + Send + Sync>(
        &self,
        vec_addr: u32,
    ) -> Result<Vec<T>, String> {
        let vec_struct: CppVector<T> = try_or_string!(self.read_to_type(vec_addr));

        vec_struct.to_vec(self)
    }

    /// Refreshes the scanner's internal memory layout.
    ///
    /// Any long-term scanner must run this periodically.
    /// A scanner with a stale layout will repeatedly error on old pages that
    /// have been deallocated, and miss new pages that have been recently allocated.
    pub fn refresh_layout(&mut self) -> Result<(), String> {
        let new_mem_layout = {
            let mutex_guard = self.o_proc.lock().unwrap();
            MemoryLayout::new(&*mutex_guard)?
        };

        self.mem_layout = new_mem_layout;

        Ok(())
    }

    fn scan_blocks(
        &self,
        blocks: &[Region],
        siggy: &Arc<dyn ScanPattern>,
        print: bool,
    ) -> Vec<ChunkScanResult> {
        thread_local!(static BUF: RefCell<Option<Buffer<OpenedProcess>>> = RefCell::new(None));
        //	let mut mem_buffer = Buffer::new(proc_ptr.clone(), MAX_READ_SIZE);

        let total_scan_duration = Arc::new(Mutex::new(ScanTime::default()));

        let scan_res = blocks
            .par_iter()
            .map(|mem_block| {
                BUF.with(|buf_cell| {
                    let mut mem_buffer = buf_cell.borrow_mut();
                    if mem_buffer.is_none() {
                        *mem_buffer = Some(Buffer::new(self.o_proc.clone(), self.read_size))
                    };

                    let (result, scan_time) = mem_buffer.as_mut().unwrap().full_scan(
                        siggy.as_ref(),
                        mem_block.range,
                        false,
                    );

                    {
                        let total_scan_time: &mut ScanTime =
                            &mut total_scan_duration.lock().unwrap();
                        *total_scan_time = total_scan_time.clone() + scan_time;
                    }

                    result
                })
            })
            .collect();

        if print {
            println!("{}", total_scan_duration.lock().unwrap());
        }

        scan_res
    }

    fn scan_blocks_until<F, U>(
        &self,
        blocks: &[Region],
        siggy: &Arc<dyn ScanPattern>,
        func: F,
        print: bool,
    ) -> Option<U>
    where
        F: MatchPredicate<U>,
        U: Sync + Send,
    {
        thread_local!(static BUF: RefCell<Option<Buffer<OpenedProcess>>> = RefCell::new(None));

        let total_scan_duration = Arc::new(Mutex::new(ScanTime::default()));

        let scan_res = blocks
            .par_iter()
            .map(|mem_block| {
                BUF.with(|buf_cell| {
                    let mut mem_buffer = buf_cell.borrow_mut();
                    if mem_buffer.is_none() {
                        *mem_buffer = Some(Buffer::new(self.o_proc.clone(), self.read_size))
                    };

                    let (result, scan_time) = mem_buffer.as_mut().unwrap().full_scan(
                        siggy.as_ref(),
                        mem_block.range,
                        false,
                    );

                    {
                        let total_scan_time: &mut ScanTime =
                            &mut total_scan_duration.lock().unwrap();
                        *total_scan_time = total_scan_time.clone() + scan_time;
                    }

                    result
                })
            })
            .map(|chunk_scan| chunk_scan.matches)
            .flatten()
            .find_map_any(func);

        if print {
            println!("{}", total_scan_duration.lock().unwrap());
        }

        scan_res
    }

    fn get_block_siblings(&self, heap: &Region) -> Vec<Region> {
        self.mem_layout
            .writable_heap
            .iter()
            .filter(|x| **x != *heap && x.base == heap.base)
            .map(|x| x.clone())
            .collect()
    }

    /// Returns a tuple of `(Region, Vec<Region>)`. The first entry is the [`Region`]
    /// that is the immediate "parent" of the given address. The second entry is a vector
    /// of [`Region`]s with the same allocation base and permissions.
    pub fn get_addr_segment(&self, addr: u32) -> Option<(Region, Vec<Region>)> {
        let opt_immediate_parent = self
            .mem_layout
            .writable_heap
            .iter()
            .find(|x| x.range.contains_addr(addr));
        match opt_immediate_parent {
            None => None,
            Some(ref_immediate_parent) => {
                let immediate_parent: Region = ref_immediate_parent.clone();

                Some((
                    immediate_parent,
                    self.get_block_siblings(ref_immediate_parent),
                ))
            }
        }
    }

    /// Returns `true` if the given address is in the heap.
    pub fn is_in_heap(&self, addr: u32) -> bool {
        self.mem_layout
            .writable_heap
            .iter()
            .any(|block| block.range.contains_addr(addr))
    }

    /// Like [`is_in_heap`], but returns a [`Result`].
    pub fn heap_ptr(&self, desc: &str, addr: u32) -> Result<(), String> {
        if self.is_in_heap(addr) {
            Ok(())
        } else {
            Err(format!(
                r#"Address {:#08X} ({}) not in process heap"#,
                addr, desc
            ))
        }
    }

    /// Returns `true` if the given address is in the module.
    pub fn is_in_module(&self, addr: u32) -> bool {
        self.mem_layout.module_range.contains_addr(addr)
    }

    /// Like [`is_in_module`], but returns a [`Result`].
    pub fn module_ptr(&self, desc: &str, addr: u32) -> Result<(), String> {
        if self.is_in_module(addr) {
            Ok(())
        } else {
            Err(format!(
                r#"Address {:#08X} ({}) not in executable image"#,
                addr, desc
            ))
        }
    }

    /// Scans the heap for the given pattern.
    ///
    /// if `print` is set to true, prints performance information.
    pub fn scan_heap(&self, siggy: &Arc<dyn ScanPattern>, print: bool) -> Vec<ChunkScanResult> {
        self.scan_blocks(&self.mem_layout.writable_heap, siggy, print)
            .into_iter()
            .filter(ChunkScanResult::has_matches)
            .collect()
    }

    /// Scans the heap for the given pattern, until a match is found for
    /// which the given function returns [`Some`].
    pub fn scan_heap_until<F, U>(
        &self,
        siggy: &Arc<dyn ScanPattern>,
        func: F,
        print: bool,
    ) -> Option<U>
    where
        F: MatchPredicate<U>,
        U: Sync + Send,
    {
        self.scan_blocks_until(&self.mem_layout.writable_heap, siggy, func, print)
    }

    /// Like [`scan_heap`], but with the module.
    pub fn scan_module(&self, siggy: &Arc<dyn ScanPattern>, print: bool) -> Vec<ChunkScanResult> {
        let start = SystemTime::now();
        let scan_results = self
            .mem_layout
            .writable_mod
            .par_iter()
            .map(|(block, data)| (block, siggy.scan_buffer(block.range.start_addr, &data)))
            .map(|(block, matches)| ChunkScanResult {
                matches,
                pattern: BytePattern::new(siggy.value(), siggy.mask()),
                range: block.range,
            })
            .collect();
        let duration = SystemTime::now().duration_since(start).unwrap();

        if print {
            println!("In-memory module search in {} ns", duration.as_nanos());
        }

        scan_results
    }

    /// Like [`scan_heap_until`], but with the module.
    pub fn scan_module_until<F, U>(
        &self,
        siggy: &Arc<dyn ScanPattern>,
        func: F,
        print: bool,
    ) -> Option<U>
    where
        F: MatchPredicate<U>,
        U: Sync + Send,
    {
        let start = SystemTime::now();
        let scan_results = self
            .mem_layout
            .writable_mod
            .par_iter()
            .map(|(block, data)| siggy.scan_buffer(block.range.start_addr, &data))
            .flatten()
            .find_map_any(func);

        let duration = SystemTime::now().duration_since(start).unwrap();

        if print {
            println!("In-memory module search in {} ns", duration.as_nanos());
        }

        scan_results
    }
}

impl Reader for ScannerProcess {
    unsafe fn read_n_bytes(
        &self,
        base_addr: u32,
        buffer: &mut [u8],
        size: usize,
    ) -> std::io::Result<usize> {
        self.o_proc
            .lock()
            .unwrap()
            .read_n_bytes(base_addr, buffer, size)
    }
}
