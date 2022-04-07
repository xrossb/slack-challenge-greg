use std::error::Error;

use crate::Host;

pub mod file;
pub mod kind;

pub type Result = std::result::Result<Outcome, Box<dyn Error>>;

pub trait Task {
    fn apply(&self, host: &mut dyn Host) -> Result;
}

pub struct SequencedTask {
    pub name: String,
    pub triggers: Vec<String>,
    task: Box<dyn Task>,
}

impl Task for SequencedTask {
    fn apply(&self, host: &mut dyn Host) -> Result {
        self.task.apply(host)
    }
}

pub enum Outcome {
    Unchanged,
    Changed,
}

pub enum Presence {
    Present,
    Absent,
}
