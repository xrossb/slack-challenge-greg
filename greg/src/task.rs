use std::error::Error;

use crate::Host;

pub type Result = std::result::Result<Outcome, Box<dyn Error>>;

pub trait Task {
    fn kind() -> &'static str;
    fn apply(&self, host: &mut Box<dyn Host>) -> Result;
}

pub enum Outcome {
    Unchanged,
    Changed,
}

pub enum Presence {
    Present,
    Absent,
}
