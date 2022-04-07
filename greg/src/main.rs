mod host;
mod task;
mod util;

use std::{env, path::PathBuf};
use std::error::Error;
use std::process::exit;

use host::{Host, ssh2::SSH2Host, NamedHost};
use task::{kind, Outcome, Presence, Task, TaskRegistry, TaskSequence};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().collect();

    if args.len() != 3 {
        println!("usage: greg <tasks file> <hosts file>");
        exit(2);
    }

    let mut registry = TaskRegistry::new();
    registry.register("apt".into(), kind::Apt::from_yaml);
    registry.register("copy".into(), kind::Copy::from_yaml);
    registry.register("file".into(), kind::File::from_yaml);
    registry.register("systemd".into(), kind::Systemd::from_yaml);

    let tasks_path = &args[1];
    let tasks_file = task::file::load(tasks_path)
        .map_err(|err| format!("failed to load tasks {}: {}", tasks_path, err))?;

    let sequence = TaskSequence::from_spec(tasks_file, &registry)?;

    let hosts_path = &args[2];
    let hosts_file = host::file::load(hosts_path)
        .map_err(|err| format!("failed to load hosts {}: {}", hosts_path, err))?;

    let mut tasks_file_dir = PathBuf::from(tasks_path);
    tasks_file_dir.pop();
    std::env::set_current_dir(tasks_file_dir)?;

    let hosts: Result<Vec<NamedHost>, _> = hosts_file.into_iter().map(SSH2Host::from_spec).collect();
    let mut hosts = hosts?;

    sequence.apply_all(&mut hosts)?;

    Ok(())
}
