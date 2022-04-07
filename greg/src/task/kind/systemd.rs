use std::borrow::Cow;
use std::error::Error;
use std::str::FromStr;

use serde::Deserialize;
use shell_escape::unix::escape;

use crate::host::Host;
use crate::task::{self, Outcome, Task};
use crate::util::error;

#[derive(Debug)]
pub struct Systemd {
    unit: String,
    state: ServiceState,
}

impl Systemd {
    pub fn new(unit: String, state: ServiceState) -> Self {
        let unit = escape(Cow::from(unit)).into_owned();
        Self { unit, state }
    }

    pub fn from_yaml(yaml: serde_yaml::Value) -> Result<Box<dyn Task>, Box<dyn Error>> {
        let args: SystemdArgs = serde_yaml::from_value(yaml)?;
        let task = Self::new(args.unit, args.state);

        Ok(Box::new(task))
    }

    fn ensure_started(&self, host: &mut dyn Host) -> task::Result {
        let state = self.current_state(host)?;

        if state == ServiceState::Started {
            return Ok(Outcome::Unchanged);
        }

        let command = format!("systemctl start {}", self.unit);
        let (rc, _, err) = host.exec(&command)?;

        if rc != 0 {
            return Err(error::command(command, rc, err));
        }

        Ok(Outcome::Changed)
    }

    fn ensure_stopped(&self, host: &mut dyn Host) -> task::Result {
        let state = self.current_state(host)?;

        if state == ServiceState::Stopped {
            return Ok(Outcome::Unchanged);
        }

        let command = format!("systemctl stop {}", self.unit);
        let (rc, _, err) = host.exec(&command)?;

        if rc != 0 {
            return Err(error::command(command, rc, err));
        }

        Ok(Outcome::Changed)
    }

    fn restart(&self, host: &mut dyn Host) -> task::Result {
        let command = format!("systemctl restart {}", self.unit);
        let (rc, _, err) = host.exec(&command)?;

        if rc != 0 {
            return Err(error::command(command, rc, err));
        }

        Ok(Outcome::Changed)
    }

    fn current_state(&self, host: &mut dyn Host) -> Result<ServiceState, Box<dyn Error>> {
        let command = format!("systemctl show {}", self.unit);
        let (rc, out, err) = host.exec(&command)?;

        if rc != 0 {
            return Err(error::command(command, rc, err));
        }

        for line in out.lines() {
            if line.starts_with("ActiveState=") {
                return ServiceState::from_systemd(line.trim_start());
            }
        }

        Err(format!("could not find active state in systemctl output: {}", out).into())
    }
}

impl Task for Systemd {
    fn apply(&self, host: &mut dyn Host) -> task::Result {
        match self.state {
            ServiceState::Started => self.ensure_started(host),
            ServiceState::Stopped => self.ensure_stopped(host),
            ServiceState::Restarted => self.restart(host),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServiceState {
    Started,
    Stopped,
    Restarted,
}

impl ServiceState {
    fn from_systemd(s: &str) -> Result<Self, Box<dyn Error>> {
        use ServiceState::*;

        match s {
            "active" => Ok(Started),
            "inactive" => Ok(Stopped),
            state => Err(format!("could not parse systemd unit state: {}", state).into()),
        }
    }
}

impl FromStr for ServiceState {
    type Err = Box<dyn Error>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use ServiceState::*;

        match s {
            "started" => Ok(Started),
            "stopped" => Ok(Stopped),
            "restarted" => Ok(Restarted),
            unknown => Err(format!("unknown service state: {}", unknown).into()),
        }
    }
}

#[derive(Deserialize)]
struct SystemdArgs {
    unit: String,
    state: ServiceState,
}
