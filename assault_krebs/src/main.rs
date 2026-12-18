use std::io;

#[cfg(unix)]
use libkrebs::unix::OpenedProcess;
#[cfg(windows)]
use libkrebs::win::process::{fetch::*, OpenedProcess};

mod assault_cube_hack;

fn main() {
    let stdin = io::stdin();
    let ac = ask_until_process(&stdin);

    assault_cube_hack::hax_game(ac);
}

pub fn ask_until_process(stdin: &io::Stdin) -> OpenedProcess {
    let mut read_proc_opt: Option<OpenedProcess>;

    loop {
        read_proc_opt = ask_for_process(&stdin);

        if let Some(procc) = read_proc_opt {
            return procc;
        } else {
            println!("Could not find process")
        }

        println!()
    }
}

pub fn ask_for_process(stdin: &io::Stdin) -> Option<OpenedProcess> {
    let mut input = String::new();
    println!("Type a process ID:");
    stdin.read_line(&mut input).expect("bruh wtf");
    let pid_result = input.trim().parse::<u64>();

    match pid_result {
        #[cfg(unix)]
        Ok(pid) => Some(OpenedProcess::new(pid as i32)),
        #[cfg(windows)]
        Ok(pid) => fetch::ProcessInfo::from_pid(pid),
        Err(_) => None,
    }
}
