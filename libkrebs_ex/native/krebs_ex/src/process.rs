use libkrebs::win::process::fetch::ProcessInfo;

#[nif]
pub fn get_pid(p_name: &str) -> Option<u32> {
    ProcessInfo::from_window_name(p_name)
        .map(|o_info| o_info.map(|info| info.pid))
        .unwrap_or(None)
}
