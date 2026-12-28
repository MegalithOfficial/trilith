//! What a widget can look like, and small pictures of it that are alive.

use crate::{
    config::{Slot, Value},
    desk::{self, Desk},
    packages,
    tile::{Tile, icons::Icons, style::Surroundings},
};
use anyhow::Result;
use gpui::{App, Entity, prelude::*};
use trilith_runtime::{Manifest, Setting, manifest::Size};

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub name: String,
    pub design: Option<String>,
    /// None for the style everything has.
    pub style: Option<String>,
    pub sizes: Vec<Size>,
}

impl Look {
    pub fn is_on(&self, slot: &Slot) -> bool {
        // A design covers up the style.
        self.design == slot.design && (self.design.is_some() || self.style == slot.style)
    }

    pub fn put_on(&self, slot: &mut Slot) {
        (slot.design, slot.style) = (self.design.clone(), self.style.clone());
    }
}

/// The designs made for a widget, then the styles.
pub fn looks(widget: &Manifest, cx: &App) -> Vec<Look> {
    let designs = packages::designs(widget).into_iter().map(|design| Look {
        name: design.name,
        design: Some(design.id),
        style: None,
        sizes: design.sizes,
    });
    let usual = &cx.global::<Desk>().config.style;
    let styles = packages::styles().into_iter().map(|style| Look {
        name: style.name,
        design: None,
        style: (style.id != *usual).then_some(style.id),
        sizes: widget.sizes.clone(),
    });
    designs.chain(styles).collect()
}

/// How to show a widget that isn't, or not only, on the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preview {
    pub size: Size,
    pub scale: f32,
    pub dark: bool,
    /// Decides on its colours, like its place on the desktop would.
    pub index: usize,
}

/// Runs a widget apart from the ones on the desktop, for as long as the tile is
/// kept. It has a storage of its own, so it can't touch what people wrote.
pub fn preview(slot: &Slot, how: Preview, cx: &mut App) -> Result<Entity<Tile>> {
    let style = desk::load_style(slot, cx)?;
    let (design, files) = desk::wanted_design(slot, cx);
    let desk = cx.global::<Desk>();
    let package = desk::load_widget(&desk.runtime, &slot.id)?;
    let around = Surroundings {
        swatch: desk.palette.tiles[how.index % desk.palette.tiles.len()],
        dark: how.dark,
    };
    let widget = desk.runtime.run(
        &format!("preview-{}", slot.id),
        &package,
        design,
        desk::place(how.size, how.dark, &desk.palette),
        &desk::settings(slot),
    );
    let folder = desk::widget_folder(&slot.id);
    Ok(cx.new(|cx| {
        let mut tile = Tile::new(widget, how.size, style, around, files, cx);
        tile.scale = how.scale;
        tile.icons = Icons::of(&folder);
        tile
    }))
}

/// What a setting is in `slot`, or else by default.
pub fn setting(widget: &Manifest, slot: &Slot, name: &str) -> Option<Setting> {
    let default = Setting::from(&widget.settings.get(name)?.default);
    let chosen = slot.settings.get(name).map(Setting::from);
    let same = |value: &Setting| std::mem::discriminant(value) == std::mem::discriminant(&default);
    Some(chosen.filter(same).unwrap_or(default))
}

/// Turns what people typed into a value of the same kind as `now`.
pub fn typed(now: &Setting, text: String) -> Option<Value> {
    match now {
        Setting::Number(_) => text.replace(',', ".").parse().ok().map(Value::Number),
        _ => Some(Value::Text(text)),
    }
}
