use std::fmt;
use std::fmt::Display;

bitflags! {
    pub struct ProcessPerms : u32 {
        const PROCESS_ALL_ACCESS = winapi::um::winnt::PROCESS_ALL_ACCESS as u32;

        const CREATE_PROCESS = 0x00000080;
        const CREATE_THREAD = 0x00000002;
        const DUP_HANDLE = 0x00000040;
        const QUERY_INFORMATION = 0x00000400;
        const QUERY_LIMITED_INFORMATION = 0x00001000;
        const SET_INFORMATION = 0x00000200;
        const SET_QUOTA = 0x00000010;
        const SYNCHRONIZE = 0x00100000;
        const TERMINATE = 0x00000000;
        const VM_OPERATION = 0x00000008;
        const VM_READ = 0x00000001;
        const VM_WRITE = 0x0000002;
    }
}

impl Display for ProcessPerms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:?})", self)
    }
}

bitflags! {
    pub struct PagePerms : u32 {
        const PAGE_NOACCESS = 0x01;

        const PAGE_READONLY = 0x02;
        const PAGE_READWRITE = 0x04;
        const PAGE_WRITECOPY = 0x08;

        const PAGE_EXECUTE = 0x10;
        const PAGE_EXECUTE_READ = 0x20;
        const PAGE_EXECUTE_READWRITE = 0x40;
        const PAGE_EXECUTE_WRITECOPY = 0x80;

        const PAGE_TARGETS_INVALID = 0x40000000;
        const PAGE_TARGETS_NO_UPDATE = 0x40000000;

        const PAGE_GUARD = 0x100;
        const PAGE_NOCACHE = 0x200;
        const PAGE_WRITECOMBINE = 0x400;
    }
}

impl Display for PagePerms {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:?})", self)
    }
}
