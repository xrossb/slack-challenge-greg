mod host;
mod task;
mod tasks;
mod tasks_file;
mod util;

use std::env;
use std::process::exit;

use host::{Host, HostSpec};
use task::{Outcome, Presence, Task};

fn main() {
    let args: Vec<_> = env::args().collect();

    if args.len() != 3 {
        println!("usage: greg <tasks file> <hosts file>");
        exit(2);
    }

    println!("Hello, world!");
}
