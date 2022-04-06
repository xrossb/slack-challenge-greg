use std::borrow::Cow;

use shell_escape::unix::escape;

use crate::util::file::{self, PartialPermissions, Permissions};
use crate::{task, Host, Outcome, Presence, Task};

pub struct File {
    path: String,
    state: Presence,
    perms: PartialPermissions,
}

impl File {
    fn ensure_present(&self, host: &mut dyn Host, current: &Option<Permissions>) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if current.is_none() {
            file::touch(host, &self.path)?;
            outcome = Outcome::Changed;
        }

        outcome = match file::ensure_permissions(host, &self.path, &current, &self.perms)? {
            Outcome::Changed => Outcome::Changed,
            _ => outcome,
        };

        Ok(outcome)
    }

    fn ensure_absent(&self, host: &mut dyn Host, current: &Option<Permissions>) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if current.is_some() {
            file::rm(host, &self.path)?;
            outcome = Outcome::Changed;
        }

        Ok(outcome)
    }
}

impl Task for File {
    fn kind() -> &'static str {
        "file"
    }

    fn apply(&self, host: &mut dyn Host) -> task::Result {
        let current = match file::exists(host, &self.path)? {
            true => Some(file::stat(host, &self.path)?),
            false => None,
        };

        match &self.state {
            Presence::Present => self.ensure_present(host, &current),
            Presence::Absent => self.ensure_absent(host, &current),
        }
    }
}

impl From<FileArgs> for File {
    fn from(args: FileArgs) -> Self {
        let perms = PartialPermissions::escaped(args.owner, args.group, args.mode);

        Self {
            path: escape(Cow::from(args.path)).into_owned(),
            state: args.state.unwrap_or(Presence::Present),
            perms,
        }
    }
}

pub struct FileArgs {
    path: String,
    state: Option<Presence>,
    owner: Option<String>,
    group: Option<String>,
    mode: Option<i32>,
}
