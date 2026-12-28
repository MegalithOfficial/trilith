//! `trilith install`.

use crate::{
    config,
    packages::{
        build,
        bundle::{About, Bundle, Origin},
    },
    tile::style,
};
use anyhow::Result;
use std::path::Path;
use trilith_runtime::{DesignManifest, Manifest, manifest::Permissions};

/// Adds the widget, design or style in `folder` to the ones that can be used.
pub fn install(folder: &Path) -> Result<()> {
    if folder.is_file() {
        let name = folder.file_stem().unwrap_or_default().to_string_lossy();
        let bundle = Bundle::read(&std::fs::read(folder)?, &name)?;
        let origin = Origin {
            repository: String::new(),
            version: String::new(),
        };
        bundle.install(&origin, None)?;
        println!("Installed {}.", bundle.name());
        if let About::Widget(manifest) = &bundle.about {
            say(&manifest.permissions);
        }
        return Ok(());
    }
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
        copy(folder, &place, &["fonts", "images"])?;
        let _ = std::fs::remove_file(place.join("origin.toml"));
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
    copy(folder, &place, &["icons"])?;
    // It isn't what someone published any more.
    let _ = std::fs::remove_file(place.join("origin.toml"));
    println!("Installed {}.", manifest.name);
    say(&manifest.permissions);
    Ok(())
}

fn copy(from: &Path, to: &Path, folders: &[&str]) -> Result<()> {
    for folder in folders {
        let files = std::fs::read_dir(from.join(folder)).into_iter().flatten();
        for file in files.flatten().filter(|file| file.path().is_file()) {
            std::fs::create_dir_all(to.join(folder))?;
            std::fs::copy(file.path(), to.join(folder).join(file.file_name()))?;
        }
    }
    Ok(())
}

fn say(permissions: &Permissions) {
    println!("It can:");
    let can = permissions.describe();
    if can.is_empty() {
        println!("  only show things");
    }
    for line in can {
        println!("  {}", line.text);
    }
}
