use std::error::Error;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use serde::Deserialize;

use crate::host::Host;
use crate::task::{self, Outcome, Task};
use crate::util::remote_file::{self, PartialPermissions};

/// Copy a local file to a remote target.
#[derive(Debug)]
pub struct Copy {
    dest: PathBuf,
    src: PathBuf,
    perms: PartialPermissions,
}

impl Copy {
    pub fn new(dest: String, src: String, perms: PartialPermissions) -> Self {
        let dest = PathBuf::from(dest);
        let src = PathBuf::from(src);

        Self { dest, src, perms }
    }

    /// Parses the configuration from args (yaml).
    pub fn from_yaml(yaml: serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>> {
        let args: CopyArgs = serde_yaml::from_value(yaml)?;
        let task = Self::new(args.dest, args.src, args.perms);

        Ok(Box::new(task))
    }
}

impl Task for Copy {
    fn apply(&self, host: &mut dyn Host) -> task::Result {
        let mut outcome = Outcome::Unchanged;

        let dest = self.dest.to_str().unwrap();

        let current = match remote_file::exists(host, dest)? {
            true => Some((remote_file::md5sum(host, dest)?, remote_file::stat(host, dest)?)),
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

        outcome = match remote_file::ensure_permissions(
            host,
            dest,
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
