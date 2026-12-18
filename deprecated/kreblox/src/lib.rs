//! libkrebs extension for working with ROBLOX. Allows you to find vftables and metadata
//! for all entries in the data model. Does not ever intend to provide a Lua executor.
//!
//! # Example
//!
//! ```no_run
//! use kreblox::*;
//! use kreblox::instance::*;
//!
//! fn main() -> Result<(), String> {
//!     let rblx_proc = Rblx::new()
//!         .expect("Unable to find a Roblox Process");
//!
//!     let r_data_model : Result<DataModel, String> = rblx_proc.get_data_model();
//!
//!     if r_data_model.is_ok() {
//!         let data_model = r_data_model.unwrap();
//!         println!("{:08X}", data_model.addr);
//!
//!         println!("datamodel {:X?}", data_model.get_value().unwrap());
//!
//!         let data_model = rblx.get_data_model()
//!             .expect("DataModel Not Found");
//!
//!         let workspace = data_model.get_service("Workspace")
//!             .expect("Workspace Not Found");
//!
//!         let players = Players::from_instance(data_model.get_service("Players")
//!             .expect("Players Not Found"));
//!
//!         let camera = Camera::from_instance(i_workspace.find_first_child_of_class("Camera").unwrap().unwrap());
//!
//!         println!("players {:X?}", players.get_value()?);
//!         println!("camera {:X?}", camera.get_value()?);
//!     } else {
//!         println!("Error: DataModel not found");
//!     }
//!
//!     Err(String::from("This was too Epic"))
//! }
//! ```

#[macro_use]
extern crate libkrebs;

pub mod data_model;
mod process;
pub use process::{Rblx, ScannerProcess};
