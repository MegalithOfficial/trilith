use super::*;

pub(super) enum News {
    Building,
    Widget(Package, Duration),
    Design(Design, Duration),
    Files,
    Failed(String),
}

pub(super) struct Workshop {
    pub(super) project: Project,
    pub(super) runtime: Arc<Runtime>,
    pub(super) news: async_channel::Sender<News>,
    pub(super) widget_files: HashSet<PathBuf>,
    pub(super) design_files: HashSet<PathBuf>,
}

impl Workshop {
    fn tell(&self, news: News) {
        let _ = self.news.send_blocking(news);
    }

    fn widget(&mut self) -> Result<()> {
        let started = Instant::now();
        let folder = self.project.widget.clone();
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

    fn concerns(path: &Path, folder: &Path, files: &HashSet<PathBuf>) -> bool {
        files.contains(path)
            || path.starts_with(folder.join("src"))
            || ["Cargo.toml", "widget.toml", "design.toml"]
                .iter()
                .any(|name| path == folder.join(name))
    }

    pub(super) fn run(mut self) -> Result<()> {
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
            if files {
                self.tell(News::Files);
            }
            if widget {
                built[0] = self.try_to(Self::widget);
            }
            if design && built[0] {
                built[1] = self.project.design.is_none() || self.try_to(Self::design);
            }

            /* A crate can use files outside its own folder. Folders are watched
            because editors save by replacing the file, which ends a watch on
            the file itself. */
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
                folders.extend(["src", "fonts", "images", "icons"].map(|name| folder.join(name)));
            }
            for folder in folders {
                if folder.is_dir() && !watched.contains(&folder) {
                    watcher.watch(&folder, RecursiveMode::NonRecursive)?;
                    watched.insert(folder);
                }
            }

            (widget, design, files) = (false, false, false);
            while !(widget || design || files) {
                let mut paths = match changes.recv_timeout(Duration::from_millis(500)) {
                    Ok(paths) => paths,
                    Err(mpsc::RecvTimeoutError::Timeout) if self.news.is_closed() => return Ok(()),
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(gone) => return Err(gone.into()),
                };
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
                    files |= path.starts_with(project.widget.join("icons"));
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
            widget |= !built[0];
            design |= !built[1];
        }
    }
}
