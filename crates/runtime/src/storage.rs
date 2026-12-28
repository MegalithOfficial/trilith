//! What widgets keep. Each one on the desktop has a folder of its own, so two
//! notes widgets have two sets of notes.

use anyhow::{Result, ensure};
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

const LARGEST: usize = 1 << 20;
const MOST_NAMES: usize = 64;

/// Whose folder it is.
#[derive(Clone, Copy)]
pub struct Owner<'a> {
    pub widget: &'a str,
    pub instance: &'a str,
}

#[derive(Clone)]
pub struct Storage {
    root: PathBuf,
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().expect("files live in a folder"))?;
    // Write, then rename, so a crash never leaves half a file behind.
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, bytes)?;
    Ok(fs::rename(&temporary, path)?)
}

impl Storage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn path(&self, owner: Owner, name: &str) -> Option<PathBuf> {
        // The name comes from the widget and the instance from the settings:
        // no dots and no slashes.
        let harmless = |name: &str| {
            !name.is_empty()
                && name.len() <= 64
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        };
        (harmless(name) && harmless(owner.instance)).then(|| {
            self.root
                .join("kept")
                .join(owner.widget)
                .join(owner.instance)
                .join(name)
                .with_extension("json")
        })
    }

    pub fn load(&self, owner: Owner, name: &str) -> Option<Vec<u8>> {
        fs::read(self.path(owner, name)?).ok()
    }

    pub fn keep(&self, owner: Owner, name: &str, value: &[u8]) -> Result<()> {
        let path = self.path(owner, name);
        ensure!(
            path.is_some(),
            "a kept name has only letters, digits, - and _"
        );
        ensure!(
            value.len() <= LARGEST,
            "a widget can keep at most 1 MB under a name"
        );
        let path = path.expect("checked above");
        if !path.exists() {
            let names = fs::read_dir(path.parent().expect("it has a folder"))
                .map_or(0, |entries| entries.count());
            ensure!(
                names < MOST_NAMES,
                "a widget can keep at most {MOST_NAMES} names"
            );
        }
        write(&path, value)
    }

    fn cache(&self, key: &str) -> PathBuf {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        self.root
            .join("cache")
            .join(format!("{:016x}", hasher.finish()))
    }

    pub(crate) fn remembered(&self, key: &str) -> Option<Vec<u8>> {
        fs::read(self.cache(key)).ok()
    }

    pub(crate) fn remember(&self, key: &str, body: &[u8]) {
        // Only a convenience: without it the widget waits for the network.
        let _ = write(&self.cache(key), body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widgets_stay_in_their_own_folder() {
        let folder = tempfile::tempdir().unwrap();
        let storage = Storage::new(folder.path());
        let owner = |widget, instance| Owner { widget, instance };
        let (work, home) = (owner("notes", "work"), owner("notes", "home"));
        storage.keep(work, "list", b"1").unwrap();
        assert_eq!(storage.load(work, "list").unwrap(), b"1");
        assert_eq!(storage.load(home, "list"), None);
        assert_eq!(storage.load(owner("other", "work"), "list"), None);
        for name in ["../b/list", "", "a/b", "..", "x.y"] {
            assert!(storage.keep(work, name, b"").is_err(), "{name}");
            assert!(
                storage.keep(owner("notes", name), "list", b"").is_err(),
                "{name}"
            );
        }
        assert!(storage.keep(work, "big", &vec![0; LARGEST + 1]).is_err());
    }
}
