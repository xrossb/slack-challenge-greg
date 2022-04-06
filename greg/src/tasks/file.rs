use std::borrow::Cow;
use std::error::Error;
use std::str::FromStr;

use shell_escape::unix::escape;

use crate::{task, Host, Outcome, Presence, Task};

const STAT_FORMAT: &str = r#"--printf="%U\n%G\n%a""#;

pub struct File {
    path: String,
    state: Presence,
    owner: Option<String>,
    group: Option<String>,
    mode: Option<i32>,
}

impl File {
    fn apply_present(
        &self,
        host: &mut Box<dyn Host>,
        existing_file: &Option<FileState>,
    ) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if self.should_touch(existing_file) {
            self.touch(host)?;
            outcome = Outcome::Changed;
        }

        if self.should_chmod(existing_file) {
            self.chmod(host)?;
            outcome = Outcome::Changed;
        }

        if self.should_chown(existing_file) {
            self.chown(host)?;
            outcome = Outcome::Changed;
        }

        if self.should_chgrp(existing_file) {
            self.chgrp(host)?;
            outcome = Outcome::Changed;
        }

        Ok(outcome)
    }

    fn apply_absent(
        &self,
        host: &mut Box<dyn Host>,
        existing_file: &Option<FileState>,
    ) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        if self.should_rm(existing_file) {
            self.rm(host)?;
            outcome = Outcome::Changed;
        }

        Ok(outcome)
    }

    fn stat(&self, host: &mut Box<dyn Host>) -> Result<Option<FileState>, Box<dyn Error>> {
        let (stat_rc, stat_stdout, _) = host.exec(&format!("stat {STAT_FORMAT} {}", self.path))?;

        Ok(match stat_rc {
            0 => Some(stat_stdout.parse()?),
            _ => None,
        })
    }

    fn should_touch(&self, existing_file: &Option<FileState>) -> bool {
        existing_file.is_none()
    }

    fn touch(&self, host: &mut Box<dyn Host>) -> Result<(), Box<dyn Error>> {
        let (rc, _, stderr) = host.exec(&format!("touch {}", self.path))?;

        if rc != 0 {
            return Err(format!("touch returned non-zero exit code: {}; {}", rc, stderr).into());
        }

        Ok(())
    }

    fn should_chmod(&self, existing_file: &Option<FileState>) -> bool {
        let mode = match self.mode {
            Some(mode) => mode,
            None => return false, // Not specified, don't chmod.
        };

        let existing_file = match existing_file {
            Some(file) => file,
            None => return true, // We've just created the file, chmod.
        };

        existing_file.mode != mode
    }

    fn chmod(&self, host: &mut Box<dyn Host>) -> Result<(), Box<dyn Error>> {
        let (rc, _, stderr) = host.exec(&format!(
            "chmod {} {}",
            self.mode.unwrap().to_string(),
            self.path
        ))?;

        if rc != 0 {
            return Err(format!("chmod returned non-zero exit code: {}; {}", rc, stderr).into());
        }

        Ok(())
    }

    fn should_chown(&self, existing_file: &Option<FileState>) -> bool {
        let owner = match &self.owner {
            Some(owner) => owner,
            None => return false, // Not specified, don't chown.
        };

        let existing_file = match existing_file {
            Some(file) => file,
            None => return true, // We've just created the file, chown.
        };

        existing_file.owner != *owner
    }

    fn chown(&self, host: &mut Box<dyn Host>) -> Result<(), Box<dyn Error>> {
        let (rc, _, stderr) = host.exec(&format!(
            "chown {} {}",
            self.owner.as_ref().unwrap(),
            self.path
        ))?;

        if rc != 0 {
            return Err(format!("chown returned non-zero exit code: {}; {}", rc, stderr).into());
        }

        Ok(())
    }

    fn should_chgrp(&self, existing_file: &Option<FileState>) -> bool {
        let group = match &self.group {
            Some(group) => group,
            None => return false, // Not specified, don't chgrp.
        };

        let existing_file = match existing_file {
            Some(file) => file,
            None => return true, // We've just created the file, chgrp.
        };

        existing_file.group != *group
    }

    fn chgrp(&self, host: &mut Box<dyn Host>) -> Result<(), Box<dyn Error>> {
        let (rc, _, stderr) = host.exec(&format!(
            "chgrp {} {}",
            self.group.as_ref().unwrap(),
            self.path
        ))?;

        if rc != 0 {
            return Err(format!("chgrp returned non-zero exit code: {}; {}", rc, stderr).into());
        }

        Ok(())
    }

    fn should_rm(&self, existing_file: &Option<FileState>) -> bool {
        existing_file.is_some()
    }

    fn rm(&self, host: &mut Box<dyn Host>) -> Result<(), Box<dyn Error>> {
        let (rc, _, stderr) = host.exec(&format!("rm {}", self.path))?;

        if rc != 0 {
            return Err(format!("rm returned non-zero exit code: {}; {}", rc, stderr).into());
        }

        Ok(())
    }
}

impl Task for File {
    fn kind() -> &'static str {
        "file"
    }

    fn apply(&self, host: &mut Box<dyn Host>) -> task::Result {
        let existing_file = self.stat(host)?;

        match &self.state {
            Presence::Present => self.apply_present(host, &existing_file),
            Presence::Absent => self.apply_absent(host, &existing_file),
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

struct FileState {
    pub owner: String,
    pub group: String,
    pub mode: i32,
}

impl FromStr for FileState {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('\n').collect();

        if parts.len() != 3 {
            return Err(format!("could not parse stat output: {}", s).into());
        }

        let owner = parts[0].into();
        let group = parts[1].into();
        let mode = parts[2].parse()?;

        Ok(Self { owner, group, mode })
    }
}
