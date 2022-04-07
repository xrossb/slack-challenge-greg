use std::error::Error;

use regex::Regex;
use serde::Deserialize;

use crate::host::Host;
use crate::task::{self, Outcome, Presence, Task};
use crate::util::error;

lazy_static::lazy_static! {
    static ref APT_CHANGES: Regex = Regex::new(r"^(?P<upgraded>\d+) upgraded, (?P<installed>\d+) newly installed, (?P<removed>\d+) to remove and (?P<ignored>\d+) not upgraded.$").unwrap();
}

/// Install or remove an apt package.
#[derive(Debug)]
pub struct Apt {
    packages: Vec<String>,
    state: Presence,
}

impl Apt {
    pub fn new(packages: Vec<String>, state: Presence) -> Self {
        Self { packages, state }
    }

    /// Parses the configuration from args (yaml).
    pub fn from_yaml(yaml: serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>> {
        use AptArgsPackage::*;

        let args: AptArgs = serde_yaml::from_value(yaml)?;

        let packages = match args.package {
            Single(package) => vec![package],
            Multiple(packages) => packages,
        };

        let state = args.state.unwrap_or(Presence::Present);
        let task = Self::new(packages, state);

        Ok(Box::new(task))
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

    /// Find the line with the changes, parse it, then determine the sum of changes.
    fn determine_change(apt_stdout: &str) -> task::Result {
        for line in apt_stdout.lines() {
            if let Some(captures) = APT_CHANGES.captures(line) {
                let installed: i32 = captures["installed"].parse()?;
                let upgraded: i32 = captures["upgraded"].parse()?;
                let removed: i32 = captures["removed"].parse()?;

                return Ok(match installed + upgraded + removed {
                    0 => Outcome::Unchanged,
                    _ => Outcome::Changed,
                });
            }
        }

        Err(format!("failed to parse apt-get output: {}", apt_stdout).into())
    }
}

impl Task for Apt {
    fn apply(&self, host: &mut dyn Host) -> task::Result {
        match self.state {
            Presence::Present => self.ensure_present(host),
            Presence::Absent => self.ensure_absent(host),
        }
    }
}

#[derive(Deserialize)]
struct AptArgs {
    package: AptArgsPackage,
    state: Option<Presence>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AptArgsPackage {
    Single(String),
    Multiple(Vec<String>),
}
