use std::error::Error;
use std::fs::File;
use std::path::Path;

use serde::Deserialize;

/// Load the spec from disk.
pub fn load(path: impl AsRef<Path>) -> Result<TasksFile, Box<dyn Error>> {
    let file = File::open(path.as_ref())?;
    let tasks = serde_yaml::from_reader(file)?;

    Ok(tasks)
}

#[derive(Debug, Deserialize)]
pub struct TasksFile {
    pub tasks: Vec<TaskSpec>,
    pub events: Option<Vec<TaskSpec>>,
}

#[derive(Debug, Deserialize)]
pub struct TaskSpec {
    pub name: String,
    pub trigger: Option<TriggerSpec>,
    pub kind: String,
    pub args: serde_yaml::Mapping,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TriggerSpec {
    Single(String),
    Multiple(Vec<String>),
}
