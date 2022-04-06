use std::error::Error;

use crate::Host;

pub type Result = std::result::Result<Outcome, Box<dyn Error>>;

pub trait Task {
    fn apply(&self, host: &mut dyn Host) -> Result;
}

pub struct NamedTask {
    pub name: String,
    task: Box<dyn Task>,
}

impl Task for NamedTask {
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
