use crate::config;
use anyhow::{Context, Result};
use std::{
    fs::File,
    io::{ErrorKind, IsTerminal},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn entry() -> PathBuf {
    config::dir("XDG_CONFIG_HOME", ".config").join("autostart/dev.megalith.Trilith.desktop")
}

fn is_on(entry: &str) -> bool {
    !entry.lines().any(|line| line.trim() == "Hidden=true")
}

pub fn at_login() -> bool {
    std::fs::read_to_string(entry()).is_ok_and(|entry| is_on(&entry))
}

/// The value of `Exec` for this path, which has rules of its own for quotes.
fn quoted(program: &Path) -> Result<String> {
    let mut quoted = String::from("\"");
    for letter in program
        .to_str()
        .context("Trilith is in a folder with an unusual name")?
        .chars()
    {
        match letter {
            // Read twice: once as text of the file, once as an argument.
            '"' | '`' | '$' | '\\' => quoted.extend(["\\\\", &letter.to_string()]),
            '%' => quoted.push_str("%%"),
            _ => quoted.push(letter),
        }
    }
    quoted.push('"');
    Ok(quoted)
}

pub fn set_at_login(on: bool) -> Result<()> {
    let entry = entry();
    if !on {
        return match std::fs::remove_file(entry) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        };
    }
    let program = std::env::current_exe()?;
    // An update that came while it was running has replaced the file.
    let program = program.to_string_lossy();
    let program = quoted(Path::new(program.trim_end_matches(" (deleted)")))?;
    std::fs::create_dir_all(entry.parent().context("there is no folder for it")?)?;
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=Trilith\nComment=Widgets for your desktop\n\
         Exec={program}\nIcon=dev.megalith.Trilith\nTerminal=false\n"
    );
    Ok(std::fs::write(entry, text)?)
}

/// Goes on in the background when started from a terminal, which would end it
/// by closing. Returns whether this process is done.
pub fn detach() -> Result<bool> {
    if !std::io::stdout().is_terminal() {
        return Ok(false);
    }
    let folder = config::state();
    std::fs::create_dir_all(&folder)?;
    let path = folder.join("log");
    let log = File::create(&path)?;
    Command::new(std::env::current_exe()?)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .process_group(0)
        .spawn()?;
    println!(
        "Trilith runs in the background now. Its log is {}\n\
         To keep it in this terminal, use: trilith run",
        path.display()
    );
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_quoted() {
        let quoted = |path: &str| quoted(Path::new(path)).unwrap();
        assert_eq!(quoted("/usr/bin/trilith"), "\"/usr/bin/trilith\"");
        assert_eq!(quoted("/a b/100%/$x"), "\"/a b/100%%/\\\\$x\"");
    }

    #[test]
    fn hidden_entries_are_off() {
        assert!(is_on("[Desktop Entry]\nExec=trilith"));
        assert!(!is_on("[Desktop Entry]\nHidden=true\nExec=trilith"));
    }
}
