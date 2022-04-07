//! This module contains various helpers/commands for working with remote files.

use std::error::Error;
use std::str::FromStr;

use serde::Deserialize;

use crate::host::Host;
use crate::task::{self, Outcome};
use crate::util::error;

/// Format string to print the user, group and mode of a file.
const STAT_FORMAT: &str = r#"--printf="%U\n%G\n%a""#;

/// Full set of permissions for a file.
#[derive(Debug)]
pub struct Permissions {
    pub owner: String,
    pub group: String,
    pub mode: i32,
}

impl FromStr for Permissions {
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

/// Set of permissions for a file, which can be partially filled.
#[derive(Debug, Deserialize)]
pub struct PartialPermissions {
    pub owner: Option<String>,
    pub group: Option<String>,
    pub mode: Option<i32>,
}

pub fn exists(host: &mut dyn Host, path: &str) -> Result<bool, Box<dyn Error>> {
    let command = format!("test -f {}", path);
    let (rc, _, _) = host.exec(&command)?;

    Ok(rc == 0)
}

pub fn stat(host: &mut dyn Host, path: &str) -> Result<Permissions, Box<dyn Error>> {
    let command = format!("stat {} {}", STAT_FORMAT, path);
    let (rc, out, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("stat", rc, err));
    }

    out.parse()
}

pub fn touch(host: &mut dyn Host, path: &str) -> Result<(), Box<dyn Error>> {
    let command = format!("touch {}", path);
    let (rc, _, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("touch", rc, err));
    }

    Ok(())
}

pub fn chmod(host: &mut dyn Host, mode: i32, path: &str) -> Result<(), Box<dyn Error>> {
    let command = format!("chmod {} {}", mode, path);
    let (rc, _, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("chmod", rc, err));
    }

    Ok(())
}

pub fn chown(host: &mut dyn Host, owner: &str, path: &str) -> Result<(), Box<dyn Error>> {
    let command = format!("chown {} {}", owner, path);
    let (rc, _, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("chown", rc, err));
    }

    Ok(())
}

pub fn chgrp(host: &mut dyn Host, group: &str, path: &str) -> Result<(), Box<dyn Error>> {
    let command = format!("chgrp {} {}", group, path);
    let (rc, _, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("chgrp", rc, err));
    }

    Ok(())
}

pub fn rm(host: &mut dyn Host, path: &str) -> Result<(), Box<dyn Error>> {
    let command = format!("rm {}", path);
    let (rc, _, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("rm", rc, err));
    }

    Ok(())
}

pub fn md5sum(host: &mut dyn Host, path: &str) -> Result<String, Box<dyn Error>> {
    let command = format!("md5sum --binary {}", path);
    let (rc, out, err) = host.exec(&command)?;

    if rc != 0 {
        return Err(error::command("md5sum", rc, err));
    }

    Ok(out.split_whitespace().next().unwrap().to_owned())
}

pub fn ensure_permissions(
    host: &mut dyn Host,
    path: &str,
    current: &Option<Permissions>,
    desired: &PartialPermissions,
) -> task::Result {
    let mut outcome = Outcome::Unchanged;

    if let Some(mode) = desired.mode {
        if current
            .as_ref()
            .map(|perms| perms.mode != mode)
            .unwrap_or(true)
        {
            chmod(host, mode, path)?;
            outcome = Outcome::Changed;
        }
    }

    if let Some(owner) = &desired.owner {
        if current
            .as_ref()
            .map(|perms| perms.owner != *owner)
            .unwrap_or(true)
        {
            chown(host, owner, path)?;
            outcome = Outcome::Changed;
        }
    }

    if let Some(group) = &desired.group {
        if current
            .as_ref()
            .map(|perms| perms.group != *group)
            .unwrap_or(true)
        {
            chgrp(host, group, path)?;
            outcome = Outcome::Changed;
        }
    }

    Ok(outcome)
}
