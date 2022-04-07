use std::error::Error;

use crate::Host;

pub mod file;
pub mod kind;
mod outcome;
mod presence;
mod registry;

pub use outcome::Outcome;
pub use presence::Presence;
pub use registry::TaskRegistry;

pub type Result = std::result::Result<Outcome, Box<dyn Error>>;

pub trait Task: std::fmt::Debug {
    fn apply(&self, host: &mut dyn Host) -> Result;
}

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
    fn apply(&self, host: &mut dyn Host) -> Result {
        self.task.apply(host)
    }
}
