use std::error::Error;
use std::fmt::Debug;
use std::io::Read;
use std::path::Path;

pub mod file;
pub mod ssh2;

pub const DEFAULT_PORT: u16 = 22;

pub trait Host: Debug {
    fn exec(&mut self, command: &str) -> Result<(i32, String, String), Box<dyn Error>>;
    fn upload(&mut self, dest: &Path, content: &mut dyn Read) -> Result<(), Box<dyn Error>>;
}

#[derive(Debug)]
pub struct NamedHost {
    pub name: String,
    inner: Box<dyn Host>,
}

impl NamedHost {
    pub fn new(name: String, host: Box<dyn Host>) -> Self {
        Self { name, inner: host }
    }
}

impl Host for NamedHost {
    fn exec(&mut self, command: &str) -> Result<(i32, String, String), Box<dyn Error>> {
        self.inner.exec(command)
    }

    fn upload(&mut self, dest: &Path, content: &mut dyn Read) -> Result<(), Box<dyn Error>> {
        self.inner.upload(dest, content)
    }
}
