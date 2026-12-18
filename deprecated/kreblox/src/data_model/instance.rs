use libkrebs::mem::weak_foreign::{DeepVerifiable, ForeignPtr, Verifiable};

use super::helpers::*;
use super::*;

/// size 0x48
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _Instance {
    /// 0x00
    pub vftable: u32,
    /// 0x04
    pub this_ptr: u32,
    /// 0x08 (dunno if this is actually its function, just speculation)
    pub alloc_base: u32,
    /// 0x0C
    pub class_info_addr: u32,
    /// 0x10 - 0x28
    _unk: [u32; 6],
    /// 0x28
    pub name_addr: u32,
    /// 0x2C
    pub children_vec_addr: u32,
    /// 0x30
    _unk1: [u32; 1],
    /// 0x34
    pub parent_addr: u32,
    /// 0x38 - 0x48
    _unk2: [u32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct ChildEntry {
    pub addr: u32,
    pub alloc_base: u32,
}

impl Instance {
    fn get_children_vector_addr(&self) -> Result<Option<u32>, String> {
        let vec_addr = self.get_value()?.children_vec_addr;

        Ok(match vec_addr {
            0 => None,
            _ => Some(vec_addr),
        })
    }

    pub fn get_children(&self) -> Result<Vec<Instance>, String> {
        let children_addr = self.get_children_vector_addr()?;

        children_addr.map_or(Ok(vec![]), |addr| {
            Ok(self
                .get_rblx()
                .get_vector::<ChildEntry>(addr)?
                .into_iter()
                .map(|child_entry| self.extend(child_entry.addr))
                .collect())
        })
    }

    pub fn find_first_child(&self, name: &str) -> Result<Option<Instance>, String> {
        Ok(self.get_children()?.into_iter().find(|child| {
            let child_name = child.get_name();
            child_name.is_ok() && (child_name.unwrap() == name)
        }))
    }

    pub fn find_first_child_of_class(&self, class_name: &str) -> Result<Option<Instance>, String> {
        Ok(self.get_children()?.into_iter().find(|child| {
            let child_class_name = child.get_class_name();
            child_class_name.is_ok() && (child_class_name.unwrap() == class_name)
        }))
    }

    pub fn get_parent(&self) -> Result<Option<Instance>, String> {
        let parent_addr = self.get_value()?.parent_addr;

        if parent_addr != 0 {
            Ok(Some(self.extend(parent_addr)))
        } else {
            Ok(None)
        }
    }

    pub fn get_name(&self) -> Result<String, String> {
        self.get_rblx().get_string(self.get_value()?.name_addr)
    }

    fn get_class(&self) -> Result<ClassInfo, String> {
        Ok(self.extend(self.get_value()?.class_info_addr))
    }

    pub fn get_class_name(&self) -> Result<String, String> {
        self.get_class()?.get_name()
    }
}

impl Verifiable for _Instance {
    fn verify_shallow(&self) -> Result<(), String> {
        non_null("Instance vftable", self.vftable)?;
        non_null("Name Address", self.name_addr)?;
        non_null("This pointer (yes, really)", self.this_ptr)?;

        if self.this_ptr <= self.vftable {
            Err(String::from("This ptr is less than vftable"))
        } else {
            Ok(())
        }
    }
}

impl DeepVerifiable<ScannerProcess> for _Instance {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        rblx.module_ptr("Instance Vftable", self.vftable)?;
        rblx.heap_ptr("This Pointer", self.this_ptr)?;

        if self.children_vec_addr != 0 {
            rblx.heap_ptr("Children Vector", self.children_vec_addr)?;
        }

        if addr != self.this_ptr {
            Err(format!("Hypothetical Instance at {:#08X} Does not contain this pointer (yes, the devs are that fucking stupid)", addr))
        } else {
            Ok(())
        }
    }
}

// size 0x9C
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _Part {
    // 0x00 - 0x48
    pub inst: _Instance,
    // 0x48 - 0x98
    _unk: [u32; 20],
    // 0x98 - 0xA0
    _unk2: [u32; 2],
    // 0xA0
    pub pos_info_addr: u32,
}

impl Verifiable for _Part {
    fn verify_shallow(&self) -> Result<(), String> {
        self.inst.verify_shallow()?;

        if self.pos_info_addr == 0 {
            Err(String::from("No Position"))
        } else {
            Ok(())
        }
    }
}

impl DeepVerifiable<ScannerProcess> for _Part {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        self.inst.verify_deep(rblx, addr)?;
        rblx.heap_ptr("Position Info Address", self.pos_info_addr)?;

        Ok(())
    }
}

impl Part {
    pub fn get_position(&self) -> Result<RblxVector3, String> {
        let pos_ptr: RblxValue<PositionInfo> = self.extend(self.get_value()?.pos_info_addr);
        let val = pos_ptr.get_value()?;
        Ok(val.position)
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct PositionInfo {
    // 0x00 - 0x78
    _unk: [u32; 30],
    // 0x78 - 0xF0
    _unk2: [u32; 30],
    // 0xF0 - 0x130
    _unk3: [f32; 16],
    // 0x130
    position: RblxVector3,
}

impl Verifiable for PositionInfo {
    // todo
    fn verify_shallow(&self) -> Result<(), String> {
        Ok(())
    }
}

impl DeepVerifiable<ScannerProcess> for PositionInfo {
    // todo
    fn verify_deep(&self, _rblx: &ScannerProcess, _addr: u32) -> Result<(), String> {
        Ok(())
    }
}
