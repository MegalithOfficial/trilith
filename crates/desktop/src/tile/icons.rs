//! The icons a widget brings along.

use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

const LARGEST: u64 = 64 << 10;

/// Reads icons of a widget when they are first shown.
#[derive(Default)]
pub struct Icons {
    folder: PathBuf,
    known: RefCell<HashMap<String, Option<Arc<[u8]>>>>,
}

impl Icons {
    pub fn of(folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
            known: RefCell::default(),
        }
    }

    /// The file called `path`, such as `icons/leaf.svg`. The path comes from
    /// the widget, so it can't be trusted.
    pub fn get(&self, path: &str) -> Option<Arc<[u8]>> {
        if !trilith_icons::is_file(path) {
            return None;
        }
        let mut known = self.known.borrow_mut();
        if let Some(icon) = known.get(path) {
            return icon.clone();
        }
        // A widget could make up names forever.
        if known.len() > 200 {
            known.clear();
        }
        let file = self.folder.join(path);
        let icon = std::fs::metadata(&file)
            .ok()
            .filter(|about| about.is_file() && about.len() <= LARGEST)
            .and_then(|_| std::fs::read(&file).ok())
            .map(Arc::from);
        if icon.is_none() {
            eprintln!("trilith: {} is missing or too large", file.display());
        }
        known.insert(path.into(), icon.clone());
        icon
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_icons_are_read() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("icons")).unwrap();
        for name in ["icons/leaf.svg", "secret.svg"] {
            std::fs::write(folder.path().join(name), "<svg/>").unwrap();
        }
        let large = vec![b' '; LARGEST as usize + 1];
        std::fs::write(folder.path().join("icons/large.svg"), large).unwrap();
        let icons = Icons::of(folder.path());
        assert_eq!(icons.get("icons/leaf.svg").unwrap().as_ref(), b"<svg/>");
        assert!(icons.get("icons/../secret.svg").is_none());
        assert!(icons.get("icons/large.svg").is_none());
        assert!(icons.get("icons/missing.svg").is_none());
    }
}
