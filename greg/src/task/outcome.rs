use std::fmt::{Display, self};

/// Returned by tasks.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No change occurred on the host.
    Unchanged,
    /// A change was applied to the host.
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
