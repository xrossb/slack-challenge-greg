//! This module contains implementations related to the `Task` abstraction.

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

/// The main abstraction for some desired state.
///
/// Apply a task to a host to achieve that state.
pub trait Task: std::fmt::Debug {
    /// Apply this task to the host, to achieve the desired state.
    fn apply(&self, host: &mut dyn Host) -> Result;
}
