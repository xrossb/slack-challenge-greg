mod host;
mod task;
mod util;

use std::error::Error;
use std::path::Path;
use std::process::exit;
use std::{env, fs};

use host::{ssh2::SSH2Host, Host, NamedHost};
use task::{kind, Outcome, Presence, Task, TaskRegistry, TaskSequence};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().collect();

    if args.len() != 3 {
        println!("usage: greg <tasks file> <hosts file>");
        exit(2);
    }

    let tasks_path = &args[1];
    let hosts_path = &args[2];

    let registry = make_registry();
    let task_sequence = make_task_sequence(tasks_path, &registry)?;
    let mut hosts = make_hosts(hosts_path)?;

    // Move into the directory containing the tasks file.
    //
    // This is because the config references files relative to
    // the location of the tasks file.
    let mut tasks_file_dir = fs::canonicalize(tasks_path)?;
    tasks_file_dir.pop();
    env::set_current_dir(tasks_file_dir)?;

    task_sequence.apply_all(&mut hosts)?;

    Ok(())
}

/// Create a registry which maps task "kinds" to factory methods for the specific tasks.
fn make_registry() -> TaskRegistry {
    let mut registry = TaskRegistry::new();

    registry.register("apt".into(), kind::Apt::from_yaml);
    registry.register("copy".into(), kind::Copy::from_yaml);
    registry.register("file".into(), kind::File::from_yaml);
    registry.register("systemd".into(), kind::Systemd::from_yaml);

    registry
}

/// Load the tasks file from disk and create a `TaskSequence` with the help of
/// a `TaskRegistry` for instantiating the tasks.
fn make_task_sequence(
    tasks_path: impl AsRef<Path>,
    registry: &TaskRegistry,
) -> Result<TaskSequence, Box<dyn Error>> {
    let tasks_path = tasks_path.as_ref();

    let tasks_file = task::file::load(tasks_path)
        .map_err(|err| format!("failed to load tasks {}: {}", tasks_path.display(), err))?;

    TaskSequence::from_spec(tasks_file, registry)
}

/// Load the hosts file from disk, establish a connection to each host,
/// then return a collection containing the hosts.
fn make_hosts(hosts_path: impl AsRef<Path>) -> Result<Vec<NamedHost>, Box<dyn Error>> {
    let hosts_path = hosts_path.as_ref();

    let hosts_file = host::file::load(hosts_path)
        .map_err(|err| format!("failed to load hosts {}: {}", hosts_path.display(), err))?;

    hosts_file.into_iter().map(SSH2Host::from_spec).collect()
}
