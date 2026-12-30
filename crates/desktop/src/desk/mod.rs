pub mod background;
mod covers;
pub mod layout;
pub mod looks;
pub mod menu;
pub mod remote;
pub mod screens;
pub mod wallpaper;
pub mod x11;

use crate::{
    app,
    arrange::{self, Arranging},
    config::{self, Config, Motion, Slot},
    desk::layout::{Area, Spot, margin},
    desk::screens::Screen,
    desk::wallpaper::{Palette, Wallpaper},
    desk::x11::Role,
    packages::{
        self,
        bundle::{self, Kind},
    },
    tile::scene::Files,
    tile::style::{Style, Surroundings, add_all_fonts},
    tile::{Tile, icons::Icons},
    ui::{self, input},
};
use anyhow::{Context as _, Result};
use async_channel::Receiver;
use gpui::{
    AnyWindowHandle, App, Bounds, ClipboardItem, Entity, Global, Pixels, SystemNotification,
    Window, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind, WindowOptions,
    layer_shell::*, point, prelude::*, px, size,
};
use notify::Watcher;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use trilith_runtime::{
    Design, DesignManifest, Event, Manifest, Package, Place, Runtime, Setting, manifest::Size, web,
};

pub struct Desk {
    pub runtime: Arc<Runtime>,
    pub config: Config,
    /// The main one first. Never empty.
    pub screens: Vec<Screen>,
    pub open: HashMap<String, Open>,
    /// Windows that hide what is behind them.
    covers: Vec<Area>,
    picture: Option<Wallpaper>,
    pub palette: Palette,
    pub menu: Option<AnyWindowHandle>,
    pub app: Option<WindowHandle<app::Shell>>,
    pub arranging: Option<Arranging>,
    pub leaving: bool,
}

impl Global for Desk {}

pub struct Open {
    pub tile: Entity<Tile>,
    pub window: Option<WindowHandle<Tile>>,
    pub manifest: Option<Arc<Manifest>>,
    pub sizes: Vec<Size>,
}

impl Open {
    fn sizes(design: Option<&Design>, manifest: Option<&Manifest>) -> Vec<Size> {
        match (design, manifest) {
            (Some(design), _) => design.manifest.sizes.clone(),
            (None, Some(manifest)) => manifest.sizes.clone(),
            (None, None) => Vec::new(),
        }
    }
}

impl Desk {
    pub fn new(
        runtime: Arc<Runtime>,
        config: Config,
        screens: Vec<Screen>,
        picture: Option<Wallpaper>,
    ) -> Self {
        Self {
            runtime,
            config,
            screens,
            open: HashMap::new(),
            covers: Vec::new(),
            palette: picture.as_ref().map(Wallpaper::palette).unwrap_or_default(),
            picture,
            menu: None,
            app: None,
            arranging: None,
            leaving: false,
        }
    }

    pub fn slot(&self, instance: &str) -> Option<&Slot> {
        self.config
            .widgets
            .iter()
            .find(|slot| slot.instance == instance)
    }

    pub fn manifest(&self, instance: &str) -> Option<Arc<Manifest>> {
        self.open.get(instance)?.manifest.clone()
    }

    pub fn area(&self, slot: &Slot, screen: (f32, f32)) -> Area {
        let size = size_of(slot, self.manifest(&slot.instance).as_deref());
        Area::new((slot.x, slot.y), size, screen)
    }

    /// None while that screen isn't connected.
    pub fn screen_of(&self, slot: &Slot) -> Option<&Screen> {
        match &slot.screen {
            Some(name) => self.screens.iter().find(|screen| screen.name == *name),
            None => self.screens.first(),
        }
    }

    pub fn put(&self, slot: &mut Slot, screen: &Screen, spot: Spot) {
        let is_main = self.screens.first().is_some_and(|main| main == screen);
        slot.screen = (!is_main).then(|| screen.name.clone());
        (slot.x, slot.y) = spot;
    }

    /// In the coordinates that all screens share.
    pub fn placed(&self, slot: &Slot) -> Option<Area> {
        let screen = self.screen_of(slot)?;
        Some(self.area(slot, screen.size()).shifted(screen.origin()))
    }

    /// The areas of the other widgets on a screen.
    pub fn others(&self, except: &str, screen: &Screen) -> Vec<Area> {
        let slots = self.config.widgets.iter();
        slots
            .filter(|slot| slot.instance != except)
            .filter(|slot| self.screen_of(slot).is_some_and(|other| other == screen))
            .map(|slot| self.area(slot, screen.size()))
            .collect()
    }

    pub fn is_mostly_dark(&self) -> bool {
        let picture = self.picture.as_ref();
        picture.is_none_or(|picture| picture.is_dark(0.3, 0.2, 0.7, 0.8))
    }

    fn is_dark(&self, slot: &Slot, size: Size) -> bool {
        let screen = self.screen_of(slot).or(self.screens.first());
        let Some(screen) = screen.map(Screen::size) else {
            return true;
        };
        let area = Area::new((slot.x, slot.y), size, screen);
        self.picture.as_ref().is_none_or(|picture| {
            picture.is_dark(
                (area.left / screen.0).max(0.),
                (area.top / screen.1).max(0.),
                area.right / screen.0,
                area.bottom / screen.1,
            )
        })
    }
}

pub fn place(size: Size, dark: bool, palette: &Palette) -> Place {
    Place {
        columns: size.columns,
        rows: size.rows,
        width: config::width(size),
        height: config::height(size),
        dark,
        colors: palette
            .tiles
            .iter()
            .map(|tile| tile.back.to_rgb().into())
            .collect(),
    }
}

pub fn wallpaper(screens: &[Screen]) -> Option<Wallpaper> {
    let (path, _) = background::current()?;
    let aspect = screens.first().map_or(16. / 9., |screen| {
        let (width, height) = screen.whole.size();
        width / height
    });
    Wallpaper::read(&path, aspect).ok()
}

pub fn widget_folder(id: &str) -> PathBuf {
    bundle::find(Kind::Widget, id, None)
}

pub fn load_widget(runtime: &Runtime, id: &str) -> Result<Package> {
    let folder = widget_folder(id);
    let manifest = Manifest::read(&folder.join("widget.toml"))?;
    runtime.load(&folder.join("widget.wasm"), manifest)
}

fn compile_design(runtime: &Runtime, folder: &Path) -> Result<Design> {
    let manifest = DesignManifest::read(&folder.join("design.toml"))?;
    runtime.load_design(&folder.join("design.wasm"), manifest)
}

fn load_design(runtime: &Runtime, widget: &str, id: &str, cx: &App) -> Result<(Design, Files)> {
    let folder = bundle::find(Kind::Design, id, Some(widget));
    let design = compile_design(runtime, &folder)?;
    Ok((design, Files::load(&folder, cx)?))
}

/// The runtime keeps what it has compiled, so loading it afterwards is quick.
/// That also reports what is wrong with it.
pub fn compile(runtime: &Runtime, widget: &str, design: Option<&str>) {
    let _ = load_widget(runtime, widget);
    if let Some(id) = design {
        let _ = compile_design(runtime, &bundle::find(Kind::Design, id, Some(widget)));
    }
}

pub fn load_style(slot: &Slot, cx: &App) -> Result<Style> {
    let wanted = slot
        .style
        .as_ref()
        .unwrap_or(&cx.global::<Desk>().config.style);
    Style::load(wanted, cx).or_else(|error| {
        eprintln!("trilith: {error:#}");
        Style::load("glass", cx)
    })
}

pub fn wanted_design(slot: &Slot, cx: &App) -> (Option<Design>, Files) {
    let Some(id) = &slot.design else {
        return Default::default();
    };
    match load_design(&cx.global::<Desk>().runtime, &slot.id, id, cx) {
        Ok((design, files)) => (Some(design), files),
        Err(error) => {
            eprintln!(
                "trilith: {} goes without its design: {error:#}",
                slot.instance
            );
            Default::default()
        }
    }
}

pub fn settings(slot: &Slot) -> BTreeMap<String, Setting> {
    let settings = slot.settings.iter();
    settings
        .map(|(name, value)| (name.clone(), value.into()))
        .collect()
}

pub fn size_of(slot: &Slot, manifest: Option<&Manifest>) -> Size {
    let asked = slot.size.clone().and_then(|size| Size::try_from(size).ok());
    asked
        .or_else(|| manifest.map(|manifest| manifest.sizes[0]))
        .unwrap_or(Size {
            columns: 2,
            rows: 2,
        })
}

fn add(index: usize, slot: &Slot, cx: &mut App) -> Result<()> {
    let arranging = cx.global_mut::<Desk>().arranging.as_mut();
    if let Some((before, open)) = arranging.and_then(|now| now.aside.remove(&slot.instance)) {
        let desk = cx.global_mut::<Desk>();
        desk.open.insert(slot.instance.clone(), open);
        return change(&before, slot, true, cx);
    }
    let style = load_style(slot, cx)?;
    let (design, files) = wanted_design(slot, cx);
    let desk = cx.global::<Desk>();
    let package = load_widget(&desk.runtime, &slot.id);
    let manifest = package
        .as_ref()
        .ok()
        .map(|package| package.manifest.clone());
    let size = size_of(slot, manifest.as_deref());
    let around = Surroundings {
        swatch: desk.palette.tiles[index % desk.palette.tiles.len()],
        dark: desk.is_dark(slot, size),
    };
    let sizes = Open::sizes(design.as_ref(), manifest.as_deref());
    let widget = match package {
        Ok(package) => desk.runtime.run(
            &slot.instance,
            &package,
            design,
            place(size, around.dark, &desk.palette),
            &settings(slot),
        ),
        Err(error) => {
            let reason = format!("{error:#}");
            eprintln!("trilith: couldn't start {}: {reason}", slot.instance);
            desk.runtime.broken(reason)
        }
    };
    let instance = slot.instance.clone();
    let folder = widget_folder(&slot.id);
    let tile = cx.new(|cx| {
        let mut tile = Tile::new(widget, size, style, around, files, cx);
        tile.scale = config::scale();
        tile.instance = Some(instance.clone());
        tile.icons = Icons::of(&folder);
        tile
    });
    let opened = Open {
        tile,
        window: None,
        manifest,
        sizes,
    };
    cx.global_mut::<Desk>().open.insert(instance, opened);
    open_window(slot, cx);
    Ok(())
}

/// How far a window reaches past its widget to fit the shadow: never into the
/// next widget.
fn shade_room(slot: &Slot, style: &Style) -> f32 {
    let look = &style.tile;
    let casts = look.shadow.is_some() && !look.blur && slot.design.is_none();
    if casts && x11::get().is_none() {
        layout::gap()
    } else {
        0.
    }
}

fn with_room(size_: Size, room: f32) -> gpui::Size<Pixels> {
    let length = |length: f32| px(length + 2. * room);
    size(length(layout::width(size_)), length(layout::height(size_)))
}

/// Clicks on the shadow go to the desktop.
fn catch_only(size_: Size, room: f32, window: &Window) {
    if room > 0. {
        let tile = Bounds::new(point(px(room), px(room)), with_room(size_, 0.));
        window.set_input_region(Some(&[tile]));
    }
}

pub fn open_window(slot: &Slot, cx: &mut App) {
    if cx.global::<Desk>().arranging.is_some() {
        return;
    }
    let Some(open) = cx.global_mut::<Desk>().open.get_mut(&slot.instance) else {
        return;
    };
    let before = open.window.take();
    let tile = open.tile.clone();
    let size_ = tile.read(cx).size;
    let Some(screen) = cx.global::<Desk>().screen_of(slot).cloned() else {
        close(before, cx);
        return;
    };
    let room = shade_room(slot, &tile.read(cx).style);
    tile.update(cx, |tile, _| tile.room = room);
    let on_x11 = x11::get().map(|x11| {
        let area = Area::new((slot.x, slot.y), size_, screen.size());
        let area = area.shifted(screen.origin());
        let bounds = Bounds::new(
            point(px(area.left), px(area.top)),
            size(px(layout::width(size_)), px(layout::height(size_))),
        );
        (x11, bounds)
    });
    let horizontal = if slot.x < 0 {
        Anchor::RIGHT
    } else {
        Anchor::LEFT
    };
    let vertical = if slot.y < 0 {
        Anchor::BOTTOM
    } else {
        Anchor::TOP
    };
    let (x, y) = (px(margin(slot.x) - room), px(margin(slot.y) - room));
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::Windowed(on_x11.map_or_else(
            || Bounds::new(point(px(0.), px(0.)), with_room(size_, room)),
            |(_, bounds)| bounds,
        ))),
        app_id: Some("dev.megalith.Trilith".into()),
        window_background: WindowBackgroundAppearance::Transparent,
        kind: if on_x11.is_some() {
            WindowKind::PopUp
        } else {
            WindowKind::LayerShell(LayerShellOptions {
                /* KWin treats this namespace as part of the desktop. Normal
                windows would be hidden by "show desktop", and docks are
                drawn above all others while switching workspaces. Yes, one
                magic string does all that. */
                namespace: "desktop".into(),
                layer: Layer::Bottom,
                anchor: horizontal | vertical,
                margin: Some((y, x, y, x)),
                keyboard_interactivity: KeyboardInteractivity::OnDemand,
                ..Default::default()
            })
        },
        focus: false,
        inactive_frame_interval: Some(screens::pace(&screen.name, cx)),
        display_id: match on_x11 {
            Some(_) => None,
            None => screens::display(&screen.name, cx),
        },
        ..Default::default()
    };
    let shown = tile.clone();
    let opened = cx.open_window(options, move |window, _| {
        if let Some((x11, bounds)) = on_x11 {
            x11.settle(window, Role::Widget, bounds);
        }
        catch_only(size_, room, window);
        shown
    });
    let instance = slot.instance.clone();
    cx.spawn(async move |cx| {
        let opened = opened.await;
        cx.update(|cx| {
            // The compositor disconnects us if a menu outlives the window below it.
            if before.is_some() {
                close_menu(cx);
            }
            close(before, cx);
            let window = match opened {
                Ok(window) => window,
                Err(error) => {
                    eprintln!("trilith: couldn't open a window for {instance}: {error:#}");
                    return;
                }
            };
            let desk = cx.global_mut::<Desk>();
            match desk
                .open
                .get_mut(&instance)
                .filter(|open| open.tile == tile)
            {
                Some(open) => {
                    let before = open.window.replace(window);
                    close(before, cx);
                }
                None => close(Some(window), cx),
            }
        });
    })
    .detach();
}

pub fn close(window: Option<WindowHandle<Tile>>, cx: &mut App) {
    if let Some(window) = window {
        let _ = window.update(cx, |_, window, _| window.remove_window());
    }
}

/// Doesn't restart the widget, so its state is kept.
fn change(before: &Slot, slot: &Slot, restyle: bool, cx: &mut App) -> Result<()> {
    let desk = cx.global::<Desk>();
    let Some(open) = desk.open.get(&slot.instance) else {
        return Ok(());
    };
    let (tile, window) = (open.tile.clone(), open.window);
    let size_ = size_of(slot, open.manifest.as_deref());
    let dark = desk.is_dark(slot, size_);
    let place = place(size_, dark, &desk.palette);
    let style = restyle.then(|| load_style(slot, cx)).transpose()?;
    let design = (before.design != slot.design).then(|| wanted_design(slot, cx));

    if let Some((design, _)) = &design {
        let open = cx.global_mut::<Desk>().open.get_mut(&slot.instance);
        if let Some(open) = open {
            open.sizes = Open::sizes(design.as_ref(), open.manifest.as_deref());
        }
    }

    let resized = tile.update(cx, |tile, cx| {
        let resized = tile.size != size_;
        if resized || tile.around.dark != dark {
            tile.widget.place(place);
        }
        tile.size = size_;
        tile.around.dark = dark;
        if let Some(style) = style {
            tile.style = style;
            tile.dressed += 1;
        }
        if let Some((design, files)) = design {
            tile.widget.design(design);
            tile.dressed += 1;
            tile.stage.update(cx, |stage, _| {
                stage.set_files(files);
                stage.replay();
            });
        }
        if before.settings != slot.settings {
            tile.widget.configure(settings(slot));
        }
        cx.notify();
        resized
    });
    let moved = (&before.screen, before.x, before.y) != (&slot.screen, slot.x, slot.y);
    /* Layer shell windows are anchored to their edge. X11 windows have to be
    moved when their size changes. */
    let desk = cx.global::<Desk>();
    let now = desk.open.get(&slot.instance).map(|open| {
        let tile = open.tile.read(cx);
        (tile.room, shade_room(slot, &tile.style))
    });
    let reshaped = now.is_some_and(|(before, now)| before != now);
    if moved || reshaped || (resized && x11::get().is_some()) {
        open_window(slot, cx);
    } else if resized && let Some(window) = window {
        let _ = window.update(cx, |tile, window, _| {
            window.resize(with_room(size_, tile.room));
            catch_only(size_, tile.room, window);
        });
    }
    Ok(())
}

fn take_effect(config: &Config, cx: &mut App) {
    config.take_effect();
    cx.set_reduce_motion(config.motion != Motion::Full);
}

fn rescale(cx: &mut App) {
    for slot in cx.global::<Desk>().config.widgets.clone() {
        let open = cx.global::<Desk>().open.get(&slot.instance);
        if let Some(tile) = open.map(|open| open.tile.clone()) {
            tile.update(cx, |tile, cx| {
                tile.scale = config::scale();
                cx.notify();
            });
            open_window(&slot, cx);
        }
    }
}

pub fn apply(config: Config, cx: &mut App) {
    let before = std::mem::replace(&mut cx.global_mut::<Desk>().config, config.clone());
    take_effect(&config, cx);
    let same = |slot: &Slot, other: &Slot| slot.instance == other.instance && slot.id == other.id;
    for slot in &before.widgets {
        if !config.widgets.iter().any(|other| same(slot, other))
            && let Some(open) = cx.global_mut::<Desk>().open.remove(&slot.instance)
        {
            match &mut cx.global_mut::<Desk>().arranging {
                Some(now) => {
                    now.aside
                        .insert(slot.instance.clone(), (slot.clone(), open));
                }
                None => close(open.window, cx),
            }
        }
    }
    for (index, slot) in config.widgets.iter().enumerate() {
        let done = match before.widgets.iter().find(|other| same(slot, other)) {
            None => add(index, slot, cx),
            Some(other) => {
                let restyle = slot.style != other.style
                    || (slot.style.is_none() && config.style != before.style);
                if slot == other && !restyle {
                    continue;
                }
                change(other, slot, restyle, cx)
            }
        };
        if let Err(error) = done {
            eprintln!("trilith: couldn't show {}: {error:#}", slot.instance);
        }
    }
    if config.scale != before.scale {
        rescale(cx);
    }
    rest(cx);
}

/// Widgets behind a window don't draw.
pub fn rest(cx: &mut App) {
    let desk = cx.global::<Desk>();
    let tiles = desk.config.widgets.iter().filter_map(|slot| {
        let tile = desk.open.get(&slot.instance)?.tile.clone();
        let area = desk.placed(slot)?;
        let rests = desk.arranging.is_none() && desk.covers.iter().any(|it| it.contains(&area));
        Some((tile, rests))
    });
    for (tile, rests) in tiles.collect::<Vec<_>>() {
        tile.update(cx, |tile, cx| tile.rest(rests, cx));
    }
}

pub fn edit(cx: &mut App, change: impl FnOnce(&mut Config)) {
    let mut config = cx.global::<Desk>().config.clone();
    change(&mut config);
    if let Err(error) = config.name_instances() {
        eprintln!("trilith: {error:#}");
        return;
    }
    if let Err(error) = config.save() {
        eprintln!("trilith: couldn't save the settings: {error:#}");
    }
    apply(config, cx);
}

pub fn edit_slot(instance: &str, cx: &mut App, change: impl FnOnce(&mut Slot)) {
    edit(cx, |config| {
        if let Some(slot) = config
            .widgets
            .iter_mut()
            .find(|slot| slot.instance == instance)
        {
            change(slot);
        }
    });
}

/// Prefers the size it has. None when there is no room for any.
pub fn room(instance: &str, sizes: &[Size], cx: &App) -> Option<Size> {
    let desk = cx.global::<Desk>();
    let slot = desk.slot(instance)?;
    let now = size_of(slot, desk.manifest(instance).as_deref());
    if sizes.contains(&now) {
        return Some(now);
    }
    let screen = desk.screen_of(slot)?;
    let others = desk.others(instance, screen);
    let fits = |size: &&Size| {
        Area::new((slot.x, slot.y), **size, screen.size()).fits(&others, screen.size())
    };
    sizes.iter().find(fits).copied()
}

/// Where it is if that is free, or the first free place.
fn free_spot(desk: &Desk, slot: &Slot, except: &str, screen: &Screen) -> Option<Spot> {
    let size = size_of(slot, packages::widget(&slot.id).as_ref());
    let (others, all) = (desk.others(except, screen), screen.size());
    let fits = |spot: &Spot| Area::new(*spot, size, all).fits(&others, all);
    let cells = |length: f32| 0..(length / layout::pitch()) as i32;
    let mut free = cells(all.0).flat_map(|x| cells(all.1).map(move |y| (x, y)));
    Some((slot.x, slot.y))
        .filter(fits)
        .or_else(|| free.find(fits))
}

/// Puts it at the first free place, on its own screen if there is one.
pub fn placed_near(mut slot: Slot, desk: &Desk) -> Option<Slot> {
    let first = desk.screen_of(&slot).into_iter();
    let place = first
        .chain(&desk.screens)
        .find_map(|screen| Some((screen, free_spot(desk, &slot, "", screen)?)));
    let (screen, spot) = place?;
    desk.put(&mut slot, screen, spot);
    if slot.instance.is_empty() || desk.slot(&slot.instance).is_some() {
        slot.instance = arrange::new_name(&slot.id, desk);
    }
    Some(slot)
}

pub fn add_near(slot: Slot, cx: &mut App) {
    let desk = cx.global::<Desk>();
    let Some(slot) = placed_near(slot, desk) else {
        return;
    };
    let before = desk.config.clone();
    let mut config = before.clone();
    config.widgets.push(slot);
    apply(config, cx);
    if let Some(now) = &mut cx.global_mut::<Desk>().arranging {
        now.history.push(before);
    }
}

/// None if there is no room on that screen.
pub fn moved_to(instance: &str, screen: &str, cx: &App) -> Option<Slot> {
    let desk = cx.global::<Desk>();
    let mut slot = desk.slot(instance)?.clone();
    let screen = desk.screens.iter().find(|other| other.name == screen)?;
    let spot = free_spot(desk, &slot, instance, screen)?;
    desk.put(&mut slot, screen, spot);
    Some(slot)
}

pub fn reload(kind: Kind, id: &str, widget: Option<&str>, cx: &mut App) {
    if cx.global::<Desk>().arranging.is_some() {
        return;
    }
    let config = cx.global::<Desk>().config.clone();
    for (index, slot) in config.widgets.iter().enumerate() {
        let uses = match kind {
            Kind::Widget => slot.id == id,
            Kind::Design => Some(&*slot.id) == widget && slot.design.as_deref() == Some(id),
            Kind::Style => slot.style.as_ref().unwrap_or(&config.style) == id,
        };
        if uses {
            again(index, slot, cx);
        }
    }
}

/// Shows a style that is being edited on the widgets that use it.
pub fn restyle(id: &str, style: &Style, cx: &mut App) {
    let desk = cx.global::<Desk>();
    let slots = desk.config.widgets.iter().filter(|slot| {
        slot.design.is_none() && slot.style.as_ref().unwrap_or(&desk.config.style) == id
    });
    let open = slots.filter_map(|slot| desk.open.get(&slot.instance));
    let tiles: Vec<_> = open.map(|open| open.tile.clone()).collect();
    for tile in tiles {
        tile.update(cx, |tile, cx| {
            tile.style = style.clone();
            tile.dressed += 1;
            cx.notify();
        });
    }
}

fn again(index: usize, slot: &Slot, cx: &mut App) {
    if let Some(open) = cx.global_mut::<Desk>().open.remove(&slot.instance) {
        close(open.window, cx);
    }
    if let Err(error) = add(index, slot, cx) {
        eprintln!("trilith: couldn't add {}: {error:#}", slot.instance);
    }
}

pub fn restart(instance: &str, cx: &mut App) {
    let desk = cx.global::<Desk>();
    let Some(slot) = desk.slot(instance).cloned() else {
        return;
    };
    match desk.open.get(instance) {
        Some(open) if open.manifest.is_some() => {
            open.tile.read(cx).widget.configure(settings(&slot));
        }
        _ => {
            let widgets = desk.config.widgets.iter();
            let index = widgets.take_while(|other| **other != slot).count();
            again(index, &slot, cx);
        }
    }
}

pub fn close_menu(cx: &mut App) {
    if let Some(menu) = cx.global_mut::<Desk>().menu.take() {
        let _ = menu.update(cx, |_, window, _| window.remove_window());
    }
}

fn follow_settings(cx: &mut App) -> Result<()> {
    let path = Config::path();
    let folder = path.parent().context("the file is in a folder")?.to_owned();
    std::fs::create_dir_all(&folder)?;
    let (send, changes) = async_channel::unbounded();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Ok(event) = event
            && !event.kind.is_access()
            && event.paths.contains(&path)
        {
            let _ = send.send_blocking(());
        }
    })?;
    watcher.watch(&folder, notify::RecursiveMode::NonRecursive)?;
    cx.spawn(async move |cx| {
        let _watcher = watcher;
        while changes.recv().await.is_ok() {
            // Some editors truncate the file before writing it.
            cx.background_executor()
                .timer(Duration::from_millis(80))
                .await;
            while changes.try_recv().is_ok() {}
            cx.update(|cx| match Config::load() {
                _ if cx.global::<Desk>().arranging.is_some() => {}
                Ok(config) if config != cx.global::<Desk>().config => apply(config, cx),
                Ok(_) => {}
                Err(error) => eprintln!("trilith: the settings stay as they were: {error:#}"),
            });
        }
    })
    .detach();
    Ok(())
}

fn use_screens(screens: Vec<Screen>, cx: &mut App) {
    let desk = cx.global_mut::<Desk>();
    let before = std::mem::replace(&mut desk.screens, screens);
    if desk.arranging.is_some() {
        if desk.screens != before {
            arrange::refresh(cx);
        }
        return;
    }
    let main = before.first().map(|screen| screen.name.clone());
    for slot in cx.global::<Desk>().config.widgets.clone() {
        let desk = cx.global::<Desk>();
        let was = slot.screen.clone().or_else(|| main.clone());
        let stays = desk.screen_of(&slot).map(|screen| &screen.name) == was.as_ref();
        let window = desk.open.get(&slot.instance).and_then(|open| open.window);
        // The compositor closes the windows on a screen that is unplugged.
        let is_open = window.is_some_and(|window| window.update(cx, |_, _, _| ()).is_ok());
        if !stays || !is_open || x11::get().is_some() {
            open_window(&slot, cx);
        }
    }
}

type Changes = Option<Receiver<Vec<Screen>>>;

fn look_at_screens(cx: &App) -> (Vec<Screen>, Changes) {
    if let Some(x11) = x11::get() {
        return (x11.screens(cx).unwrap_or_else(screens::unknown), None);
    }
    let followed = screens::follow().and_then(|changes| {
        let now = changes.recv_blocking()?;
        Ok((screens::without_panels(now), Some(changes)))
    });
    followed.unwrap_or_else(|error| {
        eprintln!("trilith: couldn't look at the screens: {error:#}");
        (screens::unknown(), None)
    })
}

fn follow_screens(changes: Changes, cx: &mut App) -> Result<()> {
    let on_x11 = match x11::get() {
        Some(_) => Some(x11::follow()?),
        None => None,
    };
    cx.spawn(async move |cx| {
        loop {
            let mut found = Vec::new();
            match (&on_x11, &changes) {
                (Some(on_x11), _) => {
                    if on_x11.recv().await.is_err() {
                        return;
                    }
                }
                (None, Some(changes)) => match changes.recv().await {
                    Ok(screens) => found = screens,
                    Err(_) => return,
                },
                (None, None) => return,
            }
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            while on_x11.as_ref().is_some_and(|more| more.try_recv().is_ok()) {}
            while let Some(Ok(newer)) = changes.as_ref().map(|more| more.try_recv()) {
                found = newer;
            }
            if on_x11.is_none() {
                found = cx
                    .background_executor()
                    .spawn(async move { screens::without_panels(found) })
                    .await;
            }
            cx.update(|cx| {
                if let Some(now) = x11::get().and_then(|x11| x11.screens(cx)) {
                    found = now;
                }
                if !found.is_empty() {
                    use_screens(found, cx);
                }
            });
        }
    })
    .detach();
    Ok(())
}

fn answer(instance: Arc<str>, event: Event, cx: &mut App) {
    if instance.starts_with(app::BENCH) && cx.global::<Desk>().slot(&instance).is_none() {
        app::answer_bench(&instance, event, cx);
        return;
    }
    // Previews may only report errors.
    if cx.global::<Desk>().slot(&instance).is_none() && !matches!(event, Event::Log(..)) {
        return;
    }
    match event {
        Event::Log(level, text) => eprintln!("{instance}: {level:?}: {text}"),
        Event::Open(url) => cx.open_url(&url),
        Event::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
        Event::Notify { .. } if !cx.global::<Desk>().config.notifications => {}
        Event::Notify { title, body } => cx.show_system_notification(SystemNotification {
            tag: instance.to_string().into(),
            title: title.into(),
            body: body.into(),
            actions: Vec::new(),
        }),
        Event::Set(name, value) => {
            let desk = cx.global_mut::<Desk>();
            let set = |config: &mut Config| {
                let mut slots = config.widgets.iter_mut();
                if let Some(slot) = slots.find(|slot| *slot.instance == *instance) {
                    slot.settings.insert(name.clone(), value.clone().into());
                }
            };
            set(&mut desk.config);
            /* While arranging, Cancel restores this copy, which has to include
            the change. */
            let saved = match &mut desk.arranging {
                Some(now) => {
                    now.history.iter_mut().for_each(set);
                    set(&mut now.before);
                    now.before.save()
                }
                None => desk.config.save(),
            };
            if let Err(error) = saved {
                eprintln!("trilith: couldn't save the settings: {error:#}");
            }
        }
    }
}

pub fn start(cx: &mut App) -> Result<()> {
    input::bind_keys(cx);
    let commands = remote::listen()?;

    let config = Config::load().context("couldn't read the settings")?;
    let (runtime, mut events) = Runtime::new(&config::state(), web::secrets())?;
    let widgets = config.widgets.clone();
    take_effect(&config, cx);
    add_all_fonts(cx);
    ui::add_fonts(cx);
    let programs: BTreeSet<_> = widgets
        .iter()
        .map(|slot| (&slot.id, &slot.design))
        .collect();
    let (screens, changes) = look_at_screens(cx);
    let picture = std::thread::scope(|scope| {
        for (widget, design) in programs {
            let runtime = &runtime;
            scope.spawn(move || compile(runtime, widget, design.as_deref()));
        }
        wallpaper(&screens)
    });
    cx.set_global(Desk::new(runtime.into(), config, screens, picture));
    cx.spawn(async move |cx| {
        while let Some((instance, event)) = events.recv().await {
            cx.update(|cx| answer(instance, event, cx));
        }
    })
    .detach();

    for (index, slot) in widgets.iter().enumerate() {
        if let Err(error) = add(index, slot, cx) {
            eprintln!("trilith: couldn't add {}: {error:#}", slot.instance);
        }
    }
    cx.spawn(async move |cx| {
        while let Ok(command) = commands.recv().await {
            cx.update(|cx| match command.as_str() {
                "arrange" => arrange::open(cx),
                "open" => app::open(None, cx),
                "quit" => cx.quit(),
                other => eprintln!("trilith: what is {other:?}?"),
            });
        }
    })
    .detach();
    if widgets.is_empty() {
        app::open(None, cx);
    }
    if let Err(error) = follow_screens(changes, cx) {
        eprintln!("trilith: widgets won't follow the screens: {error:#}");
    }
    covers::follow(cx);
    if let Err(error) = follow_settings(cx) {
        eprintln!("trilith: changes to the settings need a restart: {error:#}");
    }
    Ok(())
}
