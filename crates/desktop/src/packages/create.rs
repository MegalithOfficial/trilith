use super::bundle::{self, Kind};
use crate::tile::style;
use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};
use toml_edit::DocumentMut;

/// Starts a new style in the folder `styles` as a copy of `from`. Returns its
/// id.
pub fn style(styles: &Path, from: &str) -> Result<String> {
    let taken = |id: &str| styles.join(id).exists() || style::is_built_in(id);
    let (name, id) = (1..)
        .map(|number| match number {
            1 => ("My style".to_owned(), "my-style".to_owned()),
            _ => (format!("My style {number}"), format!("my-style-{number}")),
        })
        .find(|(_, id)| !taken(id))
        .context("there is always another number")?;
    let folder = styles.join(&id);
    let text = copy(&folder, from, &name)?;
    std::fs::write(folder.join("style.toml"), text)?;
    Ok(id)
}

/// Copies the fonts of the style `from` into `folder`. Returns its `style.toml`
/// with another name.
pub fn copy(folder: &Path, from: &str, name: &str) -> Result<String> {
    let original = bundle::find(Kind::Style, from, None);
    let (text, fonts) = if original.join("style.toml").exists() {
        let text = std::fs::read_to_string(original.join("style.toml"))?;
        (text, style::font_files(&original)?)
    } else {
        style::built_in_files(from).with_context(|| format!("there is no style called {from}"))?
    };
    let mut document: DocumentMut = text.parse()?;
    document["name"] = toml_edit::value(name);
    std::fs::create_dir_all(folder.join("fonts"))?;
    for (name, bytes) in fonts {
        std::fs::write(folder.join("fonts").join(name), bytes)?;
    }
    Ok(document.to_string())
}

/// Brings the built-in fonts that a style uses into `folder` and takes out the
/// ones it doesn't use. Other fonts stay.
pub fn settle_fonts(folder: &Path, used: &[&str]) -> Result<()> {
    std::fs::create_dir_all(folder.join("fonts"))?;
    for (id, _) in style::built_in() {
        let (_, files) = style::built_in_files(id).context("it is built in")?;
        let families = files.iter().filter_map(|(_, bytes)| style::family(bytes));
        let wanted = families.into_iter().any(|name| used.contains(&&*name));
        for (name, bytes) in files {
            let path = folder.join("fonts").join(name);
            let there = std::fs::read(&path).ok();
            if wanted && there.is_none() {
                std::fs::write(&path, bytes)?;
            } else if !wanted && there == Some(bytes) {
                std::fs::remove_file(&path)?;
            }
        }
    }
    Ok(())
}

/// Copies fonts into the style in `folder`. Returns the name of the first one.
pub fn add_fonts(folder: &Path, files: &[PathBuf]) -> Result<String> {
    let mut fonts = Vec::new();
    for file in files {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        ensure!(style::is_font(file), "{name} isn't a TTF or OTF font");
        let bytes = std::fs::read(file)?;
        let family =
            style::family(&bytes).with_context(|| format!("{name} can't be read as a font"))?;
        // Packages only take plain file names.
        let name = name.replace(
            |letter: char| !letter.is_ascii_alphanumeric() && letter != '.',
            "-",
        );
        fonts.push((
            name.trim_start_matches(['.', '-']).to_owned(),
            bytes,
            family,
        ));
    }
    let family = fonts.first().context("no font was chosen")?.2.clone();
    std::fs::create_dir_all(folder.join("fonts"))?;
    for (name, bytes, _) in fonts {
        std::fs::write(folder.join("fonts").join(name), bytes)?;
    }
    Ok(family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_styles_can_be_packed_with_their_fonts() {
        let styles = tempfile::tempdir().unwrap();
        assert_eq!(style(styles.path(), "paper").unwrap(), "my-style");
        assert_eq!(style(styles.path(), "ink").unwrap(), "my-style-2");
        let folder = styles.path().join("my-style-2");
        assert_eq!(style::name(&folder).unwrap(), "My style 2");

        let font = styles.path().join("Ünusual name (1).ttf");
        let original = "../../styles/terminal/fonts/JetBrainsMono-Bold.ttf";
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join(original), &font).unwrap();
        let family = add_fonts(&folder, &[font]).unwrap();
        assert_eq!(family, "Trilith JetBrains Mono");
        assert!(add_fonts(&folder, &[folder.join("style.toml")]).is_err());

        settle_fonts(&folder, &["Trilith Newsreader", &family]).unwrap();
        let fonts = folder.join("fonts");
        assert!(fonts.join("OFL-Newsreader.txt").exists());
        assert!(!fonts.join("OFL-Arimo.txt").exists());
        settle_fonts(&folder, &[]).unwrap();
        assert_eq!(style::font_files(&folder).unwrap().len(), 1);

        let packed = bundle::pack(&folder, Kind::Style, None).unwrap();
        bundle::Bundle::read(&packed, "my-style-2").unwrap();
    }
}
