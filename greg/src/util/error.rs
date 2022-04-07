use std::error::Error;

/// Create an error for when a command failed.
pub fn command(name: impl AsRef<str>, rc: i32, err: impl AsRef<str>) -> Box<dyn Error> {
    format!(
        "{} exited with code {}: {}",
        name.as_ref(),
        rc,
        err.as_ref()
    )
    .into()
}
