#![allow(dead_code)]
//! The Aleph Shell.

use std::collections::HashSet;
use std::iter::FromIterator;
use std::sync::{Arc, RwLock};
use std::{f32, u32};

use libkrebs::mem::weak_foreign::ForeignPtr;
use libkrebs::pattern_scan::*;
use libkrebs::vcpp::string::*;

use kreblox;
use kreblox::data_model::*;
use kreblox::Rblx;

use super::mem_inspect::*;

pub fn process_cmd(rblx_arc: &Arc<RwLock<Rblx>>, input: &str) {
    let cmd_words: Vec<&str> = input.trim().split(" ").collect();

    if cmd_words.len() == 0 {
        return;
    }

    let (just_cmd, other) = cmd_words.split_at(1);
    let cmd = just_cmd[0];
    let (flags_vec, args_vec): (Vec<&str>, Vec<&str>) = other
        .into_iter()
        .partition(|arg_str| arg_str.starts_with("--"));
    let stripped_flags_vec = flags_vec.into_iter().map(|flag| &flag[2..]);

    let flags: HashSet<&str> = HashSet::from_iter(stripped_flags_vec.into_iter());
    let args = if flags.contains("usage") {
        &[]
    } else {
        args_vec.as_slice()
    };

    //	println!("{:?} {:?}", args, flags);

    let rblx: &Rblx = &*rblx_arc.read().unwrap();

    match cmd {
        "get_data_model" => match rblx.get_data_model() {
            Ok(data_model) => {
                println!(
                    "DataModel at {:#08X}:\n{:08X?}",
                    data_model.addr,
                    data_model.get_value().unwrap()
                );
            }
            Err(err) => eprintln!("Error getting Data Model: {}", err),
        },
        "find_addr" => match args {
            [arg_addr] => {
                let addr_as_int = u32::from_str_radix(arg_addr, 16);

                match addr_as_int {
                    Ok(addr) => {
                        find_addr(rblx, addr, flags.contains("mod"), flags.contains("print"))
                    }
                    Err(_) => eprintln!("Invalid Address"),
                }
            }
            _ => println!("Usage: find_addr addr [--mod] [--print]"),
        },
        "find_str" => {
            if flags.contains("usage") {
                println!("Usage: find_str str [--mod] [--print]")
            } else {
                let strinb = args.join(" ");

                find_str(
                    rblx,
                    &strinb,
                    flags.contains("mod"),
                    flags.contains("print"),
                )
            }
        }
        "find_cpp_str" => {
            if flags.contains("usage") {
                println!("Usage: find_cpp_str str [--mod] [--print]")
            } else {
                let strinb = args.join(" ");

                find_cpp_str(
                    rblx,
                    &strinb,
                    flags.contains("mod"),
                    flags.contains("print"),
                )
            }
        }
        "find_vec3" => match args {
            [s_x, s_y, s_z] => {
                println!("({}, {}, {})", s_x, s_y, s_z);
                let (r_x, r_y, r_z) = (s_x.parse::<f32>(), s_y.parse::<f32>(), s_z.parse::<f32>());

                match (r_x, r_y, r_z) {
                    (Ok(x), Ok(y), Ok(z)) => {
                        let rblx_vec = RblxVector3::new(x, y, z);
                        find_vec3(rblx, rblx_vec)
                    }
                    _ => eprintln!("Invalid Arguments"),
                }
            }
            _ => println!("Usage: find_vec3 x y z [--print]"),
        },
        "inspect" => match args {
            [arg_addr, arg_bytes] => {
                let addr_as_int = u32::from_str_radix(arg_addr, 16);
                let bytes_as_int = u32::from_str_radix(arg_bytes, 16);

                match (addr_as_int, bytes_as_int) {
                    (Ok(addr), Ok(num_bytes)) => hex_dump(rblx, addr, num_bytes as usize),
                    _ => eprintln!("Invalid Arguments"),
                }
            }
            _ => println!("Usage: inspect addr num_bytes"),
        },
        "inspect_inst" => match args {
            [arg_addr] => {
                let addr_as_int = u32::from_str_radix(arg_addr, 16);

                match addr_as_int {
                    Ok(addr) => {
                        print_instance(rblx, addr);
                        if flags.contains("children") {
                            print_children(rblx, addr);
                        }
                    }
                    _ => eprintln!("Invalid Arguments"),
                }
            }
            _ => println!("Usage: inspect_inst addr [--children]"),
        },
        "inspect_class" => match args {
            [arg_addr] => {
                let addr_as_int = u32::from_str_radix(arg_addr, 16);

                match addr_as_int {
                    Ok(addr) => {
                        print_class(rblx, addr);
                        if flags.contains("props") {
                            print_props(rblx, addr);
                        }
                    }
                    _ => eprintln!("Invalid Arguments"),
                }
            }
            _ => println!("Usage: inspect_class addr [--props]"),
        },
        "screen_plrs" => match args {
            [plrs_arg, cam_arg] => {
                let plrs_as_int = u32::from_str_radix(plrs_arg, 16);
                let cam_as_int = u32::from_str_radix(cam_arg, 16);

                match (plrs_as_int, cam_as_int) {
                    (Ok(plrs_addr), Ok(cam_addr)) => {
                        let r_plr_list = rblx.create_rblx_value(plrs_addr).get_players();

                        match r_plr_list {
                            Ok(plr_list) => {
                                let r_plrs = crate::esp::fetcher::get_players_info(
                                    &plr_list,
                                    &rblx.create_rblx_value(cam_addr),
                                );

                                match r_plrs {
                                    Ok(plrs) => plrs.iter().for_each(|plr| println!("{}", plr)),
                                    Err(err_msg) => eprintln!("Error getting players: {}", err_msg),
                                }
                            }
                            Err(_) => eprintln!("Error getting player list"),
                        }
                    }
                    _ => eprintln!("Invalid Arguments"),
                }
            }
            _ => println!("Usage: screen_plrs plrs_addr cam_addr"),
        },
        _ => eprintln!("Unknown Command"),
    }
}

pub fn find_addr(rblx: &Rblx, addr: u32, module: bool, print: bool) {
    let pattern: Arc<dyn ScanPattern> = Arc::new(Simd32Pattern::from(
        primitive_pattern!(addr) + ignore_bytes!(28),
    ));

    let scan = if module {
        rblx.get_proc().scan_module(&pattern, print)
    } else {
        rblx.get_proc().scan_heap(&pattern, print)
    };

    print_scan(&scan[..]);
}

pub fn find_cpp_str(rblx: &Rblx, strinb: &str, module: bool, print: bool) {
    if strinb.len() > 1 && strinb.len() < 16 {
        let pattern: Arc<dyn ScanPattern> = Arc::new(Simd32Pattern::from(
            str_to_pattern(strinb) + ignore_bytes!(8),
        ));

        let scan = if module {
            rblx.get_proc().scan_module(&pattern, print)
        } else {
            rblx.get_proc().scan_heap(&pattern, print)
        };

        print_scan(&scan[..]);
    } else {
        eprintln!("Invalid Length");
    }
}

pub fn find_str(rblx: &Rblx, strinb: &str, module: bool, print: bool) {
    if strinb.len() > 1 {
        let pattern: Arc<dyn ScanPattern> = Arc::new(str_pattern!(strinb));

        let scan = if module {
            rblx.get_proc().scan_module(&pattern, print)
        } else {
            rblx.get_proc().scan_heap(&pattern, print)
        };

        print_scan(&scan[..]);
    } else {
        eprintln!("Invalid Length");
    }
}

pub fn find_vec3(rblx: &Rblx, vec3: RblxVector3) {
    let rblx_vec_siggy: Arc<dyn ScanPattern> =
        Arc::new(Simd32Pattern::from(primitive_pattern!(vec3)));

    let scan = rblx.get_proc().scan_heap(&rblx_vec_siggy, false);
    print_scan(&scan[..]);
}
