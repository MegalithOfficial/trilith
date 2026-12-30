pub mod build;
pub mod bundle;
pub mod create;
pub mod install;
pub mod publish;
pub mod store;
pub mod update;

use crate::{
    config::{data, shared},
    tile::style,
};
use bundle::Kind;
use std::path::{Path, PathBuf};
use trilith_runtime::{DesignManifest, Manifest, manifest::check_id};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
}

/// Which of two packages with the same id to use. The user's goes first, unless
/// they have built it before this version of Trilith, which may not run it.
fn choose(own: PathBuf, shared: PathBuf) -> PathBuf {
    let built = |folder: &Path| {
        let programs = ["widget.wasm", "design.wasm"].map(|name| folder.join(name));
        programs
            .iter()
            .find_map(|program| program.metadata().ok()?.modified().ok())
    };
    if bundle::origin(&own).is_none() && built(&own) < built(&shared) {
        shared
    } else {
        own
    }
}

pub fn folders(place: &Path) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    for root in [Some(data()), shared()].into_iter().flatten() {
        let entries = std::fs::read_dir(root.join(place)).into_iter().flatten();
        for path in entries.flatten().map(|entry| entry.path()) {
            let name = path.file_name().unwrap_or_default();
            // `Bundle::install` unpacks into a folder that starts with a dot.
            if !path.is_dir() || name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            match folders
                .iter_mut()
                .find(|other| other.file_name() == Some(name))
            {
                Some(own) => *own = choose(std::mem::take(own), path),
                None => folders.push(path),
            }
        }
    }
    folders
}

pub fn widgets() -> Vec<Manifest> {
    let mut widgets: Vec<_> = folders(Path::new("widgets"))
        .into_iter()
        .filter_map(|folder| Manifest::read(&folder.join("widget.toml")).ok())
        .collect();
    widgets.sort_by_key(|widget| widget.name.to_lowercase());
    widgets
}

pub fn widget(id: &str) -> Option<Manifest> {
    Manifest::read(&bundle::find(Kind::Widget, id, None).join("widget.toml")).ok()
}

pub fn is_own(id: &str) -> bool {
    bundle::place(Kind::Widget, id, None).exists()
}

pub fn designs(widget: &Manifest) -> Vec<DesignManifest> {
    let mut designs: Vec<_> = folders(&Path::new("designs").join(&widget.id))
        .into_iter()
        .filter_map(|folder| DesignManifest::read(&folder.join("design.toml")).ok())
        .filter(|design| design.check(widget).is_ok())
        .collect();
    designs.sort_by_key(|design| design.name.to_lowercase());
    designs
}

pub fn styles() -> Vec<Entry> {
    let mut styles: Vec<_> = style::built_in()
        .map(|(id, name)| Entry {
            id: id.into(),
            name,
        })
        .collect();
    let own = folders(Path::new("styles"))
        .into_iter()
        .filter_map(|folder| {
            let id = folder.file_name()?.to_str()?.to_owned();
            let name = style::name(&folder)?;
            Some(Entry { id, name })
        });
    let mut own: Vec<_> = own.collect();
    own.sort_by_key(|style| style.name.to_lowercase());
    for style in own {
        match styles.iter_mut().find(|other| other.id == style.id) {
            Some(other) => *other = style,
            None => styles.push(style),
        }
    }
    styles
}

/// The styles the user made. Changes to downloaded ones would be lost with
/// their next version.
pub fn own_styles() -> Vec<Entry> {
    let mut styles = styles();
    styles.retain(|style| {
        let place = bundle::place(Kind::Style, &style.id, None);
        place.exists() && bundle::origin(&place).is_none_or(|origin| origin.repository.is_empty())
    });
    styles
}

/// Its storage is kept.
pub fn uninstall(id: &str) -> anyhow::Result<()> {
    remove(Kind::Widget, id, None)?;
    delete(&data().join("designs").join(id))
}

pub fn remove(kind: Kind, id: &str, widget: Option<&str>) -> anyhow::Result<()> {
    check_id(id)?;
    widget.map(check_id).transpose()?;
    anyhow::ensure!(
        widget.is_some() == (kind == Kind::Design),
        "a design is for a widget"
    );
    delete(&bundle::place(kind, id, widget))
}

fn delete(folder: &Path) -> anyhow::Result<()> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{self, File},
        time::{Duration, SystemTime},
    };

    #[test]
    fn older_builds_give_way_to_newer_ones() {
        let folder = tempfile::tempdir().unwrap();
        let build = |name: &str, hour: u64| {
            let place = folder.path().join(name);
            fs::create_dir_all(&place).unwrap();
            let program = File::create(place.join("widget.wasm")).unwrap();
            let time = SystemTime::UNIX_EPOCH + Duration::from_secs(hour * 3600);
            program.set_modified(time).unwrap();
            place
        };
        let (old, shared, new) = (build("old", 1), build("shared", 2), build("new", 3));
        assert_eq!(choose(old.clone(), shared.clone()), shared);
        assert_eq!(choose(new.clone(), shared.clone()), new);

        let origin = "repository = \"someone/widget\"\nversion = \"1.0\"\n";
        fs::write(old.join("origin.toml"), origin).unwrap();
        assert!(bundle::origin(&old).is_some());
        assert_eq!(choose(old.clone(), shared), old);
    }
}
