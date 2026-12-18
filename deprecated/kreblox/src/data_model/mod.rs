//! Rust data structures and foreign pointers that map directly
//! to objects in the Roblox data model.
//!
//! Contained within is some of the worst borrow-checker abuse
//! ever committed by mankind. I apologize in advance - to God.

mod helpers;

pub mod camera;
pub mod cframe;
pub mod class_info;
pub mod instance;
pub mod services;

pub use cframe::{CFrame, RblxVector3};

use camera::*;
use class_info::*;
use instance::*;
use services::*;

use std::marker::PhantomData;
use std::sync::{Arc, RwLock};

use libkrebs::mem::weak_foreign::{DeepVerifiable, ForeignPtr};

use super::process::ScannerProcess;

#[derive(Clone)]
pub struct RblxValue<T: Copy + Clone + Send + Sync> {
    rblx: Arc<RwLock<ScannerProcess>>,
    pub addr: u32,
    // she ran out of nature
    phantom: PhantomData<*const T>,
}

unsafe impl<T: Copy + Clone + Send + Sync> Send for RblxValue<T> {}
unsafe impl<T: Copy + Clone + Send + Sync> Sync for RblxValue<T> {}

impl<T: Copy + Clone + Send + Sync> RblxValue<T> {
    pub fn new(rblx: Arc<RwLock<ScannerProcess>>, addr: u32) -> Self {
        Self {
            rblx,
            addr,
            phantom: PhantomData,
        }
    }

    pub fn get_rblx(&self) -> std::sync::RwLockReadGuard<ScannerProcess> {
        self.rblx.read().unwrap()
    }

    pub fn extend<U: Copy + Clone + Send + Sync>(&self, addr: u32) -> RblxValue<U> {
        RblxValue::new(self.rblx.clone(), addr)
    }

    pub fn from_instance(inst: Instance) -> Self {
        Self::new(inst.rblx.clone(), inst.addr)
    }

    pub fn as_instance(self) -> RblxValue<_Instance> {
        RblxValue::<_Instance> {
            rblx: self.rblx,
            addr: self.addr,
            phantom: PhantomData,
        }
    }
}

impl<T: Copy + Clone + Send + Sync + DeepVerifiable<ScannerProcess>> ForeignPtr<T, ScannerProcess>
    for RblxValue<T>
{
    fn get_value(&self) -> Result<T, String> {
        if self.addr == 0 {
            return Err(String::from("Attempt to access null pointer"));
        }
        T::from_addr(&*self.rblx.read().unwrap(), self.addr)
            .map_err(|err_msg| format!("error accessing address {:#08X}: {}", self.addr, err_msg))
    }
}

pub type Instance = RblxValue<_Instance>;
pub type DataModel = RblxValue<_DataModel>;
pub type Part = RblxValue<_Part>;
pub type Player = RblxValue<_Player>;
pub type Players = RblxValue<_Players>;
pub type Camera = RblxValue<_Camera>;

pub type ClassInfo = RblxValue<_ClassInfo>;
pub type Property = RblxValue<_Property>;
