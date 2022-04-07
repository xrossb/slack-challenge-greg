use std::error::Error;
use std::fs::File;
use std::path::Path;

use serde::Deserialize;

pub fn load(path: impl AsRef<Path>) -> Result<TasksFile, Box<dyn Error>> {
    let file = File::open(path.as_ref())?;
    let tasks = serde_yaml::from_reader(file)?;

    Ok(tasks)
}

#[derive(Debug, Deserialize)]
pub struct TasksFile {
    tasks: Vec<TaskSpec>,
    events: Option<Vec<TaskSpec>>,
}

#[derive(Debug, Deserialize)]
pub struct TaskSpec {
    name: String,
    trigger: Option<TriggerSpec>,
    kind: String,
    args: serde_yaml::Mapping,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TriggerSpec {
    Single(String),
    Multiple(Vec<String>),
}
