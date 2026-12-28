//! The desktop: opens a window for every widget in the settings and does what
//! widgets ask for.

use crate::{
    config::{self, Config, GAP, PITCH, Slot},
    input,
    scene::Files,
    style::{Style, Surroundings},
    tile::Tile,
    wallpaper::{self, Palette, Wallpaper},
};
use anyhow::{Context as _, Result};
use gpui::{
    App, Bounds, ClipboardItem, Corners, Global, SystemNotification, WindowBackgroundAppearance,
    WindowBounds, WindowKind, WindowOptions, layer_shell::*, point, prelude::*, px, size,
};
use std::{collections::BTreeMap, sync::Arc};
use trilith_runtime::{
    Design, DesignManifest, Event, Manifest, Package, Place, Runtime, Setting, manifest::Size, web,
};

pub struct Desk {
    pub runtime: Arc<Runtime>,
    pub config: Config,
}

impl Global for Desk {}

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

/// The wallpaper as it appears on screen.
pub fn wallpaper(cx: &App) -> Option<Wallpaper> {
    let (path, _) = wallpaper::current()?;
    let aspect = cx.primary_display().map_or(16. / 9., |display| {
        let size = display.bounds().size;
        size.width / size.height
    });
    Wallpaper::read(&path, aspect).ok()
}

fn load_widget(runtime: &Runtime, id: &str) -> Result<Package> {
    let folder = config::data().join("widgets").join(id);
    let manifest = Manifest::read(&folder.join("widget.toml"))?;
    runtime.load(&folder.join("widget.wasm"), manifest)
}

fn load_design(runtime: &Runtime, widget: &str, id: &str, cx: &App) -> Result<(Design, Files)> {
    let folder = config::data().join("designs").join(widget).join(id);
    let manifest = DesignManifest::read(&folder.join("design.toml"))?;
    let design = runtime.load_design(&folder.join("design.wasm"), manifest)?;
    Ok((design, Files::load(&folder, cx)?))
}

fn open(
    index: usize,
    slot: &Slot,
    picture: Option<&Wallpaper>,
    palette: &Palette,
    cx: &mut App,
) -> Result<()> {
    let desk = cx.global::<Desk>();
    let runtime = desk.runtime.clone();
    let wanted = slot.style.as_ref().unwrap_or(&desk.config.style).clone();
    // Whatever is missing, there is something to show in its place.
    let style = Style::load(&wanted, cx).or_else(|error| {
        eprintln!("trilith: {error:#}");
        Style::load("glass", cx)
    })?;
    let package = load_widget(&runtime, &slot.id);
    let size_ = match (&slot.size, &package) {
        (Some(text), _) => Size::try_from(text.clone()).map_err(anyhow::Error::msg)?,
        (None, Ok(package)) => package.manifest.sizes[0],
        (None, Err(_)) => Size {
            columns: 2,
            rows: 2,
        },
    };
    let settings: BTreeMap<String, Setting> = slot
        .settings
        .iter()
        .map(|(name, value)| (name.clone(), value.into()))
        .collect();
    let design =
        slot.design
            .as_ref()
            .and_then(|id| match load_design(&runtime, &slot.id, id, cx) {
                Ok(design) => Some(design),
                Err(error) => {
                    eprintln!(
                        "trilith: {} goes without its design: {error:#}",
                        slot.instance
                    );
                    None
                }
            });
    let (design, files) = match design {
        Some((design, files)) => (Some(design), files),
        None => (None, Files::default()),
    };
    let designed = design.is_some();

    let (width, height) = (config::width(size_), config::height(size_));
    let screen = cx
        .primary_display()
        .map_or(size(px(1920.), px(1080.)), |display| display.bounds().size);
    let offset = |cells: i32| {
        let cells = if cells < 0 { -cells - 1 } else { cells };
        GAP + cells as f32 * PITCH
    };
    let (x, y) = (offset(slot.x), offset(slot.y));
    let (screen_width, screen_height) = (f32::from(screen.width), f32::from(screen.height));
    let left = if slot.x < 0 {
        screen_width - x - width
    } else {
        x
    };
    let top = if slot.y < 0 {
        screen_height - y - height
    } else {
        y
    };
    let around = Surroundings {
        swatch: palette.tiles[index % palette.tiles.len()],
        dark: picture.is_none_or(|picture| {
            picture.is_dark(
                (left / screen_width).max(0.),
                (top / screen_height).max(0.),
                (left + width) / screen_width,
                (top + height) / screen_height,
            )
        }),
    };

    let place = place(size_, around.dark, palette);
    let widget = match package {
        Ok(package) => runtime.run(&slot.instance, &package, design, place, &settings),
        Err(error) => {
            let reason = format!("{error:#}");
            eprintln!("trilith: couldn't start {}: {reason}", slot.instance);
            runtime.broken(reason)
        }
    };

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
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            point(px(0.), px(0.)),
            size(px(width), px(height)),
        ))),
        app_id: Some("dev.megalith.Trilith".into()),
        // A design asks for blur itself, once it has something to show.
        window_background: if style.tile.blur && !designed {
            WindowBackgroundAppearance::Blurred
        } else {
            WindowBackgroundAppearance::Transparent
        },
        kind: WindowKind::LayerShell(LayerShellOptions {
            namespace: "trilith".into(),
            layer: Layer::Bottom,
            anchor: horizontal | vertical,
            margin: Some((px(y), px(x), px(y), px(x))),
            keyboard_interactivity: KeyboardInteractivity::OnDemand,
            ..Default::default()
        }),
        focus: false,
        ..Default::default()
    };
    let radius = style.tile.radius;
    let opened = cx.open_window(options, move |window, cx| {
        window.set_client_corner_radii(Corners::all(px(radius)));
        cx.new(|cx| Tile::new(widget, size_, style, around, files, cx))
    });
    let id = slot.instance.clone();
    cx.spawn(async move |_| {
        if let Err(error) = opened.await {
            eprintln!("trilith: couldn't open a window for {id}: {error:#}");
        }
    })
    .detach();
    Ok(())
}

/// Does what widgets ask of the desktop.
fn answer(instance: Arc<str>, event: Event, cx: &mut App) {
    match event {
        Event::Log(level, text) => eprintln!("{instance}: {level:?}: {text}"),
        Event::Open(url) => cx.open_url(&url),
        Event::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
        Event::Notify { title, body } => cx.show_system_notification(SystemNotification {
            tag: instance.to_string().into(),
            title: title.into(),
            body: body.into(),
            actions: Vec::new(),
        }),
        Event::Set(name, value) => {
            let config = &mut cx.global_mut::<Desk>().config;
            if let Some(slot) = config
                .widgets
                .iter_mut()
                .find(|slot| *slot.instance == *instance)
            {
                slot.settings.insert(name, value.into());
                if let Err(error) = config.save() {
                    eprintln!("trilith: couldn't save the settings: {error:#}");
                }
            }
        }
    }
}

pub fn start(cx: &mut App) -> Result<()> {
    input::bind_keys(cx);

    let config = Config::load().context("couldn't read the settings")?;
    let (runtime, mut events) = Runtime::new(&config::state(), web::secrets())?;
    let widgets = config.widgets.clone();
    cx.set_global(Desk {
        runtime: runtime.into(),
        config,
    });
    cx.spawn(async move |cx| {
        while let Some((instance, event)) = events.recv().await {
            cx.update(|cx| answer(instance, event, cx));
        }
    })
    .detach();

    let picture = wallpaper(cx);
    let palette = picture.as_ref().map(Wallpaper::palette).unwrap_or_default();
    for (index, slot) in widgets.iter().enumerate() {
        // One broken widget shouldn't take the others down.
        if let Err(error) = open(index, slot, picture.as_ref(), &palette, cx) {
            eprintln!("trilith: couldn't add {}: {error:#}", slot.instance);
        }
    }
    Ok(())
}
