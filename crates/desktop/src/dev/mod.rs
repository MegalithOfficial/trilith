//! `trilith dev`: shows a widget, design or style in every size and brings it
//! up to date whenever a file is saved.

mod bench;
mod project;
mod workshop;

use crate::{
    config::{self, Config},
    desk::wallpaper::{self, Palette},
    desk::{self, Desk, place},
    packages::build,
    tile::Tile,
    tile::scene::Files,
    tile::style::{Style, Surroundings},
    ui::assets::Assets,
    ui::input,
};
use anyhow::{Context as _, Result, bail};
use bench::*;
use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Entity, FocusHandle, FontWeight, KeyDownEvent,
    QuitMode, SharedString, TitlebarOptions, Window, WindowBounds, WindowOptions, div, img,
    prelude::*, px, rgb, rgba, size,
};
use notify::{EventKind, RecursiveMode, Watcher};
use project::*;
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
use trilith_runtime::{
    Design, DesignManifest, Event, Manifest, Package, Runtime, Setting, manifest::Size, web,
};
use workshop::*;

fn open(project: Project, cx: &mut App) -> Result<()> {
    input::bind_keys(cx);
    // The window's own font comes with this style.
    Style::load("glass", cx)?;
    let state = config::state().join("dev");
    let (runtime, mut events) = Runtime::new(&state, web::secrets())?;
    let runtime = Arc::new(runtime);
    // An empty desktop: this never touches the real one's settings.
    let config = Config {
        widgets: Vec::new(),
        ..Config::default()
    };
    cx.set_global(Desk::new(runtime.clone(), config, None));

    let (send, news) = async_channel::unbounded();
    let workshop = Workshop {
        project: project.clone(),
        runtime: runtime.clone(),
        news: send,
        widget_files: HashSet::new(),
        design_files: HashSet::new(),
    };
    std::thread::Builder::new()
        .name("workshop".into())
        .spawn(move || {
            if let Err(problem) = workshop.run() {
                eprintln!("trilith: files aren't watched any more: {problem:#}");
            }
        })?;

    let shown = project.design.as_ref().unwrap_or(&project.widget);
    let name = shown.file_name().unwrap_or_default().to_string_lossy();
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(format!("{name} in development").into()),
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1120.), px(760.)),
            cx,
        ))),
        app_id: Some("dev.megalith.Trilith.Dev".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        let picture = desk::wallpaper(cx);
        let bench = cx.new(|cx| Bench {
            project,
            runtime,
            package: None,
            design: None,
            tiles: Vec::new(),
            status: Status::Building,
            slow: false,
            palette: picture
                .as_ref()
                .map(|picture| picture.palette())
                .unwrap_or_default(),
            dark: picture.is_none_or(|picture| picture.is_dark(0., 0., 1., 1.)),
            wallpaper: wallpaper::current().map(|(path, _)| path),
            focus: cx.focus_handle(),
            mono: mono().unwrap_or_else(|| "DejaVu Sans Mono".into()).into(),
        });
        bench.read(cx).focus.clone().focus(window, cx);
        bench
    });
    cx.spawn(async move |cx| {
        let window = match opened.await {
            Ok(window) => window,
            Err(problem) => {
                eprintln!("trilith: couldn't open a window: {problem:#}");
                cx.update(|cx| cx.quit());
                return;
            }
        };
        cx.spawn(async move |cx| {
            while let Some((instance, event)) = events.recv().await {
                let _ = window.update(cx, |bench, _, cx| answer(bench, &instance, event, cx));
            }
        })
        .detach();
        while let Ok(news) = news.recv().await {
            if window
                .update(cx, |bench, window, cx| bench.news(news, window, cx))
                .is_err()
            {
                return;
            }
        }
    })
    .detach();
    Ok(())
}

pub fn run(arguments: &[&str]) -> Result<()> {
    let project = Project::parse(arguments)?;
    gpui_platform::application()
        .with_assets(Assets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            if let Err(problem) = open(project, cx) {
                eprintln!("trilith: {problem:#}");
                cx.quit();
            }
        });
    Ok(())
}
