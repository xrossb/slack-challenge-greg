use std::borrow::Cow;
use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use serde::Deserialize;
use shell_escape::unix::escape;

use crate::host::Host;
use crate::task::{self, Outcome, Task};
use crate::util::file::{self, PartialPermissions};

#[derive(Debug)]
pub struct Copy {
    dest: String,
    src: PathBuf,
    perms: PartialPermissions,
}

impl Copy {
    pub fn new(dest: String, src: String, perms: PartialPermissions) -> Self {
        let dest = escape(Cow::from(dest)).into_owned();
        let src = PathBuf::from(src);

        Self { dest, src, perms }
    }

    pub fn from_yaml(yaml: serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>> {
        let args: CopyArgs = serde_yaml::from_value(yaml)?;
        let task = Self::new(args.dest, args.src, args.perms);

        Ok(Box::new(task))
    }
}

impl Task for Copy {
    fn apply(&self, host: &mut dyn Host) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        let current = match file::exists(host, &self.dest)? {
            true => Some((
                file::md5sum(host, &self.dest)?,
                file::stat(host, &self.dest)?,
            )),
            false => None,
        };

        let mut local_file = File::open(&self.src)?;
        let mut local_content = vec![];
        local_file.read_to_end(&mut local_content)?;

        let local_hash = md5::compute(&local_content);
        let local_hash = format!("{:x}", local_hash);

        // Upload if digests differ, or file doesn't exist.
        if current
            .as_ref()
            .map(|(md5sum, _)| *md5sum != local_hash)
            .unwrap_or(true)
        {
            host.upload(&self.dest, &mut local_content.as_slice())?;
            outcome = Outcome::Changed;
        }

        outcome = match file::ensure_permissions(
            host,
            &self.dest,
            &current.map(|(_, perms)| perms),
            &self.perms,
        )? {
            Outcome::Changed => Outcome::Changed,
            _ => outcome,
        };

        Ok(outcome)
    }
}

#[derive(Deserialize)]
struct CopyArgs {
    dest: String,
    src: String,
    #[serde(flatten)]
    perms: PartialPermissions,
}
