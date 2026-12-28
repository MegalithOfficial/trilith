//! The window that shows the widget.

use super::*;

pub(super) const STYLES: [&str; 3] = ["glass", "blocks", "ink"];

pub(super) enum Status {
    Building,
    Ready(String),
    Failed(SharedString),
    /// It was built, but went wrong while running.
    Crashed(SharedString),
}

/// The window with one tile for every size.
pub struct Bench {
    pub(super) project: Project,
    /// What its instances are called before their size.
    prefix: &'static str,
    pub(super) runtime: Arc<Runtime>,
    pub(super) package: Option<Package>,
    pub(super) design: Option<Design>,
    pub(super) tiles: Vec<(Size, Entity<Tile>)>,
    pub(super) status: Status,
    pub(super) slow: bool,
    pub(super) palette: Palette,
    pub(super) dark: bool,
    pub(super) wallpaper: Option<PathBuf>,
    pub(super) focus: FocusHandle,
    /// Compiler messages only line up in one of these.
    pub(super) mono: SharedString,
}

/// The system's font for code.
pub(super) fn mono() -> Option<String> {
    let found = Command::new("fc-match")
        .args(["-f", "%{family[0]}", "monospace"])
        .output()
        .ok()?;
    String::from_utf8(found.stdout)
        .ok()
        .filter(|name| !name.is_empty())
}

impl Bench {
    /// Starts to build and watch `project`, until it is dropped. `around` is
    /// the colours of the wallpaper and whether it is dark.
    pub fn new(
        project: Project,
        prefix: &'static str,
        runtime: Arc<Runtime>,
        around: (Palette, bool),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (send, news) = async_channel::unbounded();
        let workshop = Workshop {
            project: project.clone(),
            runtime: runtime.clone(),
            news: send,
            widget_files: HashSet::new(),
            design_files: HashSet::new(),
        };
        let started = std::thread::Builder::new()
            .name("workshop".into())
            .spawn(move || {
                if let Err(problem) = workshop.run() {
                    eprintln!("trilith: files aren't watched any more: {problem:#}");
                }
            });
        cx.spawn_in(window, async move |this, cx| {
            while let Ok(news) = news.recv().await {
                let update = this.update_in(cx, |bench, window, cx| bench.news(news, window, cx));
                if update.is_err() {
                    return;
                }
            }
        })
        .detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            project,
            prefix,
            runtime,
            package: None,
            design: None,
            tiles: Vec::new(),
            status: match started {
                Ok(_) => Status::Building,
                Err(problem) => Status::Failed(format!("{problem:#}").into()),
            },
            slow: false,
            palette: around.0,
            dark: around.1,
            wallpaper: wallpaper::current().map(|(path, _)| path),
            focus,
            mono: mono().unwrap_or_else(|| "DejaVu Sans Mono".into()).into(),
        }
    }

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

    pub(super) fn news(&mut self, news: News, window: &mut Window, cx: &mut Context<Self>) {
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
        let folder = self.project.widget.clone();
        for (_, tile) in &self.tiles {
            let files = self.files(cx)?;
            tile.update(cx, |tile, cx| {
                tile.style = style.clone();
                tile.icons = Icons::of(&folder);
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
                &format!("{}{size}", self.prefix),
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
            let folder = self.project.widget.clone();
            let (files, style, speed) = (self.files(cx)?, style.clone(), self.speed());
            let tile = cx.new(|cx| {
                let mut tile = Tile::new(widget, size, style, around, files, cx);
                tile.icons = Icons::of(&folder);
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
                        img(path)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(gpui::ObjectFit::Cover)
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
                    })),
            )
            .child(self.bar(cx))
    }
}

impl Bench {
    /// Each size is an instance of its own, named after it.
    pub fn answer(&mut self, instance: &str, event: Event, cx: &mut Context<Self>) {
        let size = instance.strip_prefix(self.prefix).unwrap_or(instance);
        use trilith_runtime::Level;
        match event {
            Event::Log(level, text) => {
                println!("{size}: {text}");
                if level == Level::Error {
                    let text = text
                        .lines()
                        .filter(|line| !line.starts_with("note: run with"));
                    let text = text.collect::<Vec<_>>().join("\n");
                    self.status = Status::Crashed(format!("{size}: {text}").into());
                    cx.notify();
                }
            }
            Event::Open(url) => cx.open_url(&url),
            Event::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Event::Notify { title, body } => println!("{size}: notification: {title}: {body}"),
            Event::Set(name, value) => println!("{size}: set {name} to {value:?}"),
        }
    }
}
