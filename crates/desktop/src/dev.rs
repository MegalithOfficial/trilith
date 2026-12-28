//! `trilith dev`: shows a widget, design or style in every size and brings it
//! up to date whenever a file is saved.

use crate::{
    assets::Assets,
    build,
    config::{self, Config},
    desk::{self, Desk, place},
    input,
    scene::Files,
    style::{Style, Surroundings},
    tile::Tile,
    wallpaper::{self, Palette},
};
use anyhow::{Context as _, Result, bail};
use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, Entity, FocusHandle, FontWeight, KeyDownEvent,
    QuitMode, SharedString, TitlebarOptions, Window, WindowBounds, WindowOptions, div, img,
    prelude::*, px, rgb, rgba, size,
};
use notify::{EventKind, RecursiveMode, Watcher};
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

const STYLES: [&str; 3] = ["glass", "blocks", "ink"];

/// What to show and where it comes from.
#[derive(Clone, Default)]
struct Project {
    /// Compiled and watched when it is source code, or else as installed.
    widget: PathBuf,
    design: Option<PathBuf>,
    style: Option<PathBuf>,
    style_id: String,
    sizes: Vec<Size>,
    set: Vec<(String, String)>,
}

fn is_source(folder: &Path) -> bool {
    folder.join("Cargo.toml").exists()
}

impl Project {
    fn parse(arguments: &[&str]) -> Result<Self> {
        let mut project = Self {
            style_id: "glass".into(),
            ..Self::default()
        };
        let mut widget = None;
        let mut arguments = arguments.iter();
        while let Some(&argument) = arguments.next() {
            let mut value = || {
                arguments
                    .next()
                    .copied()
                    .with_context(|| format!("{argument} needs a value"))
            };
            match argument {
                "--style" => project.style_id = value()?.into(),
                "--size" => {
                    let size = Size::try_from(value()?.to_owned()).map_err(anyhow::Error::msg)?;
                    project.sizes.push(size);
                }
                "--set" => {
                    let (name, value) = value()?
                        .split_once('=')
                        .context("--set looks like --set name=value")?;
                    project.set.push((name.into(), value.into()));
                }
                _ if argument.starts_with('-') => bail!("there is no option {argument}"),
                _ => {
                    let folder = Path::new(argument)
                        .canonicalize()
                        .with_context(|| format!("there is no folder {argument}"))?;
                    if folder.join("widget.toml").exists() {
                        widget = Some(folder);
                    } else if folder.join("design.toml").exists() {
                        project.design = Some(folder);
                    } else if folder.join("style.toml").exists() {
                        project.style = Some(folder);
                    } else {
                        bail!(
                            "{argument} has no widget.toml, design.toml or style.toml, so it \
                             isn't something Trilith can show"
                        );
                    }
                }
            }
        }
        project.widget = match (widget, &project.design) {
            (Some(widget), _) => widget,
            (None, Some(design)) => Self::widget_of(design)?,
            (None, None) => {
                bail!("a style needs a widget to show: trilith dev <style> <widget>")
            }
        };
        Ok(project)
    }

    /// The widget a design draws: a folder around it, or an installed one.
    fn widget_of(design: &Path) -> Result<PathBuf> {
        let wanted = DesignManifest::read(&design.join("design.toml"))?.widget;
        let around = design.ancestors().skip(1).find(|folder| {
            let manifest = folder.join("widget.toml");
            manifest.exists() && Manifest::read(&manifest).is_ok_and(|widget| widget.id == wanted)
        });
        if let Some(folder) = around {
            return Ok(folder.into());
        }
        let installed = config::data().join("widgets").join(&wanted);
        if installed.join("widget.toml").exists() {
            return Ok(installed);
        }
        bail!(
            "this design is for the widget {wanted}, which isn't installed; name its folder too: \
             trilith dev <design> <widget>"
        )
    }
}

enum News {
    Building,
    Widget(Package, Duration),
    Design(Design, Duration),
    /// Fonts, pictures or the style changed.
    Files,
    Failed(String),
}

/// Compiles and watches, on a thread of its own.
struct Workshop {
    project: Project,
    runtime: Arc<Runtime>,
    news: async_channel::Sender<News>,
    /// Files the last builds were made of.
    widget_files: HashSet<PathBuf>,
    design_files: HashSet<PathBuf>,
}

impl Workshop {
    fn tell(&self, news: News) {
        // Fails only when the window is gone, and the program with it.
        let _ = self.news.send_blocking(news);
    }

    fn widget(&mut self) -> Result<()> {
        let started = Instant::now();
        let folder = self.project.widget.clone();
        // First, so that a mistake in here shows even when nothing compiles.
        let manifest = Manifest::read(&folder.join("widget.toml"))?;
        let wasm = if is_source(&folder) {
            let (wasm, files) = build::fast(&folder)?;
            self.widget_files = files.into_iter().collect();
            wasm
        } else {
            folder.join("widget.wasm")
        };
        let package = self.runtime.load(&wasm, manifest)?;
        self.tell(News::Widget(package, started.elapsed()));
        Ok(())
    }

    fn design(&mut self) -> Result<()> {
        let Some(folder) = self.project.design.clone() else {
            return Ok(());
        };
        let started = Instant::now();
        let manifest = DesignManifest::read(&folder.join("design.toml"))?;
        let (wasm, files) = build::fast(&folder)?;
        self.design_files = files.into_iter().collect();
        let design = self.runtime.load_design(&wasm, manifest)?;
        self.tell(News::Design(design, started.elapsed()));
        Ok(())
    }

    fn try_to(&mut self, work: fn(&mut Self) -> Result<()>) -> bool {
        self.tell(News::Building);
        match work(self) {
            Ok(()) => true,
            Err(problem) => {
                let problem = format!("{problem:#}");
                eprintln!("{problem}\n");
                self.tell(News::Failed(problem));
                false
            }
        }
    }

    /// Whether a change to `path` means building `folder` again.
    fn concerns(path: &Path, folder: &Path, files: &HashSet<PathBuf>) -> bool {
        files.contains(path)
            || path.starts_with(folder.join("src"))
            || ["Cargo.toml", "widget.toml", "design.toml"]
                .iter()
                .any(|name| path == folder.join(name))
    }

    fn run(mut self) -> Result<()> {
        let (send, changes) = mpsc::channel();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if let Ok(event) = event
                    && !matches!(event.kind, EventKind::Access(_))
                {
                    let _ = send.send(event.paths);
                }
            })?;
        let mut watched = HashSet::new();
        let mut built = [false, false];
        let (mut widget, mut design, mut files) = (true, true, false);
        loop {
            // First, so that it can't hide a problem with a build.
            if files {
                self.tell(News::Files);
            }
            if widget {
                built[0] = self.try_to(Self::widget);
            }
            // One problem at a time: the widget's stays on screen.
            if design && built[0] {
                built[1] = self.project.design.is_none() || self.try_to(Self::design);
            }

            // Shared code can be anywhere, so look at what was really used.
            // Folders rather than files: editors save by replacing the file.
            let mut folders: Vec<PathBuf> = self
                .widget_files
                .iter()
                .chain(&self.design_files)
                .filter_map(|file| Some(file.parent()?.to_owned()))
                .collect();
            for folder in [Some(&self.project.widget), self.project.design.as_ref()]
                .into_iter()
                .chain([self.project.style.as_ref()])
                .flatten()
            {
                folders.push(folder.clone());
                folders.extend(["src", "fonts", "images"].map(|name| folder.join(name)));
            }
            for folder in folders {
                if folder.is_dir() && !watched.contains(&folder) {
                    watcher.watch(&folder, RecursiveMode::NonRecursive)?;
                    watched.insert(folder);
                }
            }

            (widget, design, files) = (false, false, false);
            while !(widget || design || files) {
                let mut paths = changes.recv()?;
                // Saving makes several changes in a row.
                while let Ok(more) = changes.recv_timeout(Duration::from_millis(30)) {
                    paths.extend(more);
                }
                for path in &paths {
                    let project = &self.project;
                    widget |= is_source(&project.widget)
                        && Self::concerns(path, &project.widget, &self.widget_files);
                    if let Some(folder) = &project.design {
                        design |= Self::concerns(path, folder, &self.design_files);
                    }
                    files |=
                        [&project.design, &project.style]
                            .into_iter()
                            .flatten()
                            .any(|folder| {
                                path.starts_with(folder.join("fonts"))
                                    || path.starts_with(folder.join("images"))
                                    || *path == folder.join("style.toml")
                            });
                }
            }
            // What failed is tried again, so its problem stays until it's gone.
            widget |= !built[0];
            design |= !built[1];
        }
    }
}

enum Status {
    Building,
    Ready(String),
    Failed(SharedString),
    /// It was built, but went wrong while running.
    Crashed(SharedString),
}

/// The window with one tile for every size.
struct Bench {
    project: Project,
    runtime: Arc<Runtime>,
    package: Option<Package>,
    design: Option<Design>,
    tiles: Vec<(Size, Entity<Tile>)>,
    status: Status,
    slow: bool,
    palette: Palette,
    dark: bool,
    wallpaper: Option<PathBuf>,
    focus: FocusHandle,
    /// Compiler messages only line up in one of these.
    mono: SharedString,
}

/// The system's font for code.
fn mono() -> Option<String> {
    let found = Command::new("fc-match")
        .args(["-f", "%{family[0]}", "monospace"])
        .output()
        .ok()?;
    String::from_utf8(found.stdout)
        .ok()
        .filter(|name| !name.is_empty())
}

impl Bench {
    fn style(&self, cx: &App) -> Result<Style> {
        match &self.project.style {
            Some(folder) => Style::read(folder, cx),
            None => Style::load(&self.project.style_id, cx),
        }
    }

    fn files(&self, cx: &App) -> Result<Files> {
        match &self.project.design {
            Some(folder) => Files::load(folder, cx),
            None => Ok(Files::default()),
        }
    }

    fn settings(&self, manifest: &Manifest) -> Result<BTreeMap<String, Setting>> {
        let mut settings = BTreeMap::new();
        for (name, value) in &self.project.set {
            let declared = manifest
                .settings
                .get(name)
                .with_context(|| format!("widget.toml has no setting called {name}"))?;
            let value = match Setting::from(&declared.default) {
                Setting::Text(_) => Setting::Text(value.clone()),
                Setting::Number(_) => Setting::Number(
                    value
                        .parse()
                        .with_context(|| format!("{name} has to be a number"))?,
                ),
                Setting::Toggle(_) => Setting::Toggle(
                    value
                        .parse()
                        .with_context(|| format!("{name} has to be true or false"))?,
                ),
            };
            settings.insert(name.clone(), value);
        }
        Ok(settings)
    }

    /// The sizes asked for, or else those the manifest lists.
    fn sizes(&self) -> Vec<Size> {
        match (&self.project.sizes[..], &self.design, &self.package) {
            ([], Some(design), _) => design.manifest.sizes.clone(),
            ([], None, Some(package)) => package.manifest.sizes.clone(),
            (sizes, ..) => sizes.to_vec(),
        }
    }

    fn news(&mut self, news: News, window: &mut Window, cx: &mut Context<Self>) {
        let result = match news {
            News::Building => {
                self.status = Status::Building;
                Ok(())
            }
            News::Failed(problem) => {
                self.status = Status::Failed(problem.into());
                Ok(())
            }
            News::Widget(package, took) => {
                self.package = Some(package);
                self.done(took);
                self.fill(true, cx)
            }
            News::Design(design, took) => {
                self.design = Some(design.clone());
                self.done(took);
                // The widget carries on, so what was clicked together stays.
                for (_, tile) in &self.tiles {
                    tile.read(cx).widget.design(Some(design.clone()));
                }
                self.fill(false, cx)
            }
            News::Files => self.refresh_files(cx),
        };
        if let Err(problem) = result {
            let problem = format!("{problem:#}");
            eprintln!("{problem}\n");
            self.status = Status::Failed(problem.into());
        }
        window.refresh();
        cx.notify();
    }

    fn done(&mut self, took: Duration) {
        self.status = Status::Ready(match took.as_millis() {
            short @ ..1000 => format!("Up to date in {short} ms"),
            _ => format!("Up to date in {:.1} s", took.as_secs_f32()),
        });
        println!("Up to date in {} ms", took.as_millis());
    }

    fn refresh_files(&mut self, cx: &mut Context<Self>) -> Result<()> {
        let style = self.style(cx)?;
        for (_, tile) in &self.tiles {
            let files = self.files(cx)?;
            tile.update(cx, |tile, cx| {
                tile.style = style.clone();
                tile.stage.update(cx, |stage, _| stage.set_files(files));
                cx.notify();
            });
        }
        if !matches!(self.status, Status::Building) {
            self.status = Status::Ready("Up to date".into());
        }
        Ok(())
    }

    /// Makes one tile for every size. `restart` gives existing ones the new
    /// widget.
    fn fill(&mut self, restart: bool, cx: &mut Context<Self>) -> Result<()> {
        let Some(package) = self.package.clone() else {
            return Ok(());
        };
        if self.project.design.is_some() && self.design.is_none() {
            return Ok(());
        }
        if let Some(design) = &self.design {
            design.manifest.check(&package.manifest)?;
        }
        let settings = self.settings(&package.manifest)?;
        let sizes = self.sizes();
        let same = self
            .tiles
            .iter()
            .map(|(size, _)| *size)
            .eq(sizes.iter().copied());
        if same && !restart {
            return Ok(());
        }
        let run = |size: Size| {
            let place = place(size, self.dark, &self.palette);
            self.runtime.run(
                &size.to_string(),
                &package,
                self.design.clone(),
                place,
                &settings,
            )
        };
        if same {
            for (size, tile) in &self.tiles {
                let widget = run(*size);
                tile.update(cx, |tile, cx| tile.replace(widget, cx));
            }
            return Ok(());
        }
        let style = self.style(cx)?;
        let mut tiles = Vec::new();
        for (index, size) in sizes.into_iter().enumerate() {
            let widget = run(size);
            let around = Surroundings {
                swatch: self.palette.tiles[index % self.palette.tiles.len()],
                dark: self.dark,
            };
            let (files, style, speed) = (self.files(cx)?, style.clone(), self.speed());
            let tile = cx.new(|cx| {
                let mut tile = Tile::new(widget, size, style, around, files, cx);
                tile.alone = false;
                tile.stage.update(cx, |stage, _| stage.speed = speed);
                tile
            });
            tiles.push((size, tile));
        }
        self.tiles = tiles;
        Ok(())
    }

    fn speed(&self) -> f32 {
        if self.slow { 0.2 } else { 1. }
    }

    fn replay(&mut self, cx: &mut Context<Self>) {
        for (_, tile) in &self.tiles {
            tile.update(cx, |tile, cx| {
                tile.stage.update(cx, |stage, _| stage.replay());
                cx.notify();
            });
        }
    }

    fn slow_down(&mut self, cx: &mut Context<Self>) {
        self.slow = !self.slow;
        let speed = self.speed();
        for (_, tile) in &self.tiles {
            let stage = tile.read(cx).stage.clone();
            stage.update(cx, |stage, _| stage.speed = speed);
        }
        cx.notify();
    }

    fn use_style(&mut self, id: &str, cx: &mut Context<Self>) {
        self.project.style = None;
        self.project.style_id = id.into();
        if let Err(problem) = self.refresh_files(cx) {
            self.status = Status::Failed(format!("{problem:#}").into());
        }
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Someone may be typing into the widget.
        if !self.focus.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        match event.keystroke.key.as_str() {
            "r" => self.replay(cx),
            "s" => self.slow_down(cx),
            key => {
                let number = key
                    .parse::<usize>()
                    .ok()
                    .and_then(|number| number.checked_sub(1));
                if self.design.is_none()
                    && let Some(id) = number.and_then(|number| STYLES.get(number))
                {
                    self.use_style(id, cx);
                }
            }
        }
    }

    fn control(
        &self,
        name: &'static str,
        key: String,
        on: bool,
        cx: &mut Context<Self>,
        act: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        div()
            .id(name)
            .h(px(30.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(7.))
            .rounded(px(8.))
            .when(on, |control| control.bg(rgba(0xffffff29)))
            .hover(|style| style.bg(rgba(0xffffff1a)))
            .active(|style| style.bg(rgba(0xffffff33)))
            .cursor_pointer()
            .child(name)
            .child(div().text_color(rgba(0xffffff99)).child(key))
            .on_click(cx.listener(move |this, _, _, cx| act(this, cx)))
            .into_any_element()
    }

    fn bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let (color, text) = match &self.status {
            Status::Building => (rgb(0xf2c14e), "Building".to_owned()),
            Status::Ready(text) => (rgb(0x6fcf97), text.clone()),
            Status::Failed(_) => (rgb(0xff7a66), "Showing the last version that worked".into()),
            Status::Crashed(_) => (rgb(0xff7a66), "Went wrong while running".into()),
        };
        let mut controls = Vec::new();
        if self.design.is_some() {
            controls
                .push(self.control("Replay", "R".into(), false, cx, |this, cx| this.replay(cx)));
            let slow = self.slow;
            controls.push(
                self.control("Slow motion", "S".into(), slow, cx, |this, cx| {
                    this.slow_down(cx);
                }),
            );
        } else {
            for (index, id) in STYLES.into_iter().enumerate() {
                let on = self.project.style.is_none() && self.project.style_id == id;
                let key = (index + 1).to_string();
                controls
                    .push(self.control(id, key, on, cx, move |this, cx| this.use_style(id, cx)));
            }
        }
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .h(px(46.))
            .px(px(10.))
            .bg(rgb(0x17191c))
            .child(
                div()
                    .size(px(9.))
                    .ml(px(6.))
                    .mr(px(6.))
                    .rounded_full()
                    .bg(color),
            )
            .child(div().flex_1().child(text))
            .children(controls)
            .into_any_element()
    }
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let problem = match &self.status {
            Status::Failed(problem) | Status::Crashed(problem) => Some(problem.clone()),
            _ => None,
        };
        let tiles = self.tiles.iter().map(|(size, tile)| {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(config::width(*size)))
                        .h(px(config::height(*size)))
                        .child(tile.clone()),
                )
                .child(
                    // Readable on any wallpaper.
                    div()
                        .self_start()
                        .px(px(8.))
                        .rounded(px(6.))
                        .bg(rgba(0x17191ccc))
                        .child(size.to_string()),
                )
        });
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family("IBM Plex Sans")
            .text_size(px(14.))
            .text_color(rgb(0xffffff))
            .bg(rgb(0x2a2d31))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    // The real wallpaper, as that is what it has to look good on.
                    .children(self.wallpaper.clone().map(|path| {
                        img(path).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover)
                    }))
                    .child(
                        div()
                            .id("tiles")
                            .size_full()
                            .overflow_y_scroll()
                            .p(px(28.))
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .content_start()
                            .gap(px(24.))
                            .children(tiles),
                    )
                    .children(problem.map(|problem| {
                        div()
                            .id("problem")
                            // On top, so that nothing below moves.
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .max_h(px(300.))
                            .overflow_y_scroll()
                            .p(px(16.))
                            .bg(rgb(0x2b1714))
                            .font_family(self.mono.clone())
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .children(problem.lines().map(|line| {
                                let bold = line.starts_with("error");
                                div()
                                    .min_h(px(19.))
                                    .when(bold, |line| line.font_weight(FontWeight::BOLD))
                                    // Runs of spaces matter in here.
                                    .child(line.replace(' ', "\u{a0}"))
                            }))
                    }))
            )
            .child(self.bar(cx))
    }
}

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
    cx.set_global(Desk {
        runtime: runtime.clone(),
        config,
    });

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

/// Each size is an instance of its own, named after it.
fn answer(bench: &mut Bench, size: &str, event: Event, cx: &mut Context<Bench>) {
    use trilith_runtime::Level;
    match event {
        Event::Log(level, text) => {
            println!("{size}: {text}");
            if level == Level::Error {
                let text = text
                    .lines()
                    .filter(|line| !line.starts_with("note: run with"));
                let text = text.collect::<Vec<_>>().join("\n");
                bench.status = Status::Crashed(format!("{size}: {text}").into());
                cx.notify();
            }
        }
        Event::Open(url) => cx.open_url(&url),
        Event::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
        Event::Notify { title, body } => println!("{size}: notification: {title}: {body}"),
        Event::Set(name, value) => println!("{size}: set {name} to {value:?}"),
    }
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
