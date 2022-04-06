use std::borrow::Cow;

use shell_escape::unix::escape;

use crate::util::file::{self, Permissions};
use crate::{task, Host, Outcome, Presence, Task};

pub struct File {
    path: String,
    state: Presence,
    owner: Option<String>,
    group: Option<String>,
    mode: Option<i32>,
}

impl File {
    fn ensure_present(&self, host: &mut dyn Host, current: &Option<Permissions>) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if current.is_none() {
            file::touch(host, &self.path)?;
            outcome = Outcome::Changed;
        }

        if let Some(mode) = self.mode {
            if current
                .as_ref()
                .map(|perms| perms.mode != mode)
                .unwrap_or(true)
            {
                file::chmod(host, mode, &self.path)?;
                outcome = Outcome::Changed;
            }
        }

        if let Some(owner) = &self.owner {
            if current
                .as_ref()
                .map(|perms| perms.owner != *owner)
                .unwrap_or(true)
            {
                file::chown(host, owner, &self.path)?;
                outcome = Outcome::Changed;
            }
        }

        if let Some(group) = &self.group {
            if current
                .as_ref()
                .map(|perms| perms.group != *group)
                .unwrap_or(true)
            {
                file::chgrp(host, group, &self.path)?;
                outcome = Outcome::Changed;
            }
        }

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
        Self {
            path: escape(Cow::from(args.path)).into_owned(),
            state: args.state.unwrap_or(Presence::Present),
            owner: args
                .owner
                .map(|owner| escape(Cow::from(owner)).into_owned()),
            group: args
                .group
                .map(|group| escape(Cow::from(group)).into_owned()),
            mode: args.mode,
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
