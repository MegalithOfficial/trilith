//! Lets a second `trilith` tell the one that is running what to do.

use anyhow::{Context, Result, bail};
use std::{
    io::{ErrorKind, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    time::Duration,
};

/// One for each desktop session.
fn path() -> Result<PathBuf> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR isn't set")?;
    let session = std::env::var("WAYLAND_DISPLAY").unwrap_or_default();
    let session = session.replace('/', "-");
    Ok(PathBuf::from(folder).join(format!("trilith-{session}.sock")))
}

pub fn send(command: &str) -> Result<()> {
    let mut stream = UnixStream::connect(path()?).context("Trilith isn't running")?;
    Ok(stream.write_all(command.as_bytes())?)
}

/// Fails when Trilith is running already.
pub fn listen() -> Result<async_channel::Receiver<String>> {
    let path = path()?;
    let listener = match UnixListener::bind(&path) {
        Err(error) if error.kind() == ErrorKind::AddrInUse => {
            if UnixStream::connect(&path).is_ok() {
                bail!("Trilith is running already");
            }
            // Left behind by one that didn't end well.
            std::fs::remove_file(&path)?;
            UnixListener::bind(&path)?
        }
        other => other?,
    };
    let (send, commands) = async_channel::unbounded();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            let mut command = String::new();
            if stream.take(64).read_to_string(&mut command).is_ok()
                && send.send_blocking(command).is_err()
            {
                return;
            }
        }
    });
    Ok(commands)
}
