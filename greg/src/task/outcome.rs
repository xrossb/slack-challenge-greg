use std::fmt::{Display, self};

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Unchanged,
    Changed,
}

impl Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Outcome::*;

        match self {
            Unchanged => write!(f, "ok"),
            Changed => write!(f, "changed"),
        }
    }
}
