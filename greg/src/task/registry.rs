use std::collections::HashMap;
use std::error::Error;

use super::file::{TaskSpec, TriggerSpec};
use super::{SequencedTask, Task};

/// A function which can instantiate a task from arguments as yaml.
pub type TaskFactory = fn(serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>>;

/// Maps a "kind" to a factory function.
///
/// Used to dynamically "pick" the type of a task based on the `kind:` in the spec.
#[derive(Debug)]
pub struct TaskRegistry {
    map: HashMap<String, TaskFactory>,
}

impl TaskRegistry {
    /// Constructs an empty registry.
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    /// Map a specific "kind" to a factory function.
    pub fn register(&mut self, kind: String, factory: TaskFactory) {
        self.map.insert(kind, factory);
    }

    /// Attempt to create a task based on its spec.
    ///
    /// The spec defines the name, kind and args.
    pub fn create_task(&self, spec: TaskSpec) -> Result<SequencedTask, Box<dyn Error>> {
        let inner_task = match self.map.get(&spec.kind) {
            Some(factory) => factory(spec.args.into())?,
            None => return Err(format!("unknown task kind {}", spec.kind).into()),
        };

        Ok(SequencedTask::new(
            spec.name,
            flatten_triggers(spec.trigger),
            inner_task,
        ))
    }
}

fn flatten_triggers(spec: Option<TriggerSpec>) -> Vec<String> {
    use TriggerSpec::*;

    match spec {
        Some(Single(trigger)) => vec![trigger],
        Some(Multiple(triggers)) => triggers,
        None => vec![],
    }
}
