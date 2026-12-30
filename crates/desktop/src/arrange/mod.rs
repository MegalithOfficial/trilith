mod drag;
pub mod hidden;
mod row;
mod widgets;

use crate::{
    app,
    arrange::hidden::Hidden,
    config::{self, Config, Slot},
    desk::layout::{self, Area, Spot},
    desk::looks,
    desk::{
        self, Desk, Open, background,
        screens::{self, Screen},
        x11::{self, Role},
    },
    packages,
    tile::Tile,
    ui::{self, Colors, icon, round},
};
use gpui::{
    AnyElement, AnyWindowHandle, App, Bounds, Context, CursorStyle, DispatchPhase, Entity,
    FocusHandle, Global, KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, ObjectFit,
    Pixels, Point, RenderImage, SharedString, WeakEntity, Window, WindowBackgroundAppearance,
    WindowBounds, WindowHandle, WindowKind, WindowOptions, canvas, div, img, layer_shell::*, point,
    prelude::*, px, rgb, size,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};
use trilith_runtime::manifest::Size;

const PREVIEW: (f32, f32) = (240., 112.);
const BETWEEN: f32 = 28.;
const HANDOVER: Duration = Duration::from_millis(400);
const HEADER: f32 = 44.;
const PADDING: f32 = 24.;
const ARROW: f32 = 44.;

pub struct Arranging {
    pub before: Config,
    pub history: Vec<Config>,
    pub aside: HashMap<String, (Slot, Open)>,
}

#[derive(Clone, Copy, PartialEq)]
struct Corner {
    right: bool,
    bottom: bool,
}

const CORNERS: [Corner; 4] = [
    Corner {
        right: false,
        bottom: false,
    },
    Corner {
        right: true,
        bottom: false,
    },
    Corner {
        right: false,
        bottom: true,
    },
    Corner {
        right: true,
        bottom: true,
    },
];

enum Hold {
    Move {
        grip: (f32, f32),
        /// The name of a screen and where on it.
        spot: Option<(String, Spot)>,
    },
    Resize {
        corner: Corner,
        fixed: (f32, f32),
        grip: (f32, f32),
    },
}

struct Drag {
    instance: String,
    hold: Hold,
    before: Config,
}

enum Target {
    Offer(usize),
    Widget(String),
}

struct Pressed {
    target: Target,
    at: (f32, f32),
    grip: (f32, f32),
}

#[derive(Clone, PartialEq)]
enum Shelf {
    Widgets,
    Looks {
        id: String,
        instance: Option<String>,
    },
}

struct Offer {
    slot: Slot,
    name: String,
    about: String,
    size: Size,
    scale: f32,
    tile: Option<Entity<Tile>>,
    broken: bool,
    seen: f32,
}

impl Offer {
    fn width(&self) -> f32 {
        config::width(self.size) * self.scale
    }
}

struct Pane {
    screen: String,
    area: Area,
    window: AnyWindowHandle,
}

struct Current(WeakEntity<Arrange>);

impl Global for Current {}

/// All windows show this same view, each its own part. Places are in the
/// coordinates that the screens share, unless they are cells.
struct Arrange {
    panes: Vec<Pane>,
    /// The corner of the window that is being drawn.
    origin: (f32, f32),
    pointer: (f32, f32),
    /// The screen with the row, and its width.
    dock: String,
    width: f32,
    shelf: Shelf,
    offers: Vec<Offer>,
    first: usize,
    away: f32,
    folded: bool,
    drag: Option<Drag>,
    pressed: Option<Pressed>,
    hovered: Option<String>,
    shown: HashMap<String, [f32; 4]>,
    landing: Option<[f32; 4]>,
    last: Option<Instant>,
    focus: FocusHandle,
    hidden: Option<Hidden>,
    covers: bool,
    cover: Option<Arc<RenderImage>>,
    done: bool,
}

pub fn open(cx: &mut App) {
    open_with(None, cx);
}

pub fn open_with(new: Option<Slot>, cx: &mut App) {
    let desk = cx.global::<Desk>();
    if desk.arranging.is_some() || desk.leaving {
        return;
    }
    desk::close_menu(cx);
    let desk = cx.global_mut::<Desk>();
    desk.arranging = Some(Arranging {
        before: desk.config.clone(),
        history: Vec::new(),
        aside: HashMap::new(),
    });
    desk::rest(cx);
    if let Some(slot) = new {
        desk::add_near(slot, cx);
    }
    let screens = desk_screens(cx);
    let hiding = cx.background_executor().spawn(async {
        let screens = screens::without_panels(screens);
        let hidden = Hidden::new();
        let covers = match x11::get() {
            Some(x11) => !x11.is_composited(),
            None => hidden.is_none(),
        };
        let cover = covers
            .then(|| {
                let (path, _) = background::current()?;
                app::picture(&path).ok().map(Arc::new)
            })
            .flatten();
        (screens, hidden, covers, cover)
    });
    cx.spawn(async move |cx| {
        let (screens, hidden, covers, cover) = hiding.await;
        let view = cx.update(|cx| {
            cx.global_mut::<Desk>().screens = screens;
            let view = cx.new(|cx| Arrange {
                covers,
                cover,
                ..Arrange::new(hidden, cx)
            });
            cx.set_global(Current(view.downgrade()));
            view
        });
        open_panes(&view, cx).await;
        if cx.update(|cx| view.read(cx).panes.is_empty()) {
            cx.update(|cx| view.update(cx, |this, cx| this.leave(cx)));
            return;
        }
        /* Compositors fade new windows in. Closing the old ones right away
        would make the widgets flicker. A timer, I know. It works. */
        cx.background_executor().timer(HANDOVER).await;
        cx.update(close_windows);
    })
    .detach();
}

fn desk_screens(cx: &App) -> Vec<Screen> {
    let now = x11::get().and_then(|x11| x11.screens(cx));
    now.unwrap_or_else(|| cx.global::<Desk>().screens.clone())
}

/// Gives every screen a window, and closes those of screens that are gone.
async fn open_panes(view: &Entity<Arrange>, cx: &mut gpui::AsyncApp) {
    let screens = cx.update(|cx| cx.global::<Desk>().screens.clone());
    let old = cx.update(|cx| {
        let panes = view.update(cx, |this, _| std::mem::take(&mut this.panes));
        let (keep, old): (Vec<_>, Vec<_>) = panes.into_iter().partition(|pane| {
            let same = |screen: &Screen| {
                screen.name == pane.screen && (x11::get().is_none() || screen.free == pane.area)
            };
            screens.iter().any(same) && pane.window.update(cx, |_, _, _| ()).is_ok()
        });
        view.update(cx, |this, _| this.panes = keep);
        old
    });
    for screen in screens {
        let opened = cx.update(|cx| {
            let this = view.read(cx);
            let missing = this.panes.iter().all(|pane| pane.screen != screen.name);
            (missing && !this.done).then(|| open_pane(view.clone(), &screen, cx))
        });
        if let Some(opened) = opened
            && let Err(error) = opened.await
        {
            eprintln!(
                "trilith: {} can't be arranged: {error:#}",
                if screen.name.is_empty() {
                    "the desktop"
                } else {
                    &screen.name
                }
            );
        }
    }
    cx.update(|cx| close_panes(old, cx));
}

fn close_panes(panes: Vec<Pane>, cx: &mut App) {
    for pane in panes {
        let _ = pane
            .window
            .update(cx, |_, window, _| window.remove_window());
    }
}

fn open_pane(
    view: Entity<Arrange>,
    screen: &Screen,
    cx: &mut App,
) -> impl Future<Output = anyhow::Result<WindowHandle<Arrange>>> + use<> {
    let ((left, top), (width, height)) = (screen.origin(), screen.size());
    let free = Bounds::new(point(px(left), px(top)), size(px(width), px(height)));
    let on_x11 = x11::get();
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::Windowed(if on_x11.is_some() {
            free
        } else {
            Bounds::default()
        })),
        app_id: Some("dev.megalith.Trilith".into()),
        window_background: WindowBackgroundAppearance::Transparent,
        kind: if on_x11.is_some() {
            WindowKind::PopUp
        } else {
            WindowKind::LayerShell(LayerShellOptions {
                namespace: "dock".into(),
                layer: if view.read(cx).hidden.is_some() {
                    Layer::Bottom
                } else {
                    Layer::Top
                },
                anchor: Anchor::LEFT | Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM,
                keyboard_interactivity: KeyboardInteractivity::Exclusive,
                ..Default::default()
            })
        },
        inactive_frame_interval: Some(screens::pace(&screen.name, cx)),
        display_id: match on_x11 {
            Some(_) => None,
            None => screens::display(&screen.name, cx),
        },
        ..Default::default()
    };
    let (screen, area) = (screen.name.clone(), screen.free);
    cx.open_window(options, move |window, cx| {
        if let Some(x11) = on_x11 {
            x11.settle(window, Role::Desktop, free);
        }
        view.update(cx, |this, cx| {
            if this.panes.is_empty()
                && let Some(hidden) = &this.hidden
            {
                hidden.begin(window, cx);
            }
            this.panes.push(Pane {
                screen,
                area,
                window: window.window_handle(),
            });
        });
        view.read(cx).focus.clone().focus(window, cx);
        view
    })
}

/// For when screens come, go or change while arranging.
pub fn refresh(cx: &mut App) {
    let current = cx.try_global::<Current>();
    let Some(view) = current.and_then(|current| current.0.upgrade()) else {
        return;
    };
    view.update(cx, |this, cx| {
        if let Some(drag) = this.drag.take() {
            desk::apply(drag.before, cx);
        }
        (this.pressed, this.landing) = (None, None);
        this.shown.clear();
        cx.notify();
    });
    cx.spawn(async move |cx| open_panes(&view, cx).await)
        .detach();
}

fn close_windows(cx: &mut App) {
    let desk = cx.global_mut::<Desk>();
    if desk.arranging.is_none() {
        return;
    }
    let windows: Vec<_> = desk
        .open
        .values_mut()
        .map(|open| open.window.take())
        .collect();
    for window in windows {
        desk::close(window, cx);
    }
}

pub fn new_name(id: &str, desk: &Desk) -> String {
    let mut taken = HashSet::new();
    let arranging = desk.arranging.iter();
    let earlier = arranging.flat_map(|now| now.history.iter().chain([&now.before]));
    for config in earlier.chain([&desk.config]) {
        taken.extend(config.widgets.iter().map(|slot| &slot.instance));
    }
    taken.extend(desk.arranging.iter().flat_map(|now| now.aside.keys()));
    let mut name = id.to_owned();
    let mut number = 1;
    while taken.contains(&name) {
        number += 1;
        name = format!("{id}-{number}");
    }
    name
}

fn at(position: Point<Pixels>) -> (f32, f32) {
    (position.x.into(), position.y.into())
}

/// From a window's coordinates to those the screens share.
fn shared(position: Point<Pixels>, origin: (f32, f32)) -> (f32, f32) {
    let (x, y) = at(position);
    (x + origin.0, y + origin.1)
}

fn frame(area: &Area) -> [f32; 4] {
    [
        area.left,
        area.top,
        area.right - area.left,
        area.bottom - area.top,
    ]
}

/// Returns whether it has yet to arrive.
fn ease(now: &mut f32, target: f32, seconds: f32) -> bool {
    *now += (target - *now) * (1. - (-18. * seconds).exp());
    if (target - *now).abs() < 0.3 {
        *now = target;
    }
    *now != target
}

fn ease_all(now: &mut [f32; 4], target: [f32; 4], seconds: f32) -> bool {
    let mut moving = false;
    for (now, target) in now.iter_mut().zip(target) {
        moving |= ease(now, target, seconds);
    }
    moving
}

impl Arrange {
    fn new(hidden: Option<Hidden>, cx: &mut Context<Self>) -> Self {
        Self {
            panes: Vec::new(),
            origin: (0., 0.),
            pointer: (0., 0.),
            dock: String::new(),
            width: 0.,
            shelf: Shelf::Widgets,
            offers: Self::widgets_on_offer(),
            first: 0,
            away: 300.,
            folded: false,
            drag: None,
            pressed: None,
            hovered: None,
            shown: HashMap::new(),
            landing: None,
            last: None,
            focus: cx.focus_handle(),
            hidden,
            covers: false,
            cover: None,
            done: false,
        }
    }

    fn area(&self, instance: &str, cx: &App) -> Option<Area> {
        let desk = cx.global::<Desk>();
        desk.placed(desk.slot(instance)?)
    }

    fn remember(&self, before: Config, cx: &mut App) {
        let desk = cx.global_mut::<Desk>();
        if desk.config != before
            && let Some(now) = &mut desk.arranging
        {
            now.history.push(before);
        }
    }

    fn remove(&mut self, instance: &str, cx: &mut Context<Self>) {
        let before = cx.global::<Desk>().config.clone();
        let mut config = before.clone();
        config.widgets.retain(|slot| slot.instance != instance);
        desk::apply(config, cx);
        self.hovered = None;
        self.remember(before, cx);
        self.check_selection(cx);
        cx.notify();
    }

    fn undo(&mut self, cx: &mut Context<Self>) {
        let arranging = cx.global_mut::<Desk>().arranging.as_mut();
        if self.drag.is_none()
            && let Some(before) = arranging.and_then(|now| now.history.pop())
        {
            desk::apply(before, cx);
            self.check_selection(cx);
            cx.notify();
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        self.drag = None;
        if let Some(now) = &cx.global::<Desk>().arranging {
            let before = Config::load().unwrap_or_else(|_| now.before.clone());
            desk::apply(before, cx);
        }
        self.leave(cx);
    }

    fn apply(&mut self, cx: &mut Context<Self>) {
        self.let_go(cx);
        if let Err(error) = cx.global::<Desk>().config.save() {
            eprintln!("trilith: couldn't save the settings: {error:#}");
        }
        self.leave(cx);
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.done, true) {
            return;
        }
        if let Some(hidden) = &self.hidden {
            hidden.before_end();
        }
        let desk = cx.global_mut::<Desk>();
        desk.arranging = None;
        desk.leaving = true;
        for slot in desk.config.widgets.clone() {
            desk::open_window(&slot, cx);
        }
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(HANDOVER).await;
            let panes = this.update(cx, |this, cx| {
                if let Some(hidden) = this.hidden.take() {
                    cx.background_executor()
                        .spawn(async move { hidden.end() })
                        .detach();
                }
                std::mem::take(&mut this.panes)
            });
            cx.update(|cx| {
                close_panes(panes.unwrap_or_default(), cx);
                cx.global_mut::<Desk>().leaving = false;
                desk::rest(cx);
            });
        })
        .detach();
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" => match self.drag.take() {
                Some(drag) => {
                    self.landing = None;
                    desk::apply(drag.before, cx);
                    cx.notify();
                }
                None if self.shelf != Shelf::Widgets => self.show(Shelf::Widgets, cx),
                None => self.cancel(cx),
            },
            "enter" => self.apply(cx),
            "z" if key.modifiers.control => self.undo(cx),
            "delete" | "backspace" if self.drag.is_none() => {
                if let Some(instance) = self.hovered.clone().or_else(|| self.selected()) {
                    self.remove(&instance, cx);
                }
            }
            _ => {}
        }
    }
}

impl Render for Arrange {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let pane = self
            .panes
            .iter()
            .find(|pane| pane.window == window.window_handle());
        let name = pane.map(|pane| pane.screen.clone());
        let screens = &mut cx.global_mut::<Desk>().screens;
        let has_dock = screens.iter().any(|screen| screen.name == self.dock);
        if !has_dock && let Some(main) = screens.first() {
            self.dock.clone_from(&main.name);
        }
        let screen = screens
            .iter_mut()
            .find(|screen| Some(&screen.name) == name.as_ref());
        let Some(screen) = screen else {
            return div();
        };
        if screen.fit((size.width.into(), size.height.into())) {
            // Widgets would animate from their places in the wrong size.
            self.shown.clear();
        }
        let area = screen.free;
        self.origin = screen.origin();
        let is_dock = screen.name == self.dock;
        if is_dock {
            self.width = screen.size().0;
            self.load_next(cx);
        }
        let colors = Colors::of(window);
        let frames = self.advance(window, cx);
        let guides = self.guides(colors.accent, cx);
        let landing = self.landing.map(|[left, top, width, height]| {
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width))
                .h(px(height))
                .rounded(px(22.))
                .border_2()
                .border_color(colors.accent)
                .bg(colors.accent.opacity(0.18))
        });
        let widgets: Vec<_> = frames
            .into_iter()
            .filter(|(_, [left, top, width, height], _)| {
                const EDGE: f32 = 20.;
                left + width + EDGE > area.left
                    && left - EDGE < area.right
                    && top + height + EDGE > area.top
                    && top - EDGE < area.bottom
            })
            .filter_map(|frame| self.widget(frame, colors, cx))
            .collect();
        let gone = self.drag.is_some() || self.done;
        let hidden = self.away / 300.;
        let header = if self.shelf == Shelf::Widgets {
            0.
        } else {
            HEADER - 8.
        };
        let row_height = PREVIEW.1 + 2. * PADDING + 50. + header;
        let dock = is_dock.then(|| {
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(16. - hidden * (row_height + 12.)))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .when(gone, |buttons| buttons.opacity(1. - hidden))
                        .child(self.buttons(colors, cx)),
                )
                .child(div().opacity(1. - hidden).child(self.row(colors, cx)))
        });
        let this = cx.weak_entity();
        let origin = self.origin;
        let pointer = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let moved = this.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = moved.update(cx, |this, cx| {
                            this.moved(shared(event.position, origin), cx);
                        });
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        let _ = this.update(cx, |this, cx| this.let_go(cx));
                    }
                });
            },
        );
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .font_family(ui::FONT)
            .text_color(colors.ink)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.pressed.is_none() && this.drag.is_none() {
                        this.show(Shelf::Widgets, cx);
                    }
                }),
            )
            .when(self.covers, |desktop| {
                desktop
                    .bg(rgb(0x1c1e22))
                    .children(self.cover.clone().map(|picture| {
                        img(picture)
                            .absolute()
                            .inset_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                    }))
            })
            .child(pointer.absolute().size_full())
            .child(
                div()
                    .absolute()
                    .left(px(-origin.0))
                    .top(px(-origin.1))
                    .children(landing)
                    .children(widgets)
                    .children(guides),
            )
            .children(dock)
    }
}
