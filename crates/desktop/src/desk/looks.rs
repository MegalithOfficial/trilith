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
    pub style: Option<String>,
    pub sizes: Vec<Size>,
}

impl Look {
    pub fn is_on(&self, slot: &Slot) -> bool {
        self.design == slot.design && (self.design.is_some() || self.style == slot.style)
    }

    pub fn put_on(&self, slot: &mut Slot) {
        (slot.design, slot.style) = (self.design.clone(), self.style.clone());
    }
}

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preview {
    pub size: Size,
    pub scale: f32,
    pub dark: bool,
    pub index: usize,
}

/// It has its own storage, so it can't change what the real widget has saved.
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

pub fn setting(widget: &Manifest, slot: &Slot, name: &str) -> Option<Setting> {
    let default = Setting::from(&widget.settings.get(name)?.default);
    let chosen = slot.settings.get(name).map(Setting::from);
    let same = |value: &Setting| std::mem::discriminant(value) == std::mem::discriminant(&default);
    Some(chosen.filter(same).unwrap_or(default))
}

pub fn typed(now: &Setting, text: String) -> Option<Value> {
    match now {
        Setting::Number(_) => text.replace(',', ".").parse().ok().map(Value::Number),
        _ => Some(Value::Text(text)),
    }
}
