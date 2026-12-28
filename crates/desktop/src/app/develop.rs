//! What people make themselves, shown while they work on it.

use super::{
    details::{corners, panel},
    *,
};
use crate::{
    dev::{Bench, Project},
    packages::{install, publish, store},
    tile::style,
};
use gpui::{AnyElement, FontWeight, PathPromptOptions};
use std::path::PathBuf;
use trilith_runtime::{DesignManifest, Event};

/// What instances in development are called before their size.
pub const BENCH: &str = "dev-";
const MOST_RECENT: usize = 12;

#[derive(Clone)]
struct Folder {
    path: PathBuf,
    kind: Kind,
    id: String,
    name: String,
    /// The widget a design is for.
    widget: Option<String>,
}

impl Folder {
    fn read(path: PathBuf) -> anyhow::Result<Self> {
        let (kind, id, name, widget) = if path.join("widget.toml").exists() {
            let manifest = Manifest::read(&path.join("widget.toml"))?;
            (Kind::Widget, manifest.id, manifest.name, None)
        } else if path.join("design.toml").exists() {
            let manifest = DesignManifest::read(&path.join("design.toml"))?;
            let widget = Some(manifest.widget);
            (Kind::Design, manifest.id, manifest.name, widget)
        } else {
            let text = std::fs::read_to_string(path.join("style.toml"))
                .context("it has no widget.toml, design.toml or style.toml")?;
            let id = path.file_name().unwrap_or_default().to_string_lossy();
            (Kind::Style, id.into(), style::name_in(&text)?, None)
        };
        Ok(Self {
            path,
            kind,
            id,
            name,
            widget,
        })
    }

    fn about(&self) -> String {
        match (&self.widget, self.kind) {
            (Some(widget), _) => format!("Design for {widget}"),
            (_, Kind::Style) => "Style".into(),
            _ => "Widget".into(),
        }
    }

    fn place(&self) -> String {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        match self.path.strip_prefix(&home) {
            Ok(path) => format!("~/{}", path.display()),
            Err(_) => self.path.display().to_string(),
        }
    }
}

enum Work {
    Running(&'static str),
    Done(SharedString),
    Failed(SharedString),
}

#[derive(Default)]
pub(super) struct Develop {
    recent: Vec<Folder>,
    open: Option<(Folder, Entity<Bench>)>,
    work: Option<Work>,
    problem: Option<SharedString>,
}

fn recent() -> PathBuf {
    crate::config::state().join("projects")
}

impl Develop {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        (self.open, self.work) = (None, None);
        self.look_again();
    }

    pub fn look_again(&mut self) {
        self.recent = std::fs::read_to_string(recent())
            .unwrap_or_default()
            .lines()
            .filter_map(|line| Folder::read(line.into()).ok())
            .collect();
    }

    fn remember(&mut self) {
        let paths = self.recent.iter().map(|folder| folder.path.to_str());
        let paths: Vec<_> = paths.flatten().collect();
        let written = std::fs::create_dir_all(crate::config::state())
            .and_then(|()| std::fs::write(recent(), paths.join("\n")));
        if let Err(error) = written {
            eprintln!("trilith: couldn't remember the project: {error}");
        }
    }
}

/// Passes on what a widget in development asks for.
pub fn answer_bench(instance: &str, event: Event, cx: &mut App) {
    let Some(window) = cx.global::<Desk>().app else {
        return;
    };
    let _ = window.update(cx, |shell, _, cx| {
        if let Some((_, bench)) = &shell.develop.open {
            bench.update(cx, |bench, cx| bench.answer(instance, event, cx));
        }
    });
}

impl Shell {
    fn choose_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let chosen = chosen.await;
            let _ = this.update_in(cx, |shell, window, cx| match chosen {
                Ok(Ok(Some(paths))) => {
                    if let Some(path) = paths.into_iter().next() {
                        shell.open_project(path, window, cx);
                    }
                }
                Ok(Err(error)) => {
                    shell.develop.problem =
                        Some(format!("The folder dialog didn't open: {error:#}").into());
                    cx.notify();
                }
                _ => {}
            });
        })
        .detach();
    }

    fn open_project(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let opened = Folder::read(path).and_then(|folder| {
            let project = Project::open(&folder.path)?;
            Ok((folder, project))
        });
        let (mut folder, project) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                self.develop.problem = Some(format!("It can't be shown: {error:#}").into());
                return;
            }
        };
        folder.path = project.folder().to_owned();
        let desk = cx.global::<Desk>();
        let around = (desk.palette.clone(), desk.is_mostly_dark());
        let runtime = desk.runtime.clone();
        let bench = cx.new(|cx| Bench::new(project, BENCH, runtime, around, window, cx));
        let develop = &mut self.develop;
        develop.recent.retain(|other| other.path != folder.path);
        develop.recent.insert(0, folder.clone());
        develop.recent.truncate(MOST_RECENT);
        develop.remember();
        develop.open = Some((folder, bench));
        (develop.problem, develop.work) = (None, None);
    }

    /// Does something that takes a while with the folder that is open.
    fn work(
        &mut self,
        name: &'static str,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Folder) -> anyhow::Result<()> + Send + 'static,
        done: impl FnOnce(&mut Self, &Folder, &mut Context<Self>) -> String + 'static,
    ) {
        let Some((folder, _)) = &self.develop.open else {
            return;
        };
        if matches!(self.develop.work, Some(Work::Running(_))) {
            return;
        }
        self.develop.work = Some(Work::Running(name));
        cx.notify();
        let folder = folder.clone();
        let working = cx
            .background_executor()
            .spawn(async move { (work(&folder), folder) });
        cx.spawn(async move |this, cx| {
            let (result, folder) = working.await;
            let _ = this.update(cx, |shell, cx| {
                let work = match result {
                    Ok(()) => Work::Done(done(shell, &folder, cx).into()),
                    Err(error) => Work::Failed(format!("{error:#}").into()),
                };
                // Another one may be open by now.
                let open = shell.develop.open.as_ref();
                shell.develop.work = open
                    .is_some_and(|(open, _)| open.path == folder.path)
                    .then_some(work);
                cx.notify();
            });
        })
        .detach();
    }

    fn install_project(&mut self, cx: &mut Context<Self>) {
        self.work(
            "Installing",
            cx,
            |folder| install::install(&folder.path),
            |shell, folder, cx| {
                desk::reload(folder.kind, &folder.id, folder.widget.as_deref(), cx);
                shell.previews = Previews::default();
                shell.reload(cx);
                "Installed".into()
            },
        );
    }

    fn pack_project(&mut self, cx: &mut Context<Self>) {
        self.work(
            "Packing",
            cx,
            |folder| publish::pack(&[&folder.path], &folder.path.join("dist")),
            |_, folder, cx| {
                cx.reveal_path(&folder.path.join("dist").join("trilith.toml"));
                format!(
                    "Packed. To publish it, add the files in dist to a release on GitHub and give \
                     the repository the topic {}.",
                    store::TOPIC
                )
            },
        );
    }

    pub(super) fn workbench(&mut self, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let Some((folder, bench)) = self.develop.open.clone() else {
            return self.projects(colors, cx).into_any_element();
        };
        let busy = matches!(self.develop.work, Some(Work::Running(_)));
        let button = |id, text, act: fn(&mut Self, &mut Context<Self>), cx: &mut Context<Self>| {
            self.button(id, text, colors.hover, colors.ink)
                .when(busy, |button| button.opacity(0.5))
                .when(!busy, |button| {
                    button.on_click(cx.listener(move |shell, _, _, cx| act(shell, cx)))
                })
        };
        let result = self.develop.work.as_ref().map(|work| {
            let (text, ink): (SharedString, _) = match work {
                Work::Running(name) => (format!("{name}…").into(), colors.quiet),
                Work::Done(text) => (text.clone(), colors.quiet),
                Work::Failed(problem) => (problem.clone(), colors.danger),
            };
            div()
                .id("result")
                .max_h(px(160.))
                .overflow_y_scroll()
                .pb(px(12.))
                .px(px(6.))
                .text_color(ink)
                .child(text)
        });
        div()
            .flex_1()
            .min_w_0()
            .pl(px(12.))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .pl(px(6.))
                    .pr(px(12.))
                    .pb(px(12.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(20.))
                                    .line_height(px(26.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(folder.name.clone()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_color(colors.quiet)
                                    .child(folder.place()),
                            ),
                    )
                    .child(
                        self.button("icons", "Icons", colors.hover, colors.ink)
                            .on_click(cx.listener(|shell, _, window, cx| {
                                shell.open_icons(window, cx);
                            })),
                    )
                    .child(button("install", "Install", Self::install_project, cx))
                    .child(button("pack", "Pack for release", Self::pack_project, cx)),
            )
            .children(result)
            .child(
                panel(colors)
                    .child(div().flex_1().min_h_0().child(bench))
                    .children(corners(colors)),
            )
            .into_any_element()
    }

    fn projects(&self, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let line = |(index, folder): (usize, &Folder)| {
            let (path, gone) = (folder.path.clone(), folder.path.clone());
            div()
                .id(("project", index))
                .flex()
                .items_center()
                .gap(px(14.))
                .px(px(14.))
                .py(px(10.))
                .rounded(px(12.))
                .hover(|style| style.bg(colors.hover))
                .on_click(cx.listener(move |shell, _, window, cx| {
                    shell.open_project(path.clone(), window, cx);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(folder.name.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_color(colors.quiet)
                                .child(folder.place()),
                        ),
                )
                .child(div().text_color(colors.quiet).child(folder.about()))
                .child(
                    div()
                        .id(("forget", index))
                        .size(px(28.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .hover(|style| style.bg(colors.border))
                        .on_click(cx.listener(move |shell, _, _, cx| {
                            cx.stop_propagation();
                            shell.develop.recent.retain(|other| other.path != gone);
                            shell.develop.remember();
                            cx.notify();
                        }))
                        .child(ui::icon("x", 13., colors.quiet)),
                )
        };
        let lines: Vec<_> = self.develop.recent.iter().enumerate().map(line).collect();
        let problem = self.develop.problem.clone();
        div()
            .id("projects")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w_full()
                    .max_w(px(680.))
                    .px(px(28.))
                    .pt(px(48.))
                    .pb(px(28.))
                    .child(
                        div()
                            .text_size(px(30.))
                            .line_height(px(36.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Make your own"),
                    )
                    .child(div().mt(px(8.)).text_color(colors.quiet).child(
                        "Open the folder of a widget, design or style. You see it in every size, \
                         and it is built again whenever you save a file.",
                    ))
                    .child(
                        div()
                            .mt(px(18.))
                            .flex()
                            .gap(px(8.))
                            .child(
                                self.button("open", "Open folder", colors.accent, colors.on_accent)
                                    .on_click(cx.listener(|shell, _, window, cx| {
                                        shell.choose_project(window, cx);
                                    })),
                            )
                            .child(
                                self.button("icons", "Icons", colors.hover, colors.ink)
                                    .on_click(cx.listener(|shell, _, window, cx| {
                                        shell.open_icons(window, cx);
                                    })),
                            ),
                    )
                    .children(
                        problem.map(|text| div().mt(px(14.)).text_color(colors.danger).child(text)),
                    )
                    .child(
                        div()
                            .mt(px(28.))
                            .mx(px(-14.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .children(lines),
                    ),
            )
    }
}
