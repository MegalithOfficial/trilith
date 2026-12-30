mod color;
mod panel;

use crate::{
    desk::{self, Desk},
    packages::{
        bundle::{self, Kind},
        create,
    },
    tile::{
        sample,
        style::{self, Color, Style, Surroundings},
    },
    ui::{self, Colors, drag::Held, input::TextInput, round},
};
use anyhow::{Context as _, Result};
use color::Hsv;
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, Hsla, MouseButton, ObjectFit, PathPromptOptions,
    RenderImage, SharedString, Task, Window, deferred, div, img, prelude::*, px, rgb,
};
use std::{path::PathBuf, rc::Rc, sync::Arc, time::Duration};
use toml_edit::{DocumentMut, Item, Value};
use trilith_runtime::view::Role;

const PANEL: f32 = 308.;
const MOST_STEPS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Colors,
    Text,
    Shape,
    Motion,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Paint {
    Back,
    Ink,
    Quiet,
    Fill,
    Accent,
    Warning,
}

impl Paint {
    fn path(self) -> [&'static str; 2] {
        match self {
            Self::Back => ["tile", "back"],
            Self::Ink => ["colors", "ink"],
            Self::Quiet => ["colors", "quiet"],
            Self::Fill => ["colors", "fill"],
            Self::Accent => ["colors", "accent"],
            Self::Warning => ["colors", "warning"],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    Wallpaper,
    Dark,
    Light,
}

pub struct Editor {
    id: String,
    folder: PathBuf,
    text: String,
    style: Style,
    past: Vec<String>,
    next: Vec<String>,
    /// The control that made the last step. Its next changes join that step.
    last: Option<&'static str>,
    unsaved: bool,
    saving: Task<()>,
    tab: Tab,
    role: Role,
    ground: Ground,
    picking: Option<(Paint, Hsv)>,
    held: Held,
    replays: usize,
    starts: Vec<(&'static str, Style)>,
    choosing: bool,
    choosing_font: bool,
    own_fonts: Vec<SharedString>,
    fonts: Rc<Vec<SharedString>>,
    name: Entity<TextInput>,
    hex: Entity<TextInput>,
    picture: Option<Arc<RenderImage>>,
    said: Option<SharedString>,
    problem: Option<SharedString>,
}

/// Keeps the comment behind the old value.
fn put(document: &mut DocumentMut, path: &[&str], value: impl Into<Value>) {
    let mut item = document.as_item_mut();
    for name in path {
        item = &mut item[*name];
    }
    let mut value = value.into();
    if let Some(old) = item.as_value() {
        *value.decor_mut() = old.decor().clone();
    }
    *item = Item::Value(value);
}

fn number(value: f32) -> Value {
    i64::from(value.round() as i32).into()
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Hero => "hero",
        Role::Title => "title",
        Role::Body => "body",
        Role::Label => "label",
        Role::Quiet => "quiet",
    }
}

impl Editor {
    pub fn open(id: &str, picture: Option<Arc<RenderImage>>, cx: &mut App) -> Result<Entity<Self>> {
        let folder = bundle::place(Kind::Style, id, None);
        let text = std::fs::read_to_string(folder.join("style.toml"))
            .with_context(|| format!("couldn't read {}", folder.display()))?;
        let style = Style::read(&folder, cx)?;
        let starts = style::built_in()
            .filter_map(|(id, _)| Some((id, Style::load(id, cx).ok()?)))
            .collect();
        let field = |cx: &mut Context<Self>, submit: fn(&mut Self, String, &mut Context<Self>)| {
            let this = cx.weak_entity();
            cx.new(|cx| {
                let mut input = TextInput::new(cx);
                input.on_submit = Some(Rc::new(move |text, cx| {
                    let _ = this.update(cx, |editor, cx| submit(editor, text, cx));
                }));
                input
            })
        };
        let name = style.name.clone();
        Ok(cx.new(|cx| {
            let mut editor = Self {
                id: id.into(),
                folder,
                text,
                style,
                past: Vec::new(),
                next: Vec::new(),
                last: None,
                unsaved: false,
                saving: Task::ready(()),
                tab: Tab::Colors,
                role: Role::Hero,
                ground: Ground::Wallpaper,
                picking: None,
                held: Held::default(),
                replays: 0,
                starts,
                choosing: false,
                choosing_font: false,
                own_fonts: Vec::new(),
                fonts: Rc::default(),
                name: cx.new(|cx| {
                    let mut input = TextInput::new(cx);
                    input.stays = true;
                    input.set_text(&name, cx);
                    input
                }),
                hex: field(cx, Self::type_color),
                picture,
                said: None,
                problem: None,
            };
            cx.observe(&editor.name, |editor, _, cx| editor.rename(cx))
                .detach();
            editor.list_fonts(cx);
            editor
        }))
    }

    fn list_fonts(&mut self, cx: &App) {
        let files = style::font_files(&self.folder).unwrap_or_default();
        let own = files.iter().filter_map(|(_, bytes)| style::family(bytes));
        self.own_fonts = own.map(SharedString::from).collect();
        self.own_fonts.sort();
        self.own_fonts.dedup();
        let mut others = cx.text_system().all_font_names();
        others.sort_by_key(|name| name.to_lowercase());
        others.dedup();
        others.retain(|name| {
            !name.starts_with('.') && !self.own_fonts.iter().any(|own| **own == **name)
        });
        let others = others.into_iter().map(SharedString::from);
        self.fonts = Rc::new(self.own_fonts.iter().cloned().chain(others).collect());
    }

    /// Changes that a control makes `during` a drag are undone together.
    fn edit(
        &mut self,
        during: Option<&'static str>,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut DocumentMut),
    ) {
        let Ok(mut document) = self.text.parse::<DocumentMut>() else {
            return;
        };
        change(&mut document);
        let text = document.to_string();
        if text == self.text {
            return;
        }
        let before = self.text.clone();
        let joins = during.is_some() && self.last == during;
        if self.show(text, cx) {
            if !joins {
                self.past.push(before);
                let extra = self.past.len().saturating_sub(MOST_STEPS);
                self.past.drain(..extra);
            }
            self.next.clear();
            self.last = during;
        }
    }

    fn show(&mut self, text: String, cx: &mut Context<Self>) -> bool {
        cx.notify();
        match toml::from_str(&text) {
            Ok(style) => {
                (self.text, self.style) = (text, style);
                (self.said, self.problem) = (None, None);
            }
            Err(error) => {
                self.problem = Some(format!("That doesn't work: {error}").into());
                return false;
            }
        }
        self.unsaved = true;
        self.saving = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            let _ = this.update(cx, |editor, cx| editor.save(cx));
        });
        true
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        if !self.unsaved {
            return;
        }
        let path = self.folder.join("style.toml");
        let temporary = path.with_extension("tmp");
        let written = std::fs::write(&temporary, &self.text)
            .and_then(|()| std::fs::rename(&temporary, &path));
        match written {
            Ok(()) => self.unsaved = false,
            Err(error) => {
                self.problem = Some(format!("The style couldn't be saved: {error}").into());
                cx.notify();
            }
        }
        let texts = sample::ROLES.map(|role| self.style.text(role).font.as_deref());
        let used: Vec<_> = texts
            .into_iter()
            .flatten()
            .chain([&*self.style.font])
            .collect();
        if let Err(error) = create::settle_fonts(&self.folder, &used) {
            self.problem = Some(format!("The fonts couldn't be copied: {error:#}").into());
        }
        self.list_fonts(cx);
        cx.notify();
        let (id, style) = (self.id.clone(), self.style.clone());
        cx.defer(move |cx| desk::restyle(&id, &style, cx));
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.past.pop() {
            self.next.push(self.text.clone());
            self.go_to(text, cx);
        }
    }

    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.next.pop() {
            self.past.push(self.text.clone());
            self.go_to(text, cx);
        }
    }

    fn go_to(&mut self, text: String, cx: &mut Context<Self>) {
        (self.last, self.picking) = (None, None);
        self.show(text, cx);
        let name = self.style.name.clone();
        self.name.update(cx, |input, cx| input.set_text(&name, cx));
    }

    fn rename(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).text().to_owned();
        if !name.is_empty() {
            self.edit(Some("name"), cx, |document| put(document, &["name"], name));
        }
    }

    fn start_from(&mut self, id: &str, cx: &mut Context<Self>) {
        let name = self.style.name.clone();
        match create::copy(&self.folder, id, &name) {
            Ok(text) => {
                self.edit(None, cx, |document| {
                    *document = text.parse().expect("it was just written");
                });
                self.picking = None;
                self.choosing = false;
                self.replays += 1;
                self.list_fonts(cx);
            }
            Err(error) => self.problem = Some(format!("{error:#}").into()),
        }
        cx.notify();
    }

    fn around(&self, index: usize, cx: &App) -> Surroundings {
        let desk = cx.global::<Desk>();
        let tiles = &desk.palette.tiles;
        Surroundings {
            swatch: tiles[index % tiles.len()],
            dark: match self.ground {
                Ground::Wallpaper => desk.is_mostly_dark(),
                Ground::Dark => true,
                Ground::Light => false,
            },
        }
    }

    fn paint(&self, paint: Paint) -> Option<Color> {
        let colors = &self.style.colors;
        Some(match paint {
            Paint::Back => return self.style.tile.back,
            Paint::Ink => colors.ink,
            Paint::Quiet => colors.quiet,
            Paint::Fill => colors.fill,
            Paint::Accent => colors.accent,
            Paint::Warning => colors.warning,
        })
    }

    fn color(&self, paint: Paint, cx: &App) -> Hsla {
        let around = self.around(0, cx);
        self.paint(paint)
            .map_or(gpui::black().alpha(0.), |color| color.on(&around))
    }

    fn set_color(
        &mut self,
        during: Option<&'static str>,
        paint: Paint,
        color: Hsla,
        cx: &mut Context<Self>,
    ) {
        self.edit(during, cx, |document| {
            put(document, &paint.path(), color::hex(color));
            if paint == Paint::Ink {
                let track = color::hex(color.alpha(0.14));
                put(document, &["colors", "track"], track);
            }
        });
    }

    fn follow_wallpaper(&mut self, paint: Paint, cx: &mut Context<Self>) {
        let now = self.color(paint, cx);
        if !matches!(self.paint(paint), None | Some(Color::Fixed(_))) {
            return self.set_color(None, paint, now, cx);
        }
        let see_through = self.color(Paint::Back, cx).a < 0.3;
        let color = match paint {
            Paint::Back => "wallpaper-back",
            _ if see_through => "contrast",
            Paint::Ink | Paint::Quiet => "wallpaper-ink",
            _ => "wallpaper-accent",
        };
        self.picking = None;
        self.edit(None, cx, |document| {
            put(document, &paint.path(), color);
            if paint == Paint::Ink {
                put(document, &["colors", "track"], "#80808038");
            }
        });
    }

    fn type_color(&mut self, text: String, cx: &mut Context<Self>) {
        let Some((paint, _)) = self.picking else {
            return;
        };
        let text = format!("#{}", text.trim_start_matches('#'));
        match gpui::Rgba::try_from(text.as_str()) {
            Ok(color) => {
                let color: Hsla = color.into();
                self.picking = Some((paint, Hsv::of(color)));
                self.set_color(None, paint, color, cx);
            }
            Err(_) => {
                self.problem = Some(format!("{text} isn't a color like #2a6fcc.").into());
                cx.notify();
            }
        }
    }

    fn is_hard_to_read(&self, cx: &App) -> bool {
        let back = self.color(Paint::Back, cx);
        back.a > 0.5 && color::contrast(back.alpha(1.), self.color(Paint::Ink, cx)) < 4.5
    }

    fn make_readable(&mut self, cx: &mut Context<Self>) {
        let back = self.color(Paint::Back, cx).alpha(1.);
        let on_light = color::contrast(back, gpui::black()) > color::contrast(back, gpui::white());
        let (ink, quiet) = if on_light {
            ("#1b1c1f", "#1b1c1fc8")
        } else {
            ("#ffffff", "#ffffffd0")
        };
        self.edit(None, cx, |document| {
            put(document, &["colors", "ink"], ink);
            put(document, &["colors", "quiet"], quiet);
            put(document, &["colors", "track"], format!("{ink}24"));
        });
    }

    fn set_font(&mut self, name: &str, cx: &mut Context<Self>) {
        self.edit(None, cx, |document| {
            put(document, &["font"], name);
            let texts = document["text"].as_table_like_mut();
            for (_, kind) in texts.into_iter().flat_map(|texts| texts.iter_mut()) {
                if let Some(kind) = kind.as_table_like_mut() {
                    kind.remove("font");
                }
            }
        });
    }

    fn add_font(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Add".into()),
        });
        cx.spawn(async move |this, cx| {
            let chosen = chosen.await;
            let _ = this.update(cx, |editor, cx| {
                let added = match chosen {
                    Ok(Ok(Some(files))) => editor.take_fonts(&files, cx),
                    Ok(Err(error)) => Err(error.context("the file dialog didn't open")),
                    _ => return,
                };
                if let Err(error) = added {
                    editor.problem = Some(format!("The font wasn't added: {error:#}").into());
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn take_fonts(&mut self, files: &[PathBuf], cx: &mut Context<Self>) -> Result<()> {
        let family = create::add_fonts(&self.folder, files)?;
        style::add_fonts(style::fonts(&self.folder)?, cx)?;
        self.list_fonts(cx);
        self.set_font(&family, cx);
        Ok(())
    }

    fn is_used(&self, cx: &App) -> bool {
        let config = &cx.global::<Desk>().config;
        config.style == self.id && config.widgets.iter().all(|slot| slot.style.is_none())
    }

    fn use_it(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        if cx.global::<Desk>().arranging.is_some() {
            self.problem = Some("Finish arranging the desktop first.".into());
            return cx.notify();
        }
        let id = self.id.clone();
        desk::edit(cx, |config| {
            config.style = id;
            for slot in &mut config.widgets {
                slot.style = None;
            }
        });
        cx.notify();
    }

    fn export(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        let chosen = cx.prompt_for_new_path(&home, Some(&format!("{}.trilith", self.id)));
        let folder = self.folder.clone();
        cx.spawn(async move |this, cx| {
            let written = match chosen.await {
                Ok(Ok(Some(path))) => bundle::pack(&folder, Kind::Style, None)
                    .and_then(|bytes| Ok(std::fs::write(&path, bytes)?))
                    .map(|()| path),
                Ok(Err(error)) => Err(error.context("the file dialog didn't open")),
                _ => return,
            };
            let _ = this.update(cx, |editor, cx| {
                match written {
                    Ok(path) => editor.said = Some(format!("Saved {}", path.display()).into()),
                    Err(error) => {
                        editor.problem = Some(format!("It wasn't exported: {error:#}").into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn behind(&self, cx: &App) -> Hsla {
        match self.ground {
            Ground::Wallpaper => cx.global::<Desk>().palette.tiles[1].back,
            Ground::Dark => rgb(0x1d2b33).into(),
            Ground::Light => rgb(0xdce6ea).into(),
        }
    }

    fn stage(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let view = window.viewport_size();
        let (width, height) = sample::extent();
        let room = (
            f32::from(view.width) - PANEL - 344.,
            f32::from(view.height) - 210.,
        );
        let scale = (room.0 / width).min(room.1 / height).clamp(0.3, 1.);
        let editor = cx.weak_entity();
        let press: sample::Press = Rc::new(move |at, _, cx| {
            let _ = editor.update(cx, |editor, cx| {
                if let Some(role) = sample::ROLES.get(at as usize) {
                    (editor.tab, editor.role) = (Tab::Text, *role);
                    editor.last = None;
                    cx.notify();
                }
            });
        });
        let around: Vec<_> = (0..6).map(|index| self.around(index, cx)).collect();
        let samples = sample::samples(
            &self.style,
            |index| around[index],
            scale,
            self.replays,
            &press,
            window,
        );
        let picture = self
            .picture
            .clone()
            .filter(|_| self.ground == Ground::Wallpaper);

        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .relative()
            .rounded(px(round::PANEL))
            .overflow_hidden()
            .bg(self.behind(cx))
            .children(picture.map(|picture| {
                img(picture)
                    .absolute()
                    .size_full()
                    .rounded(px(round::PANEL))
                    .object_fit(ObjectFit::Cover)
            }))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .relative()
                            .w(px(width * scale))
                            .h(px(height * scale))
                            .children(samples),
                    ),
            )
            .into_any_element()
    }

    fn starts(&self, colors: Colors, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (around, behind) = (self.around(0, cx), self.behind(cx));
        let starts: Vec<_> =
            self.starts
                .iter()
                .map(|(id, style)| {
                    let id = *id;
                    let back = style.tile.back.map(|back| back.on(&around).alpha(1.));
                    let hero = style.text(Role::Hero);
                    let font = hero.font.clone().unwrap_or_else(|| style.font.clone());
                    div()
                        .id(id)
                        .w(px(68.))
                        .flex_none()
                        .p(px(3.))
                        .rounded(px(round::CONTROL))
                        .hover(|style| style.bg(colors.hover))
                        .on_click(cx.listener(move |editor, _, _, cx| editor.start_from(id, cx)))
                        .child(
                            div()
                                .h(px(42.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px((style.tile.radius / 2.4)
                                    .min(round::inside(round::CONTROL, 3.))))
                                .bg(back.unwrap_or(behind))
                                .text_color(style.colors.ink.on(&around))
                                .font_family(font)
                                .font_weight(hero.weight())
                                .text_size(px(22.))
                                .child("12"),
                        )
                        .child(
                            div()
                                .text_center()
                                .text_size(px(13.))
                                .line_height(px(20.))
                                .child(style.name.clone()),
                        )
                })
                .collect();
        let starts = self.choosing.then(|| {
            div()
                .absolute()
                .right_0()
                .top(px(42.))
                .p(px(8.))
                .rounded(px(round::around(round::CONTROL, 8.)))
                .bg(colors.pop)
                .border_1()
                .border_color(colors.border)
                .shadow_lg()
                .flex()
                .occlude()
                .on_mouse_down_out(cx.listener(|editor, _, _, cx| {
                    editor.choosing = false;
                    cx.notify();
                }))
                .children(starts)
        });
        let choosing = self.choosing;
        div()
            .relative()
            .child(
                // A click would come after the popup has closed itself, and open it again.
                ui::button("start", "Start from", colors.hover, colors.ink).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |editor, _, _, cx| {
                        editor.choosing = !choosing;
                        cx.stop_propagation();
                        cx.notify();
                    }),
                ),
            )
            .children(starts.map(deferred))
    }

    pub fn name_field(&self, colors: Colors) -> impl IntoElement + use<> {
        div()
            .w(px(220.))
            .px(px(8.))
            .rounded(px(round::CONTROL))
            .hover(|style| style.bg(colors.hover))
            .text_size(px(20.))
            .line_height(px(28.))
            .font_weight(FontWeight::SEMIBOLD)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.name.clone())
    }

    pub fn tools(&self, colors: Colors, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let step = |id, text, any: bool, go: fn(&mut Self, &mut Context<Self>)| {
            ui::button(id, text, colors.hover, colors.ink)
                .when(!any, |button| button.opacity(0.45))
                .when(any, |button| {
                    button.on_click(cx.listener(move |editor, _, _, cx| go(editor, cx)))
                })
                .into_any_element()
        };
        let use_it = match self.is_used(cx) {
            true => ui::button("use", "On your desktop", colors.hover, colors.quiet),
            false => ui::button("use", "Use on desktop", colors.main, colors.on_main)
                .on_click(cx.listener(|editor, _, _, cx| editor.use_it(cx))),
        };
        let steps = [
            step("undo", "Undo", !self.past.is_empty(), Self::undo),
            step("redo", "Redo", !self.next.is_empty(), Self::redo),
            step("export", "Export", true, Self::export),
        ];
        let mut tools = vec![self.starts(colors, cx).into_any_element()];
        tools.extend(steps);
        tools.push(use_it.into_any_element());
        tools
    }

    /// What went wrong, or where the style is.
    fn note(&self, colors: Colors) -> impl IntoElement + use<> {
        let (text, ink) = match (&self.problem, &self.said) {
            (Some(problem), _) => (problem.clone(), colors.danger),
            (None, Some(said)) => (said.clone(), colors.quiet),
            (None, None) => {
                let place = super::short(&self.folder);
                (format!("Changes are saved in {place}").into(), colors.quiet)
            }
        };
        div()
            .flex_none()
            .px(px(24.))
            .pt(px(8.))
            .pb(px(12.))
            .truncate()
            .text_size(px(13.))
            .text_color(ink)
            .child(text)
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Colors::of(window);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap(px(round::INSET))
                    .px(px(round::INSET))
                    .child(self.stage(window, cx))
                    .child(self.panel(colors, cx)),
            )
            .child(self.note(colors))
    }
}
