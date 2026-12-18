use libkrebs::mem::weak_foreign::{DeepVerifiable, Verifiable};
use libkrebs::vcpp::vector::CppVector;

use super::helpers::*;
use super::*;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _Property {
    pub vftable: u32,
    pub name_addr: u32,
    pub name_alloc_base: u32,
}

impl Verifiable for _Property {
    fn verify_shallow(&self) -> Result<(), String> {
        non_null("Name Address", self.name_addr)?;
        non_null("Name Base Address", self.name_alloc_base)?;
        non_null("Class Info Vftable", self.vftable)?;

        if self.name_alloc_base >= self.name_addr {
            Err(String::from("Base comes after string address"))
        } else if self.name_addr <= self.vftable {
            Err(String::from("Name comes before vftable"))
        } else {
            Ok(())
        }
    }
}

impl DeepVerifiable<ScannerProcess> for _Property {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        rblx.module_ptr("Own Address", addr)?;
        rblx.module_ptr("Class Info Vftable", self.vftable)?;

        rblx.heap_ptr("Name Address", self.name_addr)?;
        rblx.heap_ptr("Name Base Address", self.name_alloc_base)?;

        Ok(())
    }
}

impl Property {
    pub fn get_name(&self) -> Result<String, String> {
        self.get_rblx().get_string(self.get_value()?.name_addr)
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _ClassInfo {
    // 0x00
    pub vftable: u32,
    // 0x04
    pub name_addr: u32,
    // 0x08
    pub name_alloc_base: u32,
    // 0x0C - 0x18
    _unk: [u32; 3],
    // 0x18
    pub props: CppVector<u32>,
    // 0x24
    pub props1: CppVector<u32>,
    // 0x30 - 0x48
    _unk1: [u32; 6],
    // 0x48 (parent offset by 0x18)
    pub parent_addr: u32,
}

impl ClassInfo {
    pub fn get_name(&self) -> Result<String, String> {
        self.get_rblx().get_string(self.get_value()?.name_addr)
    }

    pub fn get_parent(&self) -> Result<Option<ClassInfo>, String> {
        match self.get_value()?.parent_addr {
            0 => Ok(None),
            parent_addr_but_offset => Ok(Some(self.extend(parent_addr_but_offset - 0x18))),
        }
    }

    fn get_props_vec(&self) -> Result<Vec<Property>, String> {
        Ok(self
            .get_value()?
            .props
            .to_vec(&*self.get_rblx())?
            .iter()
            .map(|child| self.extend(*child))
            .collect())
    }

    pub fn get_props(&self) -> Result<Vec<Property>, String> {
        Ok(self
            .get_props_vec()?
            .into_iter()
            .filter(|prop| prop.is_valid())
            .collect())
    }
}

impl Verifiable for _ClassInfo {
    fn verify_shallow(&self) -> Result<(), String> {
        //		println!("{:#08X?}", self);
        self.props.verify_shallow()?;

        if self.name_addr == 0 {
            Err(String::from("No Name"))
        //		} else if self.name_alloc_base >= self.name_addr {
        //			Err(String::from("Invalid Base"))
        } else if self.vftable == 0 || self.name_addr <= self.vftable {
            Err(String::from("Invalid vftable"))
        } else {
            Ok(())
        }
    }
}

impl DeepVerifiable<ScannerProcess> for _ClassInfo {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        if !rblx.is_in_module(addr) {
            Err(String::from("Not in module"))
        } else if !rblx.is_in_module(self.vftable) {
            Err(String::from("Vftable not in module"))
        } else if !rblx.is_in_heap(self.name_addr) {
            Err(String::from("Name not in heap"))
        } else {
            Ok(())
        }
    }
}
