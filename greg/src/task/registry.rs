use std::collections::HashMap;
use std::error::Error;

use super::file::{TaskSpec, TriggerSpec};
use super::{SequencedTask, Task};

pub type TaskFactory = fn(serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>>;

#[derive(Debug)]
pub struct TaskRegistry {
    map: HashMap<String, TaskFactory>,
}

impl TaskRegistry {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    pub fn register(&mut self, kind: String, factory: TaskFactory) {
        self.map.insert(kind, factory);
    }

    pub fn create_task(&self, spec: TaskSpec) -> Result<SequencedTask, Box<dyn Error>> {
        let inner_task = match self.map.get(&spec.kind) {
            Some(factory) => factory(spec.args.into())?,
            None => return Err(format!("unknown task kind {}", spec.kind).into()),
        };

        Ok(SequencedTask::new(
            spec.name,
            triggerspec_as_vec(spec.trigger),
            inner_task,
        ))
    }
}

fn triggerspec_as_vec(spec: Option<TriggerSpec>) -> Vec<String> {
    use TriggerSpec::*;

    match spec {
        Some(Single(trigger)) => vec![trigger],
        Some(Multiple(triggers)) => triggers,
        None => vec![],
    }
}
