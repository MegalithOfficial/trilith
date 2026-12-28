//! `trilith install`.

use crate::{config, packages::build, tile::style};
use anyhow::Result;
use std::path::Path;
use trilith_runtime::{DesignManifest, Manifest};

/// Adds the widget, design or style in `folder` to the ones that can be used.
pub fn install(folder: &Path) -> Result<()> {
    if folder.join("style.toml").exists() {
        return style::install(folder);
    }
    if folder.join("design.toml").exists() {
        let manifest = DesignManifest::read(&folder.join("design.toml"))?;
        let place = config::data()
            .join("designs")
            .join(&manifest.widget)
            .join(&manifest.id);
        build::release(folder, &place.join("design.wasm"))?;
        std::fs::copy(folder.join("design.toml"), place.join("design.toml"))?;
        for kind in ["fonts", "images"] {
            for file in std::fs::read_dir(folder.join(kind))
                .into_iter()
                .flatten()
                .flatten()
            {
                std::fs::create_dir_all(place.join(kind))?;
                std::fs::copy(file.path(), place.join(kind).join(file.file_name()))?;
            }
        }
        println!(
            "Installed the design {} for {}.",
            manifest.name, manifest.widget
        );
        return Ok(());
    }
    let manifest = Manifest::read(&folder.join("widget.toml"))?;
    let place = config::data().join("widgets").join(&manifest.id);
    build::release(folder, &place.join("widget.wasm"))?;
    std::fs::copy(folder.join("widget.toml"), place.join("widget.toml"))?;
    println!("Installed {}. It can:", manifest.name);
    let can = manifest.permissions.describe();
    if can.is_empty() {
        println!("  only show things");
    }
    for line in can {
        println!("  {line}");
    }
    Ok(())
}
