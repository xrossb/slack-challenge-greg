use std::error::Error;
use std::fs::File;
use std::path::Path;

use serde::Deserialize;

pub fn load(path: impl AsRef<Path>) -> Result<HostsFile, Box<dyn Error>> {
    let file = File::open(path.as_ref())?;
    let tasks = serde_yaml::from_reader(file)?;

    Ok(tasks)
}

#[derive(Debug, Deserialize)]
pub struct HostsFile {
    #[serde(flatten)]
    hosts: Vec<HostSpec>,
}

#[derive(Debug, Deserialize)]
pub struct HostSpec {
    name: Option<String>,
    host: String,
    port: Option<u16>,
    username: Option<String>,
    password: Option<String>,
}
