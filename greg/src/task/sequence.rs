use std::collections::HashMap;
use std::error::Error;

use crate::host::{Host, NamedHost};

use super::file::TasksFile;
use super::{Outcome, Task, TaskRegistry};

/// Controls the execution of tasks against hosts.
///
/// * `tasks` are executed from first to last.
/// * `events` are executed when triggered by a changing task.
#[derive(Debug)]
pub struct TaskSequence {
    tasks: Vec<SequencedTask>,
    events: HashMap<String, SequencedTask>,
}

impl TaskSequence {
    /// Constructs a `TaskSequence` from tasks config.
    ///
    /// Requires the registry to instantiate specific task types based on their spec.
    pub fn from_spec(spec: TasksFile, registry: &TaskRegistry) -> Result<Self, Box<dyn Error>> {
        let mut sequence = Self::new();

        for task_spec in spec.tasks {
            let task = registry.create_task(task_spec)?;
            sequence.append_task(task);
        }

        for event_spec in spec.events.unwrap_or_default() {
            let task = registry.create_task(event_spec)?;
            sequence.register_event(task);
        }

        Ok(sequence)
    }

    pub fn apply_all(&self, hosts: &mut Vec<NamedHost>) -> Result<(), Box<dyn Error>> {
        for task in self.tasks.iter() {
            println!("\ntask: {}", task.name);

            for host in hosts.iter_mut() {
                self.run_task(task, host)?;
            }
        }

        Ok(())
    }

    fn new() -> Self {
        Self {
            tasks: vec![],
            events: HashMap::new(),
        }
    }

    fn append_task(&mut self, task: SequencedTask) {
        self.tasks.push(task);
    }

    fn register_event(&mut self, task: SequencedTask) {
        let key = task.name.clone();
        self.events.insert(key, task);
    }

    fn run_task(&self, task: &SequencedTask, host: &mut NamedHost) -> Result<(), Box<dyn Error>> {
        let outcome = task.apply(host)?;
        println!("{} {}", outcome, host.name);

        if outcome == Outcome::Changed {
            for trigger in task.triggers.iter() {
                if let Some(event) = self.events.get(trigger) {
                    print!("trigger: {}: ", event.name);
                    self.run_task(event, host)?;
                } else {
                    println!("warn: event \"{}\" not defined", trigger);
                }
            }
        }

        Ok(())
    }
}

/// Used by `TaskSequence` to bind names and triggers to task implementations.
#[derive(Debug)]
pub struct SequencedTask {
    pub name: String,
    pub triggers: Vec<String>,
    task: Box<dyn Task>,
}

impl SequencedTask {
    pub fn new(name: String, triggers: Vec<String>, task: Box<dyn Task>) -> Self {
        Self {
            name,
            triggers,
            task,
        }
    }
}

impl Task for SequencedTask {
    fn apply(&self, host: &mut dyn Host) -> super::Result {
        self.task.apply(host)
    }
}
