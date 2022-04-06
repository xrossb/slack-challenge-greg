use std::error::Error;
use std::io::Read;

const DEFAULT_PORT: u16 = 22;

pub trait Host {
    fn exec(&mut self, command: &str) -> Result<(i32, String, String), Box<dyn Error>>;
    fn upload(&mut self, dest: &str, content: &mut dyn Read) -> Result<usize, Box<dyn Error>>;
}

pub struct HostSpec {
    name: Option<String>,
    host: String,
    port: Option<u16>,
    username: Option<String>,
    password: Option<String>,
}
