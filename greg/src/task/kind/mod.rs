//! This module contains all of the different "kinds" of tasks.

mod apt;
mod copy;
mod file;
mod systemd;

pub use apt::Apt;
pub use copy::Copy;
pub use file::File;
pub use systemd::{ServiceState, Systemd};
