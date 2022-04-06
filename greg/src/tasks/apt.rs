use std::borrow::Cow;

use regex::Regex;
use shell_escape::unix::escape;

use crate::host::Host;
use crate::task::{self, Outcome, Presence, Task};
use crate::util::error;

lazy_static::lazy_static! {
    static ref APT_CHANGES: Regex = Regex::new(r"^(?P<upgraded>\d+) upgraded, (?P<installed>\d+) newly installed, (?P<removed>\d+) to remove and (?P<ignored>\d+) not upgraded.$").unwrap();
}

pub struct Apt {
    packages: Vec<String>,
    state: Presence,
}

impl Apt {
    pub fn new(packages: Vec<String>, state: Presence) -> Self {
        let packages = packages
            .into_iter()
            .map(|package| escape(Cow::from(package)).into_owned())
            .collect();

        Self { packages, state }
    }

    fn ensure_present(&self, host: &mut dyn Host) -> task::Result {
        let command = format!("apt-get install -y {}", self.packages.join(" "));
        let (rc, out, err) = host.exec(&command)?;

        if rc != 0 {
            return Err(error::command("apt-get install", rc, err));
        }

        Self::determine_change(&out)
    }

    fn ensure_absent(&self, host: &mut dyn Host) -> task::Result {
        let command = format!("apt-get remove -y {}", self.packages.join(" "));
        let (rc, out, err) = host.exec(&command)?;

        if rc != 0 {
            return Err(error::command("apt-get remove", rc, err));
        }

        Self::determine_change(&out)
    }

    fn determine_change(apt_stdout: &str) -> task::Result {
        for line in apt_stdout.lines() {
            if let Some(captures) = APT_CHANGES.captures(line) {
                let installed: i32 = captures["installed"].parse()?;
                let upgraded: i32 = captures["upgraded"].parse()?;

                return Ok(match installed + upgraded {
                    0 => Outcome::Unchanged,
                    _ => Outcome::Changed,
                });
            }
        }

        Err(format!("failed to parse apt-get output: {}", apt_stdout).into())
    }
}

impl Task for Apt {
    fn kind() -> &'static str {
        "apt"
    }

    fn apply(&self, host: &mut dyn Host) -> task::Result {
        match self.state {
            Presence::Present => self.ensure_present(host),
            Presence::Absent => self.ensure_absent(host),
        }
    }
}
