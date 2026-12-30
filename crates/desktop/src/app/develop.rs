use super::*;
use crate::{
    dev::{Bench, Project},
    packages::{create, install, publish, store},
    tile::{sample, style},
};
use gpui::{AnyElement, Div, FontWeight, PathPromptOptions};
use installed::{COVER, EDGE, cards, grid, notice};
use std::path::PathBuf;
use trilith_runtime::{DesignManifest, Event};

pub const BENCH: &str = "dev-";
const MOST_RECENT: usize = 12;

#[derive(Clone)]
struct Folder {
    path: PathBuf,
    kind: Kind,
    id: String,
    name: String,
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
    /// Starts with `from`, or else with the style of the desktop.
    pub(super) fn new_style(&mut self, from: Option<String>, cx: &mut Context<Self>) {
        let from = from.unwrap_or_else(|| cx.global::<Desk>().config.style.clone());
        if self.tab != Tab::Styles {
            self.go(Tab::Styles, cx);
        }
        self.close_editor(cx);
        match create::style(&crate::config::data().join("styles"), &from) {
            Ok(id) => self.edit_style(&id, cx),
            Err(error) => {
                self.develop.problem = Some(format!("The style wasn't created: {error:#}").into());
            }
        }
        cx.notify();
    }

    fn edit_style(&mut self, id: &str, cx: &mut Context<Self>) {
        let picture = self.picture.clone();
        match Editor::open(id, picture, cx) {
            Ok(editor) => {
                self.editor = Some(editor);
                self.turn_page();
            }
            Err(error) => {
                self.develop.problem = Some(format!("It can't be opened: {error:#}").into());
            }
        }
        cx.notify();
    }

    pub(super) fn close_editor(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.take() {
            editor.update(cx, |editor, cx| editor.save(cx));
            self.previews = Previews::default();
            self.reload(cx);
        }
        self.develop.close();
    }

    pub(super) fn delete_style(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.may_edit(cx) {
            return;
        }
        let name = self.dress_name(id);
        if let Err(error) = packages::remove(Kind::Style, id, None) {
            return self.say(format!("It couldn't be deleted: {error:#}"), cx);
        }
        desk::edit(cx, |config| {
            if config.style == id {
                config.style = "glass".into();
            }
            for slot in &mut config.widgets {
                slot.style.take_if(|style| style == id);
            }
        });
        self.past.clear();
        self.reload(cx);
        self.say(format!("{name} is deleted"), cx);
    }

    pub(super) fn back_title(
        &self,
        name: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = self.colors;
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(
                map::small_icon("caret-left", colors)
                    .size(px(34.))
                    .ml(px(-8.))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|shell, _, _, cx| shell.back(cx))),
            )
            .child(nav::title(name))
            .into_any_element()
    }

    /// The styles of the user, or what is open of them.
    pub(super) fn styles(
        &mut self,
        room: (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> nav::View {
        let colors = self.colors;
        if let Some(icons) = self.icons.take() {
            let view = self.gallery(&icons, room.0, cx);
            self.icons = Some(icons);
            return view;
        }
        if let Some(editor) = self.editor.clone() {
            let tools = editor.update(cx, |editor, cx| editor.tools(colors, cx));
            let name = editor.read(cx).name_field(colors);
            let title = div()
                .flex()
                .items_center()
                .child(self.back_title("", cx))
                .child(name)
                .into_any_element();
            return nav::View {
                title,
                tools,
                body: editor.into_any_element(),
            };
        }
        if let Some((folder, bench)) = self.develop.open.clone() {
            return self.workbench(&folder, bench, cx);
        }
        self.own_styles(room, window, cx)
    }

    fn own_styles(
        &mut self,
        (wide, tall): (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> nav::View {
        let colors = self.colors;
        let own = (0..self.dresses.len()).filter(|index| self.dresses[*index].is_own);
        let own: Vec<_> = own.collect();
        let new = self
            .main_button("new", "New style")
            .on_click(cx.listener(|shell, _, _, cx| shell.new_style(None, cx)))
            .into_any_element();
        let styles = if own.is_empty() {
            let text = "A new style starts with the one your widgets wear. Give it your own \
                        colors, fonts and shapes.";
            div().h(px((tall - 300.).max(240.))).child(notice(
                "You have no style of your own yet",
                text,
                colors,
            ))
        } else {
            let cards = own
                .into_iter()
                .map(|index| self.style_card(index, wide, window, cx));
            let cards = cards.collect();
            grid(wide, cards)
        };
        let problem = self.develop.problem.clone();
        let problem = problem.map(|text| {
            div()
                .px(px(EDGE))
                .pb(px(14.))
                .text_color(colors.danger)
                .child(text)
        });
        let body = div()
            .id("styles")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pt(px(4.))
            .pb(px(28.))
            .children(problem)
            .child(styles)
            .child(self.projects(cx))
            .into_any_element();
        nav::View {
            title: nav::title("Your styles").into_any_element(),
            tools: vec![new],
            body,
        }
    }

    fn style_card(
        &self,
        index: usize,
        wide: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = self.colors;
        let dress = &self.dresses[index];
        let is_worn = cx.global::<Desk>().config.style == dress.id;
        let (edit, open) = (dress.id.clone(), dress.id.clone());
        let (wear, delete) = (dress.id.clone(), dress.id.clone());
        let wear = match is_worn {
            true => ui::button("wear", "Worn", gpui::transparent_black(), colors.quiet),
            false => self
                .button("wear", "Wear")
                .on_click(cx.listener(move |shell, _, _, cx| shell.wear(&wear, cx))),
        };
        let edit = self
            .button("edit", "Edit")
            .on_click(cx.listener(move |shell, _, _, cx| shell.edit_style(&edit, cx)));
        let bin = map::small_icon("trash", colors)
            .size(px(34.))
            .on_click(cx.listener(move |shell, _, _, cx| {
                shell.ask_to_delete(Unwanted::Style(delete.clone()), cx);
            }));
        div()
            .id(SharedString::from(format!("own {}", dress.id)))
            .min_w_0()
            .child(
                self.style_picture(&dress.style, cards(wide).1, window, cx)
                    .child(
                        shield("picture")
                            .rounded(px(round::PANEL))
                            .border_1()
                            .border_color(colors.border)
                            .hover(|style| style.border_color(colors.quiet))
                            .on_click(
                                cx.listener(move |shell, _, _, cx| shell.edit_style(&open, cx)),
                            ),
                    ),
            )
            .child(
                div()
                    .mt(px(10.))
                    .px(px(2.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(dress.name.clone()),
                    )
                    .child(wear)
                    .child(edit)
                    .child(bin),
            )
            .into_any_element()
    }

    /// A few made-up widgets in the style.
    fn style_picture(&self, style: &Style, width: f32, window: &mut Window, cx: &App) -> Div {
        let extent = sample::extent();
        let scale = (COVER - 24.) / extent.1;
        let press: sample::Press = Rc::new(|_, _, _| {});
        let around = |index| self.surroundings(index, cx);
        let samples = sample::samples(style, around, scale, 0, &press, window);
        div()
            .relative()
            .w(px(width))
            .h(px(COVER))
            .flex()
            .items_center()
            .justify_center()
            .child(self.backdrop((width, COVER), round::PANEL))
            .child(
                div()
                    .relative()
                    .w(px(extent.0 * scale))
                    .h(px(extent.1 * scale))
                    .children(samples),
            )
    }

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
                    let text = format!("The folder dialog didn't open: {error:#}");
                    shell.say(text, cx);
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
        self.turn_page();
    }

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
        let work = move || (work(&folder), folder);
        Self::in_background(cx, work, |shell, (result, folder), cx| {
            let work = match result {
                Ok(()) => Work::Done(done(shell, &folder, cx).into()),
                Err(error) => Work::Failed(reason(&error)),
            };
            let open = shell.develop.open.as_ref();
            shell.develop.work = open
                .is_some_and(|(open, _)| open.path == folder.path)
                .then_some(work);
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

    fn workbench(
        &self,
        folder: &Folder,
        bench: Entity<Bench>,
        cx: &mut Context<Self>,
    ) -> nav::View {
        let colors = self.colors;
        let busy = matches!(self.develop.work, Some(Work::Running(_)));
        let button = |id, text, act: fn(&mut Self, &mut Context<Self>), cx: &mut Context<Self>| {
            self.button(id, text)
                .when(busy, |button| button.opacity(0.5))
                .when(!busy, |button| {
                    button.on_click(cx.listener(move |shell, _, _, cx| act(shell, cx)))
                })
                .into_any_element()
        };
        let (text, ink) = match &self.develop.work {
            None => (short(&folder.path).into(), colors.quiet),
            Some(Work::Running(name)) => (SharedString::from(*name), colors.quiet),
            Some(Work::Done(text)) => (text.clone(), colors.quiet),
            Some(Work::Failed(problem)) => (problem.clone(), colors.danger),
        };
        let icons = self
            .button("icons", "Icons")
            .on_click(cx.listener(|shell, _, window, cx| shell.open_icons(window, cx)))
            .into_any_element();
        let body = div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("result")
                    .flex_none()
                    .max_h(px(160.))
                    .overflow_y_scroll()
                    .px(px(EDGE))
                    .pb(px(12.))
                    .text_color(ink)
                    .child(text),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(colors.border)
                    .child(bench),
            )
            .into_any_element();
        nav::View {
            title: self.back_title(folder.name.clone(), cx),
            tools: vec![
                icons,
                button("install", "Install", Self::install_project, cx),
                button("pack", "Pack for release", Self::pack_project, cx),
            ],
            body,
        }
    }

    fn projects(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let colors = self.colors;
        let line = |(index, folder): (usize, &Folder)| {
            let (path, gone) = (folder.path.clone(), folder.path.clone());
            div()
                .id(("project", index))
                .flex()
                .items_center()
                .gap(px(14.))
                .px(px(14.))
                .py(px(10.))
                .rounded(px(round::PANEL))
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
                                .child(short(&folder.path)),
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
                        .rounded(px(round::CONTROL))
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
        let intro = "Open the folder of a widget, design or style that you write. It shows every \
                     change as soon as you save it.";
        let open = self
            .button("open", "Open a folder")
            .on_click(cx.listener(|shell, _, window, cx| shell.choose_project(window, cx)));
        let icons = self
            .button("icons", "See all icons")
            .on_click(cx.listener(|shell, _, window, cx| shell.open_icons(window, cx)));
        div()
            .mt(px(36.))
            .mx(px(EDGE))
            .pt(px(22.))
            .border_t_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(inspector::heading("Projects"))
                            .child(div().text_color(colors.quiet).child(intro)),
                    )
                    .child(icons)
                    .child(open),
            )
            .child(div().mt(px(12.)).mx(px(-14.)).children(lines))
    }
}
