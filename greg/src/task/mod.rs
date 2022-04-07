use std::error::Error;

use crate::Host;

pub mod file;
pub mod kind;
mod outcome;
mod presence;
mod registry;
mod sequence;

pub use outcome::Outcome;
pub use presence::Presence;
pub use registry::TaskRegistry;
pub use sequence::{SequencedTask, TaskSequence};

pub type Result = std::result::Result<Outcome, Box<dyn Error>>;

pub trait Task: std::fmt::Debug {
    fn apply(&self, host: &mut dyn Host) -> Result;
}
