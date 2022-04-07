mod host;
mod hosts_file;
mod task;
mod util;

use std::env;
use std::error::Error;
use std::process::exit;

use host::Host;
use task::{kind, Outcome, Presence, Task, TaskRegistry};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().collect();

    if args.len() != 3 {
        println!("usage: greg <tasks file> <hosts file>");
        exit(2);
    }

    let tasks_path = &args[1];
    let tasks_file = task::file::load(tasks_path)
        .map_err(|err| format!("failed to load tasks {}: {}", tasks_path, err))?;

    let hosts_path = &args[2];
    let hosts_file = hosts_file::load(hosts_path)
        .map_err(|err| format!("failed to load hosts {}: {}", hosts_path, err))?;

    let mut registry = TaskRegistry::new();
    registry.register("apt".into(), kind::Apt::from_yaml);
    registry.register("copy".into(), kind::Copy::from_yaml);
    registry.register("file".into(), kind::File::from_yaml);
    registry.register("systemd".into(), kind::Systemd::from_yaml);

    Ok(())
}
