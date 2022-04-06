use std::error::Error;
use std::str::FromStr;

use crate::host::Host;
use crate::util::error;

const STAT_FORMAT: &str = r#"--printf="%U\n%G\n%a""#;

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

pub fn exists(host: &mut dyn Host, path: &str) -> Result<bool, Box<dyn Error>> {
    let command = format!("test -f {}", path);
    let (rc, _, _) = host.exec(&command)?;

    Ok(rc == 0)
}

pub fn stat(host: &mut dyn Host, path: &str) -> Result<Permissions, Box<dyn Error>> {
    let command = format!("stat {STAT_FORMAT} {}", path);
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
