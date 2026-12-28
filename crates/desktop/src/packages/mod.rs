//! What is installed.

pub mod build;
pub mod install;

use crate::{config::data, tile::style};
use std::path::{Path, PathBuf};
use trilith_runtime::{DesignManifest, Manifest};

/// A style to choose.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
}

fn folders(place: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(place).into_iter().flatten().flatten();
    entries
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

pub fn widgets() -> Vec<Manifest> {
    let mut widgets: Vec<_> = folders(&data().join("widgets"))
        .into_iter()
        .filter_map(|folder| Manifest::read(&folder.join("widget.toml")).ok())
        .collect();
    widgets.sort_by_key(|widget| widget.name.to_lowercase());
    widgets
}

pub fn widget(id: &str) -> Option<Manifest> {
    Manifest::read(&data().join("widgets").join(id).join("widget.toml")).ok()
}

/// The designs that can draw `widget`.
pub fn designs(widget: &Manifest) -> Vec<DesignManifest> {
    let mut designs: Vec<_> = folders(&data().join("designs").join(&widget.id))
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
    let own = folders(&data().join("styles"))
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
