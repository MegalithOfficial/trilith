//! A style is a folder: colours, type, spacing, shapes and motion in a file, and
//! the fonts it needs. It says how parts look and knows nothing about any widget.

use crate::desk::wallpaper::Swatch;
use crate::packages::bundle::{self, Kind};
use anyhow::{Context, Result, anyhow};
use gpui::{App, FontWeight, Hsla, Rgba, SpringConfig, black, white};
use serde::Deserialize;
use std::{
    borrow::Cow,
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    sync::Mutex,
};
use trilith_icons::Weight;
use trilith_runtime::view::Role;

struct BuiltIn {
    id: &'static str,
    text: &'static str,
    fonts: &'static [&'static [u8]],
}

macro_rules! built_in {
    ($id:literal, $($font:literal),*) => {
        BuiltIn {
            id: $id,
            text: include_str!(concat!("../../../../styles/", $id, "/style.toml")),
            fonts: &[$(include_bytes!(concat!("../../../../styles/", $id, "/fonts/", $font))),*],
        }
    };
}

/// Laid out like the folders people make themselves.
const BUILT_IN: [BuiltIn; 3] = [
    built_in!(
        "glass",
        "IBMPlexSans-Regular.ttf",
        "IBMPlexSans-Medium.ttf",
        "IBMPlexSans-SemiBold.ttf"
    ),
    built_in!(
        "blocks",
        "Bricolage-Medium.ttf",
        "Bricolage-SemiBold.ttf",
        "Bricolage-Display.ttf"
    ),
    built_in!("ink", "Arimo-Regular.ttf"),
];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// What people see in the menu.
    pub name: String,
    pub font: String,
    /// How thick the lines of icons are, or whether they are filled.
    #[serde(default)]
    pub icons: Weight,
    pub colors: Colors,
    pub tile: Tile,
    pub text: Texts,
    pub item: Item,
    pub motion: Motion,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Colors {
    pub ink: Color,
    pub quiet: Color,
    pub accent: Color,
    pub warning: Color,
    pub fill: Color,
    pub track: Color,
}

/// How an amount is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gauge {
    /// The background fills up.
    Fill,
    Pie,
    Column,
    Pixels,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    pub back: Option<Color>,
    pub border: Option<Color>,
    #[serde(default)]
    pub radius: f32,
    pub padding: f32,
    pub gap: f32,
    pub tight: f32,
    #[serde(default)]
    pub blur: bool,
    pub gauge: Gauge,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Texts {
    hero: Type,
    title: Type,
    body: Type,
    label: Type,
    quiet: Type,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Type {
    pub size: f32,
    /// Line height: pixels, or a multiple of the size when below 4.
    pub line: f32,
    pub weight: f32,
    pub font: Option<String>,
    /// Take `size` as the largest, and shrink to the space there is.
    #[serde(default)]
    pub fit: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub height: f32,
    pub radius: f32,
    pub gap: f32,
    pub level: Gauge,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    pub stiffness: f32,
    pub damping: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(try_from = "String")]
pub enum Color {
    Fixed(Hsla),
    WallpaperBack,
    WallpaperInk,
    WallpaperAccent,
    Contrast,
}

impl TryFrom<String> for Color {
    type Error = anyhow::Error;

    fn try_from(text: String) -> Result<Self> {
        Ok(match text.as_str() {
            "wallpaper-back" => Self::WallpaperBack,
            "wallpaper-ink" => Self::WallpaperInk,
            "wallpaper-accent" => Self::WallpaperAccent,
            "contrast" => Self::Contrast,
            hex => Self::Fixed(
                Rgba::try_from(hex)
                    .map_err(|_| anyhow!("\"{hex}\" isn't a colour like \"#2a6fcc\""))?
                    .into(),
            ),
        })
    }
}

/// What the colours of a style depend on.
#[derive(Clone, Copy)]
pub struct Surroundings {
    pub swatch: Swatch,
    pub dark: bool,
}

impl Color {
    pub fn on(self, around: &Surroundings) -> Hsla {
        match self {
            Self::Fixed(color) => color,
            Self::WallpaperBack => around.swatch.back,
            Self::WallpaperInk => around.swatch.ink,
            Self::WallpaperAccent => around.swatch.accent,
            Self::Contrast if around.dark => white(),
            Self::Contrast => black(),
        }
    }
}

impl Type {
    pub fn line(&self, size: f32) -> f32 {
        if self.line < 4. {
            self.line * size
        } else {
            self.line
        }
    }

    pub fn weight(&self) -> FontWeight {
        FontWeight(self.weight)
    }
}

impl Motion {
    /// `speed` below 1 is slow motion.
    pub fn spring(self, speed: f32) -> SpringConfig {
        SpringConfig::new(self.stiffness * speed * speed, self.damping * speed, 1.)
    }
}

/// The ids and names of the styles that come with Trilith.
pub fn built_in() -> impl Iterator<Item = (&'static str, String)> {
    BUILT_IN.iter().map(|style| {
        let name = toml::from_str::<Style>(style.text).map(|style| style.name);
        (style.id, name.unwrap_or_else(|_| style.id.into()))
    })
}

/// What the style in `folder` is called, if it is one that works.
pub fn name(folder: &Path) -> Option<String> {
    let text = std::fs::read_to_string(folder.join("style.toml")).ok()?;
    name_in(&text).ok()
}

/// The same for a style that isn't in a folder yet.
pub fn name_in(text: &str) -> Result<String> {
    Ok(toml::from_str::<Style>(text)?.name)
}

impl Style {
    /// Finds a style by its id. People's own styles win over the built-in ones,
    /// so those can be changed.
    pub fn load(id: &str, cx: &App) -> Result<Self> {
        let folder = bundle::find(Kind::Style, id, None);
        if folder.join("style.toml").exists() {
            return Self::read(&folder, cx);
        }
        let style = BUILT_IN
            .iter()
            .find(|style| style.id == id)
            .with_context(|| format!("there is no style called {id}"))?;
        let fonts = style
            .fonts
            .iter()
            .map(|font| Cow::Borrowed(*font))
            .collect();
        Self::parse(style.text, fonts, cx).with_context(|| format!("in the style {id}"))
    }

    /// Reads a style and the fonts it brings along. A style is a folder with a
    /// `style.toml` and, if it needs any, a `fonts` folder.
    pub fn read(folder: &Path, cx: &App) -> Result<Self> {
        let path = folder.join("style.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("couldn't read {}", path.display()))?;
        Self::parse(&text, fonts(folder)?, cx).with_context(|| format!("in {}", path.display()))
    }

    fn parse(text: &str, fonts: Vec<Cow<'static, [u8]>>, cx: &App) -> Result<Self> {
        let style: Self = toml::from_str(text)?;
        if !add_fonts(fonts, cx)? {
            return Ok(style);
        }
        let known = cx.text_system().all_font_names();
        for name in style.fonts() {
            // Say so, or it would quietly look like another font.
            if !known.iter().any(|font| font == name) {
                eprintln!(
                    "trilith: the style {} uses the font \"{name}\", which isn't in its fonts \
                     folder or installed",
                    style.name
                );
            }
        }
        Ok(style)
    }

    fn fonts(&self) -> impl Iterator<Item = &String> {
        let texts = &self.text;
        let types = [
            &texts.hero,
            &texts.title,
            &texts.body,
            &texts.label,
            &texts.quiet,
        ];
        std::iter::once(&self.font).chain(types.into_iter().filter_map(|kind| kind.font.as_ref()))
    }

    /// The same look for a picture of another size.
    pub fn scaled(&self, scale: f32) -> Self {
        let mut style = self.clone();
        let (tile, text, item) = (&mut style.tile, &mut style.text, &mut style.item);
        for length in [
            &mut tile.radius,
            &mut tile.padding,
            &mut tile.gap,
            &mut tile.tight,
            &mut item.height,
            &mut item.radius,
            &mut item.gap,
        ] {
            *length *= scale;
        }
        for kind in [
            &mut text.hero,
            &mut text.title,
            &mut text.body,
            &mut text.label,
            &mut text.quiet,
        ] {
            // Below 4 it is a multiple already.
            if kind.line >= 4. {
                kind.line /= kind.size;
            }
            kind.size *= scale;
        }
        style
    }

    pub fn text(&self, role: Role) -> &Type {
        match role {
            Role::Hero => &self.text.hero,
            Role::Title => &self.text.title,
            Role::Body => &self.text.body,
            Role::Label => &self.text.label,
            Role::Quiet => &self.text.quiet,
        }
    }
}

/// Makes fonts known to GPUI, unless they are. Adding them again would make it
/// forget how all text on screen is laid out. Returns whether any were new.
pub fn add_fonts(mut fonts: Vec<Cow<'static, [u8]>>, cx: &App) -> Result<bool> {
    static KNOWN: Mutex<Option<HashSet<u64>>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(|known| known.into_inner());
    let known = known.get_or_insert_default();
    let sum = |font: &[u8]| {
        let mut hasher = DefaultHasher::new();
        font.hash(&mut hasher);
        hasher.finish()
    };
    fonts.retain(|font| !known.contains(&sum(font)));
    if fonts.is_empty() {
        return Ok(false);
    }
    let sums: Vec<_> = fonts.iter().map(|font| sum(font)).collect();
    cx.text_system().add_fonts(fonts)?;
    known.extend(sums);
    Ok(true)
}

/// Every font file in the `fonts` folder of a style or design.
pub fn fonts(folder: &Path) -> Result<Vec<Cow<'static, [u8]>>> {
    let Ok(entries) = std::fs::read_dir(folder.join("fonts")) else {
        return Ok(Vec::new());
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_font(path))
        .map(|path| {
            let bytes = std::fs::read(&path)
                .with_context(|| format!("couldn't read {}", path.display()))?;
            Ok(Cow::Owned(bytes))
        })
        .collect()
}

fn is_font(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| ["ttf", "otf", "ttc"].contains(&extension.to_lowercase().as_str()))
}

/// Checks the style in `folder` and copies it to where styles are looked up.
pub fn install(folder: &Path) -> Result<()> {
    let folder = folder.canonicalize()?;
    let id = folder.file_name().context("a style needs a folder")?;
    let text = std::fs::read_to_string(folder.join("style.toml"))?;
    let style: Style = toml::from_str(&text)
        .with_context(|| format!("in {}", folder.join("style.toml").display()))?;
    let place = crate::config::data().join("styles").join(id);
    std::fs::create_dir_all(place.join("fonts"))?;
    let mut count = 0;
    for entry in std::fs::read_dir(folder.join("fonts"))
        .into_iter()
        .flatten()
        .flatten()
    {
        // Licences come along with the fonts.
        std::fs::copy(entry.path(), place.join("fonts").join(entry.file_name()))?;
        count += usize::from(is_font(&entry.path()));
    }
    std::fs::write(place.join("style.toml"), text)?;
    // It isn't what someone published any more.
    let _ = std::fs::remove_file(place.join("origin.toml"));
    println!("Installed the style {} with {count} fonts.", style.name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_styles_parse() {
        for BuiltIn { id, text, fonts } in BUILT_IN {
            assert!(!fonts.is_empty());
            toml::from_str::<Style>(text).unwrap_or_else(|error| panic!("{id}: {error}"));
        }
    }
}
