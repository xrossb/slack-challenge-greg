use std::error::Error;

use crate::Host;

pub mod file;
pub mod kind;
mod outcome;
mod presence;

pub use outcome::Outcome;
pub use presence::Presence;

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
