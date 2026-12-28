//! What is installed.

pub mod build;
pub mod bundle;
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

/// A style to choose.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
}

/// The folders in `place`, those of the user and those that came with Trilith.
/// The user's go first, in place of others with the same name.
fn folders(place: &Path) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    for root in [Some(data()), shared()].into_iter().flatten() {
        let entries = std::fs::read_dir(root.join(place)).into_iter().flatten();
        for path in entries.flatten().map(|entry| entry.path()) {
            let name = path.file_name().unwrap_or_default();
            // One with a dot is still being written.
            let done = path.is_dir() && !name.as_encoded_bytes().starts_with(b".");
            if done && folders.iter().all(|other| other.file_name() != Some(name)) {
                folders.push(path);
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

/// Whether the user installed this widget, so that it can go again.
pub fn is_own(id: &str) -> bool {
    bundle::place(Kind::Widget, id, None).exists()
}

/// The designs that can draw `widget`.
pub fn designs(widget: &Manifest) -> Vec<DesignManifest> {
    let mut designs: Vec<_> = folders(&Path::new("designs").join(&widget.id))
        .into_iter()
        .filter_map(|folder| DesignManifest::read(&folder.join("design.toml")).ok())
        .filter(|design| design.check(widget).is_ok())
        .collect();
    designs.sort_by_key(|design| design.name.to_lowercase());
    designs
}

/// The built-in styles, then people's own.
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

/// Deletes a widget and the designs made for it. What it kept stays, in case
/// it comes back.
pub fn uninstall(id: &str) -> anyhow::Result<()> {
    remove(Kind::Widget, id, None)?;
    delete(&data().join("designs").join(id))
}

/// Deletes one thing that is installed. A built-in style is back then.
pub fn remove(kind: Kind, id: &str, widget: Option<&str>) -> anyhow::Result<()> {
    // They end up in a path.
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
