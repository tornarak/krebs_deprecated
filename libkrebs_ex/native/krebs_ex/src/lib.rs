#[macro_use]
extern crate rustler;
use rustler::{Env, Term};

#[macro_use]
extern crate libkrebs;

extern crate yeet_engine;

mod atoms;
mod erl_channel;
mod pattern;
mod process;
mod scanner;

fn on_load(env: Env, _info: Term) -> bool {
    resource!(scanner::ScannerResource, env);
    resource!(pattern::PatternResource, env);
    true
}

rustler::init!(
    "Elixir.Libkrebs.Native",
    [
        pattern::new_scan_pattern,
        pattern::concat_scan_patterns,
        scanner::open_process,
        scanner::close_process,
        scanner::refresh_layout,
        scanner::scan_process,
        scanner::read_n_bytes,
        scanner::get_cpp_string,
        scanner::get_cpp_vector,
        scanner::is_in_memory,
        process::get_pid,
    ],
    load = on_load
);
