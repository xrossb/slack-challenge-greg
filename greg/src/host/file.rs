use std::error::Error;
use std::fs::File;
use std::path::Path;

use serde::Deserialize;

/// Load the spec from disk.
pub fn load(path: impl AsRef<Path>) -> Result<HostsFile, Box<dyn Error>> {
    let file = File::open(path.as_ref())?;
    let tasks = serde_yaml::from_reader(file)?;

    Ok(tasks)
}

pub type HostsFile = Vec<HostSpec>;

#[derive(Debug, Deserialize)]
pub struct HostSpec {
    pub name: Option<String>,
    pub host: String,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub password: Option<String>,
}
