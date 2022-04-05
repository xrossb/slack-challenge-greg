use std::error::Error;

use crate::Host;

pub trait Task {
    fn apply(&self, host: &mut Box<dyn Host>) -> Outcome;
}

pub enum Outcome {
    Unchanged,
    Changed,
    Failed(Box<dyn Error>),
}
