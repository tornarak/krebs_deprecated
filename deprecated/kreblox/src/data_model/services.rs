use libkrebs::mem::weak_foreign::{DeepVerifiable, Verifiable};
use libkrebs::vcpp::vector::CppVector;

use super::helpers::*;
use super::instance::{ChildEntry, _Instance};
use super::*;

/// size 0x54, probably bigger
#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _DataModel {
    pub inst: _Instance,
    /// 0x48
    pub services: CppVector<ChildEntry>,
}

impl Verifiable for _DataModel {
    fn verify_shallow(&self) -> Result<(), String> {
        self.inst.verify_shallow()?;
        self.services.verify_shallow()?;

        Ok(())
    }
}

impl DeepVerifiable<ScannerProcess> for _DataModel {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        self.inst.verify_deep(rblx, addr)?;
        self.services.verify_deep(rblx, addr)?;

        rblx.heap_ptr("Services Vector Backing Array", self.services.first_addr)?;

        Ok(())
    }
}

impl DataModel {
    pub fn get_services(&self) -> Result<Vec<Instance>, String> {
        Ok(self
            .get_value()?
            .services
            .to_vec(&*self.get_rblx())?
            .iter()
            .filter_map(|child| {
                if child.addr != 0 {
                    Some(self.extend(child.addr))
                } else {
                    None
                }
            })
            .collect())
    }

    pub fn get_service(&self, service_name: &str) -> Result<Instance, String> {
        self.get_services()?
            .into_iter()
            .find(|s| {
                let name = s.get_name();
                name.is_ok() && name.unwrap() == service_name
            })
            .ok_or(String::from("Service not Found"))
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _Players {
    // 0x00 - 0x48
    pub inst: _Instance,
    _unk: [u32; 18],
    _unk1: [u32; 7],
    pub plrs_vec_addr: u32,
    _unk2: [u32; 6],
    pub local_plr_addr: u32,
}

impl Verifiable for _Players {
    fn verify_shallow(&self) -> Result<(), String> {
        self.inst.verify_shallow()?;

        non_null("Players Vector Address", self.plrs_vec_addr)?;
        non_null("LocalPlayer Address", self.local_plr_addr)?;

        Ok(())
    }
}

impl DeepVerifiable<ScannerProcess> for _Players {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        self.inst.verify_deep(rblx, addr)?;

        rblx.heap_ptr("Players Vector Address", self.plrs_vec_addr)?;
        rblx.heap_ptr("LocalPlayer Address", self.local_plr_addr)?;

        Ok(())
    }
}

impl Players {
    pub fn get_players(&self) -> Result<Vec<Player>, String> {
        let plrs_vec_addr: u32 = self.get_value()?.plrs_vec_addr;

        Ok(self
            .get_rblx()
            .get_vector::<ChildEntry>(plrs_vec_addr)?
            .into_iter()
            .map(|plr_entry| self.extend(plr_entry.addr))
            .collect())
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct _Player {
    // 0x00 - 0x44
    pub inst: _Instance,
    // 0x48 - 0x58
    _unk4: [u32; 4],
    // 0x58
    pub character_addr: u32,
}

impl Player {
    pub fn get_character(&self) -> Result<Instance, String> {
        Ok(self.extend(self.get_value()?.character_addr))
    }
}

impl Verifiable for _Player {
    fn verify_shallow(&self) -> Result<(), String> {
        self.inst.verify_shallow()?;

        Ok(())
    }
}

impl DeepVerifiable<ScannerProcess> for _Player {
    fn verify_deep(&self, rblx: &ScannerProcess, addr: u32) -> Result<(), String> {
        self.inst.verify_deep(rblx, addr)?;

        if self.character_addr != 0 {
            rblx.heap_ptr("Character Address", self.character_addr)?;
        }

        Ok(())
    }
}
