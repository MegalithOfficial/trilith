mod develop;
mod discover;
mod editor;
mod frame;
mod icons;
mod info;
mod inspector;
mod installed;
mod map;
mod mirrors;
mod motion;
mod nav;
mod options;
mod previews;
mod remote;
mod settings;
mod unwanted;

use crate::packages::update::Version;
use crate::{
    arrange,
    config::{self, Config, Slot, Value},
    desk::{
        self, Desk,
        looks::{self, Look, Preview},
    },
    packages::{
        self,
        bundle::{self, Kind, Origin},
    },
    startup,
    tile::{Mark, style::Style},
    ui::{self, Colors, input::TextInput, round},
};
use anyhow::Context as _;
use develop::Develop;
pub use develop::{BENCH, answer_bench};
use discover::Discover;
use editor::Editor;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, KeyDownEvent, MouseButton, ObjectFit,
    Pixels, Point, RenderImage, ScrollHandle, SharedString, Subscription, Task, TitlebarOptions,
    Window, WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowOptions, div, img,
    point, prelude::*, px, size,
};
use icons::Icons;
use image::imageops::FilterType;
use info::Info;
use installed::Item;
use map::Map;
use mirrors::Mirrors;
use motion::Motions;
use options::Options;
use previews::Previews;
use remote::Remote;
use settings::{Field, Typing};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    path::Path,
    rc::Rc,
    sync::Arc,
    time::Duration,
};
use trilith_runtime::{Manifest, Setting};
use unwanted::Unwanted;

const PICTURE: u32 = 2400;
/// The width of the wallpaper while it is blurred, which is a lot faster than
/// with the full one, and afterwards.
const CALM: (u32, u32) = (160, 1024);
const MOST_STEPS: usize = 60;
const TOAST: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Desktop,
    Installed,
    Discover,
    Styles,
    Settings,
}

/// A style that widgets can wear.
struct Dress {
    id: String,
    name: String,
    style: Style,
    is_own: bool,
}

struct Toast {
    text: SharedString,
    undo: bool,
    shows: bool,
    _ends: Task<()>,
}

pub struct Shell {
    colors: Colors,
    tab: Tab,
    items: Vec<Item>,
    dresses: Vec<Dress>,
    map: Map,
    mirrors: Mirrors,
    motion: Motions,
    /// The widget on the desktop whose settings are open.
    chosen: Option<String>,
    large: bool,
    /// The pages on top of the tab, the last one is shown.
    info: Vec<Info>,
    /// Shrinks back to where it came from.
    leaving: Option<Info>,
    scroll: ScrollHandle,
    info_scroll: ScrollHandle,
    /// Of the words below the picture, to know how far to scroll.
    info_height: Rc<Cell<f32>>,
    /// Where the pages begin in the window.
    corner: Point<Pixels>,
    /// Where the pictures of the widgets are in the window.
    covers: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    past: Vec<Config>,
    toast: Option<Toast>,
    discover: Discover,
    develop: Develop,
    editor: Option<Entity<Editor>>,
    icons: Option<Icons>,
    options: Options,
    filter: Entity<TextInput>,
    previews: Previews,
    picture: Option<Arc<RenderImage>>,
    calm: Option<Arc<RenderImage>>,
    fields: Vec<Field>,
    typing: Option<Typing>,
    flipped: Option<String>,
    remotes: HashMap<String, Remote>,
    unwanted: Option<Unwanted>,
    newer: Option<Version>,
    focus: FocusHandle,
    painting: Task<()>,
    _following: [Subscription; 3],
}

/// Opens the settings of a widget if one is given.
pub fn open(instance: Option<&str>, cx: &mut App) {
    let instance = instance.map(str::to_owned);
    if let Some(window) = cx.global::<Desk>().app {
        let shown = window.update(cx, |shell, window, cx| {
            if let Some(instance) = instance.clone() {
                shell.show(instance, cx);
            }
            window.activate_window();
        });
        if shown.is_ok() {
            return;
        }
    }
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("Trilith".into()),
            ..Default::default()
        }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(1312.), px(904.)),
            cx,
        ))),
        window_min_size: Some(size(px(960.), px(640.))),
        window_background: WindowBackgroundAppearance::Transparent,
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("dev.megalith.Trilith".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        cx.new(|cx| Shell::new(instance, window, cx))
    });
    cx.spawn(async move |cx| match opened.await {
        Ok(window) => cx.update(|cx| cx.global_mut::<Desk>().app = Some(window)),
        Err(error) => eprintln!("trilith: couldn't open the window: {error:#}"),
    })
    .detach();
}

fn read(path: &Path) -> anyhow::Result<image::DynamicImage> {
    image::ImageReader::open(path)?
        .with_guessed_format()?
        .decode()
        .with_context(|| format!("couldn't read {}", path.display()))
}

pub fn picture(path: &Path) -> anyhow::Result<RenderImage> {
    Ok(for_screen(read(path)?))
}

fn for_screen(picture: image::DynamicImage) -> RenderImage {
    let mut picture = if picture.width() > PICTURE {
        picture.thumbnail(PICTURE, u32::MAX).to_rgba8()
    } else {
        picture.to_rgba8()
    };
    // GPUI expects BGRA.
    for pixel in picture.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    RenderImage::new(vec![image::Frame::new(picture)])
}

/// Shows on the desktop which widgets are meant.
fn mark(chosen: Option<&str>, pointed: Option<&str>, cx: &mut App) {
    let open = cx.global::<Desk>().open.iter();
    let marks: Vec<_> = open
        .map(|(name, open)| {
            let name = Some(name.as_str());
            let mark = if name == pointed {
                Some(Mark::Pointed)
            } else {
                (name == chosen).then_some(Mark::Chosen)
            };
            (open.tile.clone(), mark)
        })
        .collect();
    for (tile, mark) in marks {
        tile.update(cx, |tile, cx| tile.mark(mark, cx));
    }
}

impl Shell {
    fn new(instance: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| {
            let mut input = TextInput::new(cx);
            input.placeholder = "Search".into();
            input.stays = true;
            input
        });
        let following = [
            cx.observe(&filter, |_, _, cx| cx.notify()),
            cx.observe_global::<Desk>(Self::follow),
            cx.observe_window_activation(window, |shell, window, cx| {
                if window.is_window_active() {
                    shell.reload(cx);
                }
                cx.notify();
            }),
        ];
        cx.on_release(|_, cx| mark(None, None, cx)).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut shell = Self {
            colors: Colors::of(window),
            tab: Tab::Desktop,
            items: Vec::new(),
            dresses: Vec::new(),
            map: Map::default(),
            mirrors: Mirrors::default(),
            motion: Motions::default(),
            chosen: None,
            large: false,
            info: Vec::new(),
            leaving: None,
            scroll: ScrollHandle::new(),
            info_scroll: ScrollHandle::new(),
            info_height: Rc::default(),
            corner: Point::default(),
            covers: Rc::default(),
            past: Vec::new(),
            toast: None,
            discover: Discover::default(),
            develop: Develop::default(),
            editor: None,
            icons: None,
            options: Options::default(),
            filter,
            previews: Previews::default(),
            picture: None,
            calm: None,
            fields: Vec::new(),
            typing: None,
            flipped: None,
            remotes: HashMap::new(),
            unwanted: None,
            newer: None,
            focus,
            painting: Task::ready(()),
            _following: following,
        };
        shell.reload(cx);
        shell.paint(cx);
        if cx.global::<Desk>().config.updates {
            shell.look_for_version(false, cx);
        }
        if instance.is_some() {
            shell.choose(instance, cx);
        }
        shell
    }

    fn paint(&mut self, cx: &mut Context<Self>) {
        let read = || {
            let (path, _) = desk::background::current()?;
            let picture = read(&path)
                .inspect_err(|error| eprintln!("trilith: {error:#}"))
                .ok()?;
            let calm = picture
                .thumbnail(CALM.0, CALM.0)
                .blur(CALM.0 as f32 / 14.)
                .resize(CALM.1, CALM.1, FilterType::Triangle);
            Some((for_screen(picture), for_screen(calm)))
        };
        self.painting = Self::in_background(cx, read, |shell, pictures, _| {
            if let Some((picture, calm)) = pictures {
                shell.picture = Some(Arc::new(picture));
                shell.calm = Some(Arc::new(calm));
            }
        });
    }

    fn in_background<T: Send + 'static>(
        cx: &mut Context<Self>,
        work: impl FnOnce() -> T + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) -> Task<()> {
        let working = cx.background_executor().spawn(async move { work() });
        cx.spawn(async move |this, cx| {
            let result = working.await;
            let _ = this.update(cx, |shell, cx| {
                then(shell, result, cx);
                cx.notify();
            });
        })
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.options.at_login = startup::at_login();
        self.items = installed::items(cx);
        let own = packages::own_styles();
        let styles = packages::styles().into_iter().filter_map(|entry| {
            Some(Dress {
                style: Style::load(&entry.id, cx).ok()?,
                is_own: own.iter().any(|own| own.id == entry.id),
                id: entry.id,
                name: entry.name,
            })
        });
        self.dresses = styles.collect();
        self.develop.look_again();
        self.follow(cx);
    }

    /// The desktop may have changed.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let desk = cx.global::<Desk>();
        if self.chosen.as_ref().is_some_and(|name| {
            let slot = desk.slot(name);
            slot.is_none_or(|slot| desk.screen_of(slot).is_none())
        }) {
            self.choose(None, cx);
        }
        cx.notify();
    }

    fn matches(&self, texts: &[&str], cx: &App) -> bool {
        let wanted = self.filter.read(cx).text().to_lowercase();
        let texts = texts.join("\n").to_lowercase();
        wanted.split_whitespace().all(|word| texts.contains(word))
    }

    fn choose(&mut self, instance: Option<String>, cx: &mut Context<Self>) {
        self.settle(cx);
        self.chosen = instance;
        self.flipped = None;
        match self.chosen {
            Some(_) => self.fields = self.make_fields(cx),
            None => self.large = false,
        }
        cx.notify();
    }

    fn go(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.close_pages(cx);
        self.choose(None, cx);
        if self.tab != tab {
            self.tab = tab;
            self.filter.update(cx, |input, cx| input.set_text("", cx));
            self.scroll.set_offset(Default::default());
            self.turn_page();
        }
        match tab {
            Tab::Discover => self.search(false, cx),
            Tab::Settings => self.look_at_github(cx),
            _ => {}
        }
        cx.notify();
    }

    /// Leaves everything that is open on top of a tab.
    fn close_pages(&mut self, cx: &mut Context<Self>) {
        if !self.info.is_empty() || self.icons.is_some() || self.develop.is_open() {
            self.turn_page();
        }
        self.info.clear();
        self.leaving = None;
        self.icons = None;
        self.unwanted = None;
        self.close_editor(cx);
    }

    /// The new page fades in, and the message of the old one goes.
    fn turn_page(&mut self) {
        self.motion.set("page", [0.; 4]);
        if let Some(toast) = &mut self.toast {
            toast.shows = false;
        }
    }

    fn say(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.toast_up(text.into(), false, cx);
    }

    fn toast_up(&mut self, text: SharedString, undo: bool, cx: &mut Context<Self>) {
        let ends = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TOAST).await;
            let _ = this.update(cx, |shell, cx| {
                if let Some(toast) = &mut shell.toast {
                    toast.shows = false;
                }
                cx.notify();
            });
        });
        self.motion.forget("toast");
        self.toast = Some(Toast {
            text,
            undo,
            shows: true,
            _ends: ends,
        });
        cx.notify();
    }

    fn may_edit(&mut self, cx: &mut Context<Self>) -> bool {
        let free = cx.global::<Desk>().arranging.is_none();
        if !free {
            self.say("Finish editing on the desktop first", cx);
        }
        free
    }

    /// Changes the settings at once. They can be undone.
    fn edit(
        &mut self,
        toast: Option<String>,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Config),
    ) {
        if !self.may_edit(cx) {
            return;
        }
        let before = cx.global::<Desk>().config.clone();
        desk::edit(cx, change);
        if cx.global::<Desk>().config != before {
            self.past.push(before);
            let extra = self.past.len().saturating_sub(MOST_STEPS);
            self.past.drain(..extra);
            if let Some(toast) = toast {
                self.toast_up(toast.into(), true, cx);
            }
        }
        cx.notify();
    }

    fn edit_slot(
        &mut self,
        instance: &str,
        toast: Option<String>,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Slot),
    ) {
        self.edit(toast, cx, |config| {
            let mut slots = config.widgets.iter_mut();
            if let Some(slot) = slots.find(|slot| slot.instance == instance) {
                change(slot);
            }
        });
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        self.typing = None;
        if self.past.is_empty() || !self.may_edit(cx) {
            return;
        }
        if let Some(before) = self.past.pop() {
            desk::edit(cx, |config| *config = before);
            if let Some(toast) = &mut self.toast {
                toast.shows = false;
            }
            self.reload(cx);
        }
    }

    fn wear_everywhere(&mut self, style: String, cx: &mut Context<Self>) {
        let name = self.dress_name(&style);
        let toast = format!("Every widget wears {name} now");
        self.edit(Some(toast), cx, |config| {
            for slot in &mut config.widgets {
                slot.style = None;
            }
            config.style = style;
        });
        self.reload(cx);
    }

    fn placed(&self, id: &str, cx: &App) -> Option<String> {
        let mut slots = cx.global::<Desk>().config.widgets.iter();
        let slot = slots.find(|slot| slot.id == id)?;
        Some(slot.instance.clone())
    }

    fn show(&mut self, instance: String, cx: &mut Context<Self>) {
        self.go(Tab::Desktop, cx);
        self.choose(Some(instance), cx);
    }

    fn dress_name(&self, id: &str) -> String {
        let dress = self.dresses.iter().find(|dress| dress.id == id);
        dress.map_or(id.into(), |dress| dress.name.clone())
    }

    fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.manifest.id == id)
    }

    fn move_to(&mut self, instance: &str, screen: &str, cx: &mut Context<Self>) {
        match desk::moved_to(instance, screen, cx) {
            Some(moved) => self.edit_slot(instance, None, cx, |slot| *slot = moved),
            None => self.say(format!("{screen} has no room for it"), cx),
        }
    }

    fn remove(&mut self, instance: &str, cx: &mut Context<Self>) {
        let desk = cx.global::<Desk>();
        let name = desk.slot(instance).map(|slot| self.name_of(&slot.id));
        let name = name.unwrap_or_else(|| "The widget".into());
        self.choose(None, cx);
        self.edit(Some(format!("{name} is off your desktop")), cx, |config| {
            config.widgets.retain(|slot| slot.instance != instance);
        });
    }

    /// Puts it at the first free place and shows it there.
    fn add(&mut self, slot: Slot, cx: &mut Context<Self>) {
        let Some(slot) = desk::placed_near(slot, cx.global::<Desk>()) else {
            return self.say("There is no room left on the desktop", cx);
        };
        let name = self.name_of(&slot.id);
        let instance = slot.instance.clone();
        self.go(Tab::Desktop, cx);
        self.edit(Some(format!("{name} is on your desktop")), cx, |config| {
            config.widgets.push(slot);
        });
        if cx.global::<Desk>().slot(&instance).is_some() {
            self.choose(Some(instance), cx);
        }
    }

    fn uninstall(&mut self, id: &str, cx: &mut Context<Self>) {
        if !self.may_edit(cx) {
            return;
        }
        let name = self.name_of(id);
        if let Err(error) = packages::uninstall(id) {
            return self.say(format!("It couldn't be uninstalled: {error:#}"), cx);
        }
        let mut widgets = cx.global::<Desk>().config.widgets.iter();
        if widgets.any(|slot| slot.id == id) {
            desk::edit(cx, |config| config.widgets.retain(|slot| slot.id != id));
        }
        // Undoing older steps could bring back what isn't there any more.
        self.past.clear();
        self.info.retain(|info| !info.is_widget(id));
        self.leaving = None;
        self.turn_page();
        self.reload(cx);
        self.say(format!("{name} is uninstalled"), cx);
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.control && key.key == "f" {
            if matches!(self.tab, Tab::Installed | Tab::Discover) && self.info.is_empty() {
                self.filter.read(cx).focus_handle(cx).focus(window, cx);
            }
            return;
        }
        if key.modifiers.control && key.key == "w" {
            window.remove_window();
            return;
        }
        if !self.focus.is_focused(window) {
            return;
        }
        if key.modifiers.control && key.key == "z" {
            match &self.editor {
                Some(editor) => editor.update(cx, |editor, cx| match key.modifiers.shift {
                    true => editor.redo(cx),
                    false => editor.undo(cx),
                }),
                None => self.undo(cx),
            }
            return;
        }
        match key.key.as_str() {
            "escape" => self.escape(cx),
            "left" if self.chosen.is_some() => self.step(-1, cx),
            "right" if self.chosen.is_some() => self.step(1, cx),
            _ => {}
        }
    }

    fn escape(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        if self.close_question() {
            return;
        }
        if !self.info.is_empty() {
            self.close_info(cx);
        } else if self.large {
            self.large = false;
        } else if self.chosen.is_some() {
            self.choose(None, cx);
        } else if self.icons.is_some() || self.editor.is_some() || self.develop.is_open() {
            self.back(cx);
        }
    }

    /// From a tool to the styles, or from the icons to the project.
    fn back(&mut self, cx: &mut Context<Self>) {
        if self.icons.take().is_none() {
            self.close_editor(cx);
        }
        self.turn_page();
        cx.notify();
    }
}

fn short(path: &Path) -> String {
    let home = std::env::var_os("HOME").unwrap_or_default();
    match path.strip_prefix(&home) {
        Ok(path) => format!("~/{}", path.display()),
        Err(_) => path.display().to_string(),
    }
}

fn reason(error: &anyhow::Error) -> SharedString {
    let text = format!("{error:#}");
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect::<String>().into()
}

/// Cut to that size. GPUI keeps the shape of a picture unless it is told another.
fn filling(picture: Arc<RenderImage>, (width, height): (f32, f32), radius: f32) -> gpui::Img {
    img(picture)
        .w(px(width))
        .h(px(height))
        .aspect_ratio(width / height)
        .rounded(px(radius))
        .object_fit(ObjectFit::Cover)
}

/// Lies on top of a picture, so clicks don't reach the widgets in it.
fn shield(id: impl Into<gpui::ElementId>) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .absolute()
        .inset_0()
        .block_mouse_except_scroll()
        .cursor_pointer()
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.colors = Colors::of(window);
        let colors = self.colors;
        let config = &cx.global::<Desk>().config;
        self.motion.fades = config.motion != config::Motion::Off;
        self.motion.travels = config.motion == config::Motion::Full;
        self.fill_fields(window, cx);
        if self.tab == Tab::Desktop && window.is_window_active() {
            mark(self.chosen.as_deref(), self.map.pointed(), cx);
        } else {
            mark(None, None, cx);
        }
        let (wide, tall) = frame::room(window);
        let radius = frame::radius(window);
        let room = (wide - nav::SIDE, tall - nav::HEADER);
        self.corner = frame::corner(window) + point(px(nav::SIDE), px(nav::HEADER));

        self.previews.begin();
        self.mirrors.begin();
        self.covers.borrow_mut().clear();
        let shown = self.info.last().cloned();
        let view = match shown.is_none() || self.motion.now("under") > 0.01 {
            true => Some(match self.tab {
                Tab::Desktop => self.desktop(room, window, cx),
                Tab::Installed => self.installed(room, cx),
                Tab::Discover => self.storefront(room, cx),
                Tab::Styles => self.styles(room, window, cx),
                Tab::Settings => self.options(cx),
            }),
            false => None,
        };
        let page = self.motion.fade("page", 1.);
        let (title, tools, body) = match (view, shown) {
            (view, Some(info)) => {
                let share = self.motion.fade("under", 0.);
                let old = view.map(|view| {
                    div()
                        .absolute()
                        .inset_0()
                        .opacity(share)
                        .child(view.body)
                        .into_any_element()
                });
                let title = self.info_title(cx);
                let new = self.info_page(&info, room, false, cx);
                let body = div().size_full().children(old).child(new);
                (title, Vec::new(), body)
            }
            (Some(view), None) => {
                let share = self.motion.fade("under", 1.);
                let body = div()
                    .size_full()
                    .child(div().absolute().inset_0().opacity(share).child(view.body))
                    .children(self.farewell(room, cx));
                (view.title, view.tools, body)
            }
            (None, None) => unreachable!("a tab always has a page"),
        };
        if self.previews.end(cx) {
            window.request_animation_frame();
        }
        self.mirrors.end(self.tab == Tab::Desktop);
        let toast = self.toast(cx);
        let question = self.question(radius, cx);
        let content = div()
            .size_full()
            .flex()
            .font_family(ui::FONT)
            .text_size(px(14.))
            .line_height(px(20.))
            .text_color(colors.ink)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|shell, _, window, cx| shell.focus.focus(window, cx)),
            )
            .child(self.sidebar(tall, radius, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(self.header(title, tools))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .overflow_hidden()
                            .opacity(page)
                            .child(body),
                    )
                    .children(toast),
            )
            .children(question);
        if self.motion.take_moving() || self.mirrors.moves() {
            window.request_animation_frame();
        }
        frame::frame(content, colors, window)
    }
}
