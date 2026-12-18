use libkrebs::mem::region::Region;
use libkrebs::mem::{region, AddressRange, ProcMap, Reader};
use libkrebs::win::process::*;

pub struct MemoryLayout {
    pub module_range: AddressRange,
    pub writable_mod: Vec<(Region, Vec<u8>)>,
    pub writable_heap: Vec<Region>,
}

fn writable(region: &&Region) -> bool {
    region.mem_type == region::MemType::PRIVATE
    && region.state == region::State::COMMITTED
    && region.perms.contains(region::Perms::READ | region::Perms::WRITE)
    // I REPEAT: DO NOT TOUCH THE MOTHERFUCKING GUARD PAGES
    && !region.perms.contains(region::Perms::GUARD | region::Perms::NOPE)
}

impl MemoryLayout {
    pub fn new(o_proc: &OpenedProcess) -> Result<MemoryLayout, String> {
        let regions = Region::merge(&try_or_string!(o_proc.get_regions()));

        let committed_blocks: Vec<Region> = regions
            .into_iter()
            .filter(|region| region.state == region::State::COMMITTED)
            .collect();

        let modules = try_or_string!(o_proc.get_modules());

        assert!(modules.len() > 0, "No modules returned. What the fuck?");

        // The executable is almost always the first module in memory.
        // I have yet to see a memory map that contradicts this.
        let module_range = modules
            .iter()
            .min_by_key(|module| module.range)
            .unwrap()
            .range;

        // println!("{:?}", module_range);

        // Only the writable parts of the module are relevant. Everything else is VM'd anyway.
        // When given the choice, scan 3 MB of module instead of 200 MB of heap.
        let writable_mod_blocks: Vec<Region> = committed_blocks
            .iter()
            .filter(writable)
            .map(|x| *x)
            .collect();

        let writable_mod = writable_mod_blocks
            .into_iter()
            .filter_map(|block| {
                let mut buf: Vec<u8> = vec![0x00; block.range.size() as usize];
                o_proc
                    .read_range(block.range, &mut buf)
                    .map(|_bytes_read| (block, buf))
                    .ok()
            })
            .collect();

        // Next we want to search all writable memory.
        // Using VirtualProtect is intrusive and removes relevant information
        // (the protection / partitioning of a given block can actually tell us a lot!)
        let writable_heap = committed_blocks
            .iter()
            .filter(writable)
            .map(|x| *x)
            .collect();

        Ok(MemoryLayout {
            module_range,
            writable_heap,
            writable_mod,
        })
    }
}
