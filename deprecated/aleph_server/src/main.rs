use std::sync::{Arc, RwLock};

#[macro_use]
extern crate libkrebs;

extern crate kreblox;
use kreblox::Rblx;

mod esp;
mod shell;

#[allow(unreachable_code)]
fn main() -> Result<(), String> {
    let rblx = Arc::new(RwLock::new(Rblx::new()?));
    // let rblx_1 = rblx.clone();

    match std::env::args().nth(1) {
        Some(arg) => {
            if arg == "--shell" {
                run_shell(rblx)
            } else {
                println!("usage: aleph_server [--shell]")
            }
        }
        None => esp::server::serve_loop(rblx),
    };

    Ok(())
}

fn run_shell(rblx: Arc<RwLock<Rblx>>) -> ! {
    let stdin = std::io::stdin();

    loop {
        print!("> ");
        let mut input = String::new();
        stdin.read_line(&mut input).expect("bruh wtf");

        shell::cmds::process_cmd(&rblx, &input);

        println!();
    }
}
