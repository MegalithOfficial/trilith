//! `.trilith` files: a widget, a design or a style that is ready to run, packed
//! as a zip. Whoever made one can't be trusted, so nothing in it gets to choose
//! where it is written, and it is read completely before any of it is used.

use crate::{
    config::{data, shared},
    tile::style,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
};
use trilith_runtime::{DesignManifest, Manifest, Runtime, manifest::check_id};

const LARGEST: u64 = 64 << 20;
const MOST_FILES: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Widget,
    Design,
    Style,
}

#[derive(Clone, Debug)]
pub enum About {
    Widget(Box<Manifest>),
    Design(DesignManifest),
    Style { id: String, name: String },
}

/// What was in a file, checked but not installed.
#[derive(Clone, Debug)]
pub struct Bundle {
    pub about: About,
    files: Vec<(String, Vec<u8>)>,
}

/// Where something came from, kept next to it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Origin {
    /// Such as `someone/their-widgets`. Empty for one from a file.
    pub repository: String,
    #[serde(default)]
    pub version: String,
}

pub fn is_plain(name: &str) -> bool {
    !name.starts_with('.')
        && (1..=100).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_. ".contains(&byte))
}

fn belongs(name: &str) -> bool {
    match name.split_once('/') {
        Some(("fonts" | "images", file)) => is_plain(file),
        Some(("icons", _)) => trilith_icons::is_file(name),
        Some(_) => false,
        None => matches!(
            name,
            "widget.toml" | "widget.wasm" | "design.toml" | "design.wasm" | "style.toml"
        ),
    }
}

impl Bundle {
    /// `id` is what a style will be called; the others know that themselves.
    pub fn read(bytes: &[u8], id: &str) -> Result<Self> {
        let mut archive =
            zip::ZipArchive::new(Cursor::new(bytes)).context("this isn't a .trilith file")?;
        ensure!(
            archive.len() <= MOST_FILES,
            "there are too many files in it"
        );
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        let mut left = LARGEST;
        for index in 0..archive.len() {
            let file = archive.by_index(index)?;
            if file.is_dir() {
                continue;
            }
            let name = file.name()?.into_owned();
            ensure!(
                belongs(&name) && !files.iter().any(|(other, _)| *other == name),
                "{name:?} doesn't belong in it"
            );
            let mut content = Vec::new();
            // The size it claims to have may be a lie.
            file.take(left + 1).read_to_end(&mut content)?;
            left = left
                .checked_sub(content.len() as u64)
                .context("it is too large")?;
            files.push((name, content));
        }
        Self::check(files, id)
    }

    fn check(files: Vec<(String, Vec<u8>)>, id: &str) -> Result<Self> {
        let text = |name: &str| -> Result<Option<&str>> {
            let file = files.iter().find(|(other, _)| other == name);
            Ok(file
                .map(|(_, content)| std::str::from_utf8(content))
                .transpose()?)
        };
        let about = match (
            text("widget.toml")?,
            text("design.toml")?,
            text("style.toml")?,
        ) {
            (Some(text), None, None) => {
                About::Widget(Manifest::parse(text).context("in widget.toml")?.into())
            }
            (None, Some(text), None) => {
                About::Design(DesignManifest::parse(text).context("in design.toml")?)
            }
            (None, None, Some(text)) => {
                check_id(id)?;
                About::Style {
                    id: id.into(),
                    name: style::name_in(text).context("in style.toml")?,
                }
            }
            _ => bail!("it has to be one widget, one design or one style"),
        };
        let bundle = Self { about, files };
        let wasm = match bundle.kind() {
            Kind::Widget => Some("widget.wasm"),
            Kind::Design => Some("design.wasm"),
            Kind::Style => None,
        };
        for (name, _) in &bundle.files {
            ensure!(
                !name.ends_with(".wasm") || Some(name.as_str()) == wasm,
                "{name:?} doesn't belong in it"
            );
        }
        if let Some(wasm) = wasm {
            ensure!(
                bundle.files.iter().any(|(name, _)| name == wasm),
                "{wasm} is missing"
            );
        }
        Ok(bundle)
    }

    pub fn kind(&self) -> Kind {
        match self.about {
            About::Widget(_) => Kind::Widget,
            About::Design(_) => Kind::Design,
            About::Style { .. } => Kind::Style,
        }
    }

    pub fn id(&self) -> &str {
        match &self.about {
            About::Widget(manifest) => &manifest.id,
            About::Design(manifest) => &manifest.id,
            About::Style { id, .. } => id,
        }
    }

    pub fn name(&self) -> &str {
        match &self.about {
            About::Widget(manifest) => &manifest.name,
            About::Design(manifest) => &manifest.name,
            About::Style { name, .. } => name,
        }
    }

    /// The widget a design is for.
    pub fn widget(&self) -> Option<&str> {
        match &self.about {
            About::Design(manifest) => Some(&manifest.widget),
            _ => None,
        }
    }

    pub fn place(&self) -> PathBuf {
        place(self.kind(), self.id(), self.widget())
    }

    /// Puts it where it is used from, in place of an older one from `origin`.
    /// Compiles it first, so what doesn't work never gets there.
    pub fn install(&self, origin: &Origin, runtime: Option<&Runtime>) -> Result<()> {
        let place = self.place();
        may_replace(self.kind(), self.id(), self.widget(), origin)?;
        let parent = place.parent().context("it is in a folder")?;
        // Ids have no dots, so it can't be in anyone's way.
        let new = parent.join(format!(".new-{}", self.id()));
        let _ = std::fs::remove_dir_all(&new);
        let done = self.write(&new, origin, runtime).and_then(|()| {
            if place.exists() {
                std::fs::remove_dir_all(&place)?;
            }
            Ok(std::fs::rename(&new, &place)?)
        });
        if done.is_err() {
            let _ = std::fs::remove_dir_all(&new);
        }
        done
    }

    fn write(&self, folder: &Path, origin: &Origin, runtime: Option<&Runtime>) -> Result<()> {
        std::fs::create_dir_all(folder)?;
        for (name, content) in &self.files {
            let path = folder.join(name);
            std::fs::create_dir_all(path.parent().context("it is in a folder")?)?;
            std::fs::write(path, content)?;
        }
        std::fs::write(folder.join("origin.toml"), toml::to_string(origin)?)?;
        match (&self.about, runtime) {
            (About::Widget(manifest), Some(runtime)) => {
                runtime.load(&folder.join("widget.wasm"), (**manifest).clone())?;
            }
            (About::Design(manifest), Some(runtime)) => {
                runtime.load_design(&folder.join("design.wasm"), manifest.clone())?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// Where something is once it is installed. The ids have to be checked.
pub fn place(kind: Kind, id: &str, widget: Option<&str>) -> PathBuf {
    data().join(path(kind, id, widget))
}

/// Where something is now: installed by the user, or else part of Trilith.
pub fn find(kind: Kind, id: &str, widget: Option<&str>) -> PathBuf {
    let own = place(kind, id, widget);
    if own.exists() {
        return own;
    }
    shared()
        .map(|shared| shared.join(path(kind, id, widget)))
        .filter(|place| place.exists())
        .unwrap_or(own)
}

fn path(kind: Kind, id: &str, widget: Option<&str>) -> PathBuf {
    match kind {
        Kind::Widget => Path::new("widgets").join(id),
        Kind::Design => Path::new("designs")
            .join(widget.unwrap_or_default())
            .join(id),
        Kind::Style => Path::new("styles").join(id),
    }
}

/// Where the thing in `place` came from. None if it was built here.
pub fn origin(place: &Path) -> Option<Origin> {
    toml::from_str(&std::fs::read_to_string(place.join("origin.toml")).ok()?).ok()
}

/// Two people may choose the same id. The second doesn't get to replace the
/// first, or a clock could turn into something else.
fn may_replace(kind: Kind, id: &str, widget: Option<&str>, new: &Origin) -> Result<()> {
    ensure!(
        kind != Kind::Style || style::built_in().all(|(other, _)| other != id),
        "there is a built-in style with the id {id}"
    );
    let place = find(kind, id, widget);
    if place.exists() {
        ensure!(
            place.starts_with(data()),
            "something else with the id {id} is part of Trilith"
        );
        let same = origin(&place).is_some_and(|old| old.repository == new.repository);
        ensure!(
            same,
            "something else with the id {id} is installed already. Uninstall it first"
        );
    }
    Ok(())
}

/// Packs what is in `folder`, with the program that was built from it.
pub fn pack(folder: &Path, kind: Kind, wasm: Option<&Path>) -> Result<Vec<u8>> {
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut add = |name: String, path: &Path| -> Result<()> {
        ensure!(belongs(&name), "{name:?} can't be in a package. Rename it");
        archive.start_file(name, options)?;
        archive.write_all(&std::fs::read(path)?)?;
        Ok(())
    };
    let (manifest, program) = match kind {
        Kind::Widget => ("widget.toml", "widget.wasm"),
        Kind::Design => ("design.toml", "design.wasm"),
        Kind::Style => ("style.toml", ""),
    };
    add(manifest.into(), &folder.join(manifest))?;
    if let Some(wasm) = wasm {
        add(program.into(), wasm)?;
    }
    for part in ["fonts", "images", "icons"] {
        let files = std::fs::read_dir(folder.join(part)).into_iter().flatten();
        let mut files: Vec<_> = files.flatten().map(|file| file.path()).collect();
        files.sort();
        for file in files.iter().filter(|file| file.is_file()) {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            add(format!("{part}/{name}"), file)?;
        }
    }
    Ok(archive.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            archive
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.write_all(content).unwrap();
        }
        archive.finish().unwrap().into_inner()
    }

    const WIDGET: &[u8] = b"id='a'\nname='A'\nabout=''\nsizes=['2x2']\n\
                            [permissions]\nhosts=['example.com']\n";

    #[test]
    fn a_widget_says_what_it_wants_before_it_is_installed() {
        let bytes = zipped(&[("widget.toml", WIDGET), ("widget.wasm", b"\0asm")]);
        let bundle = Bundle::read(&bytes, "ignored").unwrap();
        assert_eq!((bundle.kind(), bundle.id()), (Kind::Widget, "a"));
        let About::Widget(manifest) = &bundle.about else {
            panic!("it is a widget");
        };
        assert_eq!(manifest.permissions.describe().len(), 1);
    }

    #[test]
    fn nothing_is_written_elsewhere() {
        for name in [
            "../widget.toml",
            "/etc/passwd",
            "fonts/../../a",
            "fonts/.hidden",
            "images/a/b.png",
            "run.sh",
            "origin.toml",
            "design.wasm",
        ] {
            let bytes = zipped(&[
                ("widget.toml", WIDGET),
                ("widget.wasm", b"\0asm"),
                (name, b""),
            ]);
            assert!(Bundle::read(&bytes, "a").is_err(), "{name}");
        }
    }

    #[test]
    fn it_is_one_thing_with_a_harmless_id() {
        assert!(Bundle::read(b"hello", "a").is_err());
        assert!(Bundle::read(&zipped(&[("widget.toml", WIDGET)]), "a").is_err());
        let style = zipped(&[(
            "style.toml",
            include_bytes!("../../../../styles/ink/style.toml"),
        )]);
        assert_eq!(Bundle::read(&style, "mine").unwrap().id(), "mine");
        assert!(Bundle::read(&style, "../mine").is_err());
    }
}
