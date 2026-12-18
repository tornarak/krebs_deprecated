#![allow(dead_code)]

use std::{f32, u32};

use libkrebs::mem::Reader;
use libkrebs::pattern_scan::*;

use kreblox;
use kreblox::data_model::*;
use kreblox::Rblx;

macro_rules! inst_format_str {
    () => {
        "{:<20} | {:<20} | [{:#08X}]"
    };
}

fn is_printable(chr: u8) -> bool {
    chr.is_ascii_graphic() || chr == b' '
}

pub fn hex_dump(rblx_arc: &Rblx, addr: u32, num_bytes: usize) {
    let rblx = rblx_arc.get_proc();
    let mut buf = vec![0x00; num_bytes as usize];

    match rblx.read_to_buffer(addr, &mut buf[..]) {
        Ok(_num_bytes) => {
            let buf_str = buf
                .windows(4)
                .step_by(4)
                .enumerate()
                .map(|(i, x)| {
                    let mut tags: Vec<String> = vec![];

                    let bytes_as_float: f32 = unsafe { *(x.as_ptr() as *const f32) };
                    let abs_float = f32::abs(bytes_as_float);

                    if abs_float > 0.05 && abs_float < 100000.0 {
                        tags.push(format!("float {:.3}", bytes_as_float))
                    };

                    let bytes_as_addr: u32 = unsafe { *(x.as_ptr() as *const u32) };

                    if rblx.is_in_heap(bytes_as_addr) {
                        tags.push(String::from("heap address"))
                    } else if rblx.is_in_module(bytes_as_addr) {
                        tags.push(String::from("module address"))
                    } else if bytes_as_addr > 1 && bytes_as_addr < 10000 {
                        tags.push(format!("int {}", bytes_as_addr))
                    };

                    let byte_str = x
                        .iter()
                        .map(|y| format!("{:02X}", y))
                        .collect::<Vec<String>>()
                        .join(" ");

                    let char_str = x
                        .iter()
                        .map(|y| {
                            format!(
                                "{}",
                                if is_printable(*y) {
                                    char::from(*y)
                                } else {
                                    '.'
                                }
                            )
                        })
                        .collect::<Vec<String>>()
                        .join("");

                    (i, byte_str, char_str, tags)
                })
                .map(|(i, byte_str, char_str, tags)| {
                    format!(
                        "{:#04X} ({:04X})\t{}\t{}\t[{}]",
                        addr + (4 * i as u32),
                        4 * i,
                        byte_str,
                        char_str,
                        tags.join(", ")
                    )
                })
                .collect::<Vec<String>>()
                .join("\n");
            println!("{}", buf_str);
        }
        Err(err_msg) => eprintln!("Read Error: {}", err_msg),
    }
}

pub fn print_cpp_str(rblx: &Rblx, addr: u32) {
    let cpp_str = rblx.get_proc().get_string(addr);

    match cpp_str {
        Ok(strinb) => println!("{}", strinb),
        Err(err_msg) => eprintln!("Error getting string: {}", err_msg),
    }
}

pub fn print_instance(rblx: &Rblx, addr: u32) {
    let inst: Instance = rblx.create_rblx_value(addr);
    let inst_name = inst.get_name();
    let inst_class_name = inst.get_class_name();

    match (inst_name, inst_class_name) {
        (Ok(name), Ok(class_name)) => println!(inst_format_str!(), class_name, name, addr),
        (Err(name_err), _) => eprintln!("ERROR GETTING NAME: {}", name_err),
        (Ok(name), Err(class_err)) => {
            eprintln!("ERROR GETTING CLASS OF \"{}\": {}", name, class_err)
        }
    }
}

pub fn print_children(rblx: &Rblx, addr: u32) {
    let inst: Instance = rblx.create_rblx_value(addr);
    let inst_children = inst.get_children();

    match inst_children {
        Ok(children_vec) => match children_vec.len() {
            0 => println!("No children"),
            _ => {
                println!("Children:");
                println!(inst_format_str!(), "Class", "Name", 0x10CA7ED);
                children_vec
                    .iter()
                    .for_each(|inst| print_instance(rblx, inst.addr))
            }
        },
        Err(err_msg) => eprintln!("ERROR: {}", err_msg),
    }
}

pub fn print_class(rblx: &Rblx, addr: u32) {
    let class_info: ClassInfo = rblx.create_rblx_value(addr);
    let r_class_name = class_info.get_name();
    let r_class_parent = class_info.get_parent();

    match (r_class_name, r_class_parent) {
        (Ok(class_name), Ok(class_parent)) => match class_parent {
            Some(parent) => {
                println!("Parent Address: {:#08X}", parent.addr);
                let parent_name = parent.get_name();
                match parent_name {
                    Ok(parent_name) => println!("Class {} : {}", class_name, parent_name),
                    Err(parent_name_err) => {
                        eprintln!("Error getting class parent name: {}", parent_name_err)
                    }
                }
            }
            None => println!("Root Class {}", class_name),
        },
        (Err(class_name_err), _) => eprintln!("Error getting class name: {}", class_name_err),
        (_, Err(class_parent_err)) => eprintln!("Error getting class parent: {}", class_parent_err),
    }
}

pub fn print_property(rblx: &Rblx, addr: u32) {
    let prop: Property = rblx.create_rblx_value(addr);
    let prop_name = prop.get_name();

    match prop_name {
        Ok(name) => println!("Property \"{}\" [{:#08X}]", name, addr),
        Err(name_err) => eprintln!("ERROR GETTING NAME: {}", name_err),
    }
}

pub fn print_props(rblx: &Rblx, addr: u32) {
    let info: ClassInfo = rblx.create_rblx_value(addr);
    let r_props = info.get_props();

    match r_props {
        Ok(props_vec) => props_vec
            .iter()
            .for_each(|prop| print_property(rblx, prop.addr)),
        Err(err_msg) => eprintln!("Error getting properties: {}", err_msg),
    }
}

pub fn print_scan(results: &[ChunkScanResult]) {
    println!(
        "{:#?}",
        results
            .iter()
            .map(|x| x.matches.clone())
            .flatten()
            .collect::<Vec<ScanMatch>>()
    )
}
