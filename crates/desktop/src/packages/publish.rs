//! `trilith pack`: makes the files that go into a release.

use crate::packages::{
    build,
    bundle::{self, Bundle, Kind},
    store::{Entry, Index, TOPIC},
};
use anyhow::{Context, Result, ensure};
use std::path::Path;

/// Packs `folders` into the folder `place`.
pub fn pack(folders: &[impl AsRef<Path>], place: &Path) -> Result<()> {
    std::fs::create_dir_all(place)?;
    let mut index = Index::default();
    for folder in folders {
        let folder = folder.as_ref();
        let entry = one(folder, place).with_context(|| format!("in {}", folder.display()))?;
        println!(
            "Packed {} into {}.",
            entry.name,
            place.join(&entry.file).display()
        );
        ensure!(
            index.packages.iter().all(|other| other.file != entry.file),
            "there are two with the name {}",
            entry.file
        );
        index.packages.push(entry);
    }
    std::fs::write(place.join("trilith.toml"), toml::to_string_pretty(&index)?)?;
    println!(
        "\nTo publish, add all files in dist/ to a release on GitHub and give the \
         repository the topic {TOPIC}."
    );
    Ok(())
}

fn one(folder: &Path, place: &Path) -> Result<Entry> {
    let (kind, wasm) = if folder.join("widget.toml").exists() {
        (Kind::Widget, true)
    } else if folder.join("design.toml").exists() {
        (Kind::Design, true)
    } else {
        ensure!(
            folder.join("style.toml").exists(),
            "there is no widget.toml, design.toml or style.toml"
        );
        (Kind::Style, false)
    };
    let program = place.join(".building.wasm");
    if wasm {
        build::release(folder, &program)?;
    }
    let bytes = bundle::pack(folder, kind, wasm.then_some(&program));
    if wasm {
        std::fs::remove_file(&program)?;
    }
    let bytes = bytes?;
    let folder = folder.canonicalize()?;
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    // The same checks as for people who install it.
    let bundle = Bundle::read(&bytes, &name)?;
    let id = bundle.id().to_owned();
    let stem = match bundle.widget() {
        Some(widget) => format!("{widget}-{id}"),
        None => id.clone(),
    };
    let file = format!("{stem}.trilith");
    std::fs::write(place.join(&file), bytes)?;
    let mut picture = None;
    if folder.join("preview.png").exists() {
        let file = format!("{stem}.png");
        std::fs::copy(folder.join("preview.png"), place.join(&file))?;
        picture = Some(file);
    } else {
        println!(
            "{} has no preview.png, so people won't see it.",
            bundle.name()
        );
    }
    let (about, description, version) = match &bundle.about {
        bundle::About::Widget(manifest) => (
            manifest.about.clone(),
            manifest.description.clone(),
            manifest.version.clone(),
        ),
        bundle::About::Design(manifest) => (manifest.about.clone(), String::new(), String::new()),
        bundle::About::Style { .. } => Default::default(),
    };
    Ok(Entry {
        kind,
        name: bundle.name().into(),
        about,
        description,
        version,
        widget: bundle.widget().map(str::to_owned),
        file,
        picture,
        id,
    })
}
