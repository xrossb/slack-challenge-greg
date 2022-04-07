use std::error::Error;

use serde::Deserialize;

use crate::util::remote_file::{self, PartialPermissions, Permissions};
use crate::{task, Host, Outcome, Presence, Task};

/// Configure a file.
///
/// This module can ensure a file is present/absent, and has the correct permissions.
#[derive(Debug)]
pub struct File {
    path: String,
    state: Presence,
    perms: PartialPermissions,
}

impl File {
    pub fn new(path: String, state: Presence, perms: PartialPermissions) -> Self {
        Self { path, state, perms }
    }

    /// Parses the configuration from args (yaml).
    pub fn from_yaml(yaml: serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>> {
        let args: FileArgs = serde_yaml::from_value(yaml)?;
        let state = args.state.unwrap_or(Presence::Present);
        let task = Self::new(args.path, state, args.perms);

        Ok(Box::new(task))
    }

    fn ensure_present(&self, host: &mut dyn Host, current: &Option<Permissions>) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if current.is_none() {
            remote_file::touch(host, &self.path)?;
            outcome = Outcome::Changed;
        }

        outcome = match remote_file::ensure_permissions(host, &self.path, current, &self.perms)? {
            Outcome::Changed => Outcome::Changed,
            _ => outcome,
        };

        Ok(outcome)
    }

    fn ensure_absent(&self, host: &mut dyn Host, current: &Option<Permissions>) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if current.is_some() {
            remote_file::rm(host, &self.path)?;
            outcome = Outcome::Changed;
        }

        Ok(outcome)
    }
}

impl Task for File {
    fn apply(&self, host: &mut dyn Host) -> task::Result {
        let current = match remote_file::exists(host, &self.path)? {
            true => Some(remote_file::stat(host, &self.path)?),
            false => None,
        };

        match &self.state {
            Presence::Present => self.ensure_present(host, &current),
            Presence::Absent => self.ensure_absent(host, &current),
        }
    }
}

#[derive(Deserialize)]
struct FileArgs {
    path: String,
    state: Option<Presence>,
    #[serde(flatten)]
    perms: PartialPermissions,
}
