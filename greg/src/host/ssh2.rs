use std::error::Error;
use std::fmt::{self, Debug};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;

use ssh2::Session;

use super::file::HostSpec;
use super::{Host, NamedHost, DEFAULT_PORT};

/// An implementation of `Host` using the ssh2 protocol.
pub struct SSH2Host {
    session: Session,
}

impl SSH2Host {
    pub fn new(session: Session) -> Self {
        Self { session }
    }

    /// Parses the configuration from hosts file spec (yaml).
    ///
    /// Returns an active connection, ready to receive commands.
    pub fn from_spec(spec: HostSpec) -> Result<NamedHost, Box<dyn Error>> {
        let conn = TcpStream::connect(format!(
            "{}:{}",
            spec.host,
            spec.port.unwrap_or(DEFAULT_PORT)
        ))?;

        let mut sess = Session::new()?;
        sess.set_tcp_stream(conn);
        sess.handshake()?;

        let username = spec.username.unwrap_or_else(whoami::username);

        // Use agent auth if no password specified.
        match spec.password {
            Some(password) => sess.userauth_password(&username, &password)?,
            None => sess.userauth_agent(&username)?,
        };

        let name = spec.name.unwrap_or(spec.host);
        let host = Box::new(Self::new(sess));
        let host = NamedHost::new(name, host);

        Ok(host)
    }
}

// Custom `Debug` implementation required since `ssh2::Session` does not implement `Debug`.
impl Debug for SSH2Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SSH2Host").finish_non_exhaustive()
    }
}

impl Host for SSH2Host {
    fn exec(&mut self, command: &str) -> Result<(i32, String, String), Box<dyn Error>> {
        let mut channel = self.session.channel_session()?;
        channel.exec(command)?;

        let mut stdout = String::new();
        let mut stderr = String::new();
        channel.read_to_string(&mut stdout)?;
        channel.stderr().read_to_string(&mut stderr)?;

        channel.close()?;
        channel.wait_close()?;
        let rc = channel.exit_status()?;

        Ok((rc, stdout, stderr))
    }

    fn upload(&mut self, dest: &Path, content: &mut dyn Read) -> Result<(), Box<dyn Error>> {
        let mut buf = Vec::new();
        let size = content.read_to_end(&mut buf)?;

        let mut file = self.session.scp_send(dest, 0o644, size as u64, None)?;
        file.write_all(&buf)?;
        file.send_eof()?;
        file.wait_eof()?;

        file.close()?;
        file.wait_close()?;

        Ok(())
    }
}
