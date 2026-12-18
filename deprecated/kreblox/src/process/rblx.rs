use std::sync::{Arc, RwLock};

use libkrebs::mem::weak_foreign::ForeignPtr;
use libkrebs::pattern_scan::*;
use libkrebs::vcpp::string::str_to_pattern;
use libkrebs::win::process::fetch::{get_hwnd_by_name, get_pid_from_hwnd};

use super::*;
use crate::data_model::*;

// Hopefully this won't change
const RBLX_WIN_NAME: &str = "Roblox";

// 1 MB
const MAX_READ_SIZE: usize = 1 * 1024 * 1024;

pub struct Rblx {
    pub process: Arc<RwLock<ScannerProcess>>,
}

impl Rblx {
    pub fn new() -> Result<Self, String> {
        let opt_hwnd = try_or_string!(get_hwnd_by_name(RBLX_WIN_NAME));

        match opt_hwnd {
            Some(hwnd) => {
                let opt_pid = get_pid_from_hwnd(hwnd);
                match opt_pid {
                    Some(pid) => {
                        let rblx_proc = ScannerProcess::new(pid, MAX_READ_SIZE)?;

                        Ok(Self {
                            process: Arc::new(RwLock::new(rblx_proc)),
                        })
                    }
                    None => Err(String::from("Something weird is going on")),
                }
            }
            None => Err(format!("Window \"{}\" not found", RBLX_WIN_NAME)),
        }
    }

    pub fn get_proc(&self) -> std::sync::RwLockReadGuard<ScannerProcess> {
        self.process.read().unwrap()
    }

    fn get_mut_proc(&mut self) -> std::sync::RwLockWriteGuard<ScannerProcess> {
        self.process.write().unwrap()
    }

    pub fn create_rblx_value<T: Copy + Clone + Send + Sync>(&self, addr: u32) -> RblxValue<T> {
        RblxValue::new(self.process.clone(), addr)
    }

    // won't work for long strings just yet
    pub fn get_class_info(&self, class_name: &str) -> Result<ClassInfo, String> {
        let str_pattern: Arc<dyn ScanPattern> =
            Arc::new(Simd32Pattern::from(str_to_pattern(class_name)));

        let opt_class_info: Option<ClassInfo> = self.get_proc().scan_heap_until(
            &str_pattern,
            |scan_match: ScanMatch| {
                println!(
                    r#"Scanning module for string "{}" at {:#08X}"#,
                    class_name, scan_match.addr
                );
                let str_addr_pattern: Arc<dyn ScanPattern> =
                    Arc::new(Simd32Pattern::from(primitive_pattern!(scan_match.addr)));

                self.get_proc().scan_module_until(
                    &str_addr_pattern,
                    |scan_match: ScanMatch| {
                        let base = scan_match.addr - 0x04;
                        println!(r#"Found potential ClassInfo at {:#08X}"#, base);
                        let class_info: ClassInfo = self.create_rblx_value(base);

                        match class_info.get_value() {
                            Ok(info) => {
                                println!("Valid ClassInfo at {:#08X}: {:#08X?}", base, info);
                                Some(class_info)
                            }
                            Err(err_msg) => {
                                eprintln!(
                                    "Potential ClassInfo at {:#08X} invalid: {}",
                                    base, err_msg
                                );
                                None
                            }
                        }
                    },
                    false,
                )
            },
            false,
        );

        match opt_class_info {
            None => Err(String::from("No ClassInfo structs found")),
            Some(class_info) => Ok(class_info),
        }
    }

    pub fn get_class_descendants(
        &self,
        class: &ClassInfo,
        recursive: bool,
    ) -> Result<Vec<ClassInfo>, String> {
        let siggy = class.addr + 0x18;
        let pattern: Arc<dyn ScanPattern> =
            Arc::new(Simd32Pattern::from(primitive_pattern!(siggy)));

        println!(
            "Scanning for descendants of class \"{}\"",
            class.get_name()?
        );

        let children: Vec<ClassInfo> = self
            .get_proc()
            .scan_module(&pattern, true)
            .into_iter()
            .map(|x| x.matches)
            .flatten()
            .map(|x| self.create_rblx_value(x.addr - 0x48))
            .filter(ClassInfo::is_valid)
            .collect();

        println!("Found {} children", children.len());

        if recursive {
            let descendants = children
                .clone()
                .into_iter()
                .filter_map(|child| self.get_class_descendants(&child, true).ok())
                .flatten();

            Ok(children.into_iter().chain(descendants).collect())
        } else {
            Ok(children)
        }
    }

    pub fn get_instances_of_class<T: Copy + Clone + Send + Sync>(
        &self,
        class_info: &ClassInfo,
    ) -> Result<Vec<RblxValue<T>>, String> {
        let ci_addr_pattern: Arc<dyn ScanPattern> =
            Arc::new(Simd32Pattern::from(primitive_pattern!(class_info.addr)));

        let potential_instance_addresses: Vec<u32> = self
            .get_proc()
            .scan_heap(&ci_addr_pattern, false)
            .into_iter()
            .map(|x| x.matches)
            .flatten()
            .map(|x| x.addr - 0x0C)
            .collect();

        let potential_instances: Vec<RblxValue<T>> = potential_instance_addresses
            .into_iter()
            .map(|addr| self.create_rblx_value(addr))
            .filter_map(|inst| match inst.get_value() {
                Ok(_inst) => {
                    println!("{:?}", _inst);
                    Some(RblxValue::from_instance(inst))
                }
                Err(err_msg) => {
                    eprintln!("Instance Error {}", err_msg);
                    None
                }
            })
            .collect();

        Ok(potential_instances)
    }

    pub fn get_first_instance_of_class<T: Copy + Clone + Send + Sync>(
        &self,
        class_info: &ClassInfo,
    ) -> Option<RblxValue<T>> {
        let ci_addr_pattern: Arc<dyn ScanPattern> =
            Arc::new(Simd32Pattern::from(primitive_pattern!(class_info.addr)));

        self.get_proc().scan_heap_until(
            &ci_addr_pattern,
            |scan_match: ScanMatch| {
                let base = scan_match.addr - 0x0C;
                println!(r#"Found potential Instance at {:#08X}"#, base);
                let inst_p = self.create_rblx_value(base);

                match inst_p.get_value() {
                    Ok(inst) => {
                        println!("Valid Instance at {:#08X}: {:#08X?}", base, inst);
                        Some(RblxValue::from_instance(inst_p))
                    }
                    Err(err_msg) => {
                        eprintln!("Potential Instance at {:#08X} invalid: {}", base, err_msg);
                        None
                    }
                }
            },
            false,
        )
    }

    pub fn get_singleton<T: Copy + Clone + Send + Sync>(
        &self,
        class_info: &ClassInfo,
    ) -> Result<RblxValue<T>, String> {
        self.get_first_instance_of_class(class_info)
            .ok_or(String::from("Singleton not Found"))
    }

    pub fn get_data_model(&self) -> Result<DataModel, String> {
        self.get_singleton(&self.get_class_info("DataModel")?)
    }

    pub fn refresh(&mut self) -> Result<(), String> {
        self.get_mut_proc().refresh_layout()
    }
}
