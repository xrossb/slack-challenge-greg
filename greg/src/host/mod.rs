use std::error::Error;
use std::fmt::Debug;
use std::io::Read;

pub mod file;

const DEFAULT_PORT: u16 = 22;

pub trait Host: Debug {
    fn exec(&mut self, command: &str) -> Result<(i32, String, String), Box<dyn Error>>;
    fn upload(&mut self, dest: &str, content: &mut dyn Read) -> Result<usize, Box<dyn Error>>;
}

#[derive(Debug)]
pub struct NamedHost {
    pub name: String,
    inner: Box<dyn Host>,
}

impl Host for NamedHost {
    fn exec(&mut self, command: &str) -> Result<(i32, String, String), Box<dyn Error>> {
        self.inner.exec(command)
    }

    fn upload(&mut self, dest: &str, content: &mut dyn Read) -> Result<usize, Box<dyn Error>> {
        self.inner.upload(dest, content)
    }
}
