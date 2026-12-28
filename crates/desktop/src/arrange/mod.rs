//! Arranging the desktop: all other windows hide, widgets can be dragged,
//! resized, added and taken away, and nothing is final before Apply. This is
//! the only place where widgets move.

mod drag;
mod hidden;
mod row;
mod widgets;

use crate::{
    arrange::hidden::Hidden,
    config::{self, Config, Slot},
    desk::layout::{self, Area, Spot},
    desk::looks,
    desk::{self, Desk, Open},
    packages,
    tile::Tile,
    ui::{self, Colors, icon},
};
use gpui::{
    AnyElement, App, Bounds, Context, CursorStyle, DispatchPhase, Entity, FocusHandle,
    KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Window,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, canvas, div,
    layer_shell::*, prelude::*, px, rgb,
};
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};
use trilith_runtime::manifest::Size;

/// The most a widget in the row at the bottom takes up.
const PREVIEW: (f32, f32) = (240., 112.);
const BETWEEN: f32 = 28.;
/// How long widgets are both in their own windows and in ours when one takes
/// over from the other.
const HANDOVER: Duration = Duration::from_millis(400);
/// The line above the looks of a widget.
const HEADER: f32 = 44.;
const PADDING: f32 = 24.;
/// Room for the arrow on either side of the row.
const ARROW: f32 = 44.;

/// What there is to go back to.
pub struct Arranging {
    pub before: Config,
    pub history: Vec<Config>,
    /// Widgets that were taken away, still running in case they come back.
    pub aside: HashMap<String, (Slot, Open)>,
}

/// A corner that is held to resize.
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
    /// Where in the widget the pointer has it, and where it would land.
    Move {
        grip: (f32, f32),
        spot: Option<Spot>,
    },
    Resize {
        corner: Corner,
        /// The corner across, which stays.
        fixed: (f32, f32),
        /// From the corner to the pointer.
        grip: (f32, f32),
    },
}

struct Drag {
    instance: String,
    hold: Hold,
    /// The desktop before it.
    before: Config,
}

enum Target {
    /// A place in the row.
    Offer(usize),
    /// A widget on the desktop.
    Widget(String),
}

/// Something that was pressed but not dragged yet.
struct Pressed {
    target: Target,
    at: (f32, f32),
    grip: (f32, f32),
}

/// What the row has on offer.
#[derive(Clone, PartialEq)]
enum Shelf {
    /// Everything that is installed.
    Widgets,
    /// The designs and styles of one widget, to be added or for the one on the
    /// desktop that is selected.
    Looks {
        id: String,
        instance: Option<String>,
    },
}

/// A widget that can be added, with the look it would have.
struct Offer {
    slot: Slot,
    name: String,
    /// Said below the name.
    about: String,
    size: Size,
    scale: f32,
    /// None until it comes into view.
    tile: Option<Entity<Tile>>,
    /// It couldn't be shown, so there is no use in trying again.
    broken: bool,
    /// From 0 to 1 while it appears.
    seen: f32,
}

impl Offer {
    fn width(&self) -> f32 {
        config::width(self.size) * self.scale
    }
}

struct Arrange {
    screen: (f32, f32),
    shelf: Shelf,
    offers: Vec<Offer>,
    /// The first widget in the row.
    first: usize,
    /// How far the row has slid out of the way, and whether it should.
    away: f32,
    folded: bool,
    drag: Option<Drag>,
    pressed: Option<Pressed>,
    hovered: Option<String>,
    /// Left, top, width and height on the way to where things belong.
    shown: HashMap<String, [f32; 4]>,
    landing: Option<[f32; 4]>,
    last: Option<Instant>,
    focus: FocusHandle,
    hidden: Option<Hidden>,
    done: bool,
}

pub fn open(cx: &mut App) {
    open_with(None, cx);
}

/// Also puts a widget on the desktop, close to where its slot says. It only
/// stays after Apply, like everything else.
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
    if let Some(slot) = new {
        desk::add_near(slot, cx);
    }
    let hiding = cx.background_executor().spawn(async {
        Hidden::new()
            .inspect_err(|error| eprintln!("trilith: other windows stay: {error:#}"))
            .ok()
    });
    cx.spawn(async move |cx| {
        let hidden = hiding.await;
        let opened = cx.update(|cx| {
            let options = WindowOptions {
                titlebar: None,
                // As large as the anchors say.
                window_bounds: Some(WindowBounds::Windowed(Bounds::default())),
                app_id: Some("dev.megalith.Trilith".into()),
                window_background: WindowBackgroundAppearance::Transparent,
                kind: WindowKind::LayerShell(LayerShellOptions {
                    namespace: "dock".into(),
                    // With the others gone the desktop is in front, and what
                    // opens now goes on top of it as usual.
                    layer: if hidden.is_some() {
                        Layer::Bottom
                    } else {
                        Layer::Top
                    },
                    // The same part of the screen that single widgets get.
                    anchor: Anchor::LEFT | Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM,
                    keyboard_interactivity: KeyboardInteractivity::Exclusive,
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |window, cx| {
                let view = cx.new(|cx| Arrange::new(hidden, cx));
                view.read(cx).focus.clone().focus(window, cx);
                view
            })
        });
        let opened = opened.await;
        cx.update(|cx| match opened {
            Ok(window) => {
                let _ = window.update(cx, |_, window, cx| {
                    window
                        .spawn(cx, async move |cx| {
                            // It is on screen a moment after it has drawn, and
                            // compositors like to fade it in. Two of the same
                            // look like one, but none would be a flash.
                            cx.background_executor().timer(HANDOVER).await;
                            let _ = cx.update(|_, cx| close_windows(cx));
                        })
                        .detach();
                });
            }
            Err(error) => {
                eprintln!("trilith: the desktop can't be arranged: {error:#}");
                cx.global_mut::<Desk>().arranging = None;
            }
        });
    })
    .detach();
}

/// Closes the windows widgets have to themselves.
fn close_windows(cx: &mut App) {
    let desk = cx.global_mut::<Desk>();
    // People can be quick to leave.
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

/// The name of a new widget, which nothing had since arranging began.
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

fn frame(area: &Area) -> [f32; 4] {
    [
        area.left,
        area.top,
        area.right - area.left,
        area.bottom - area.top,
    ]
}

/// Moves `now` closer to `target`. Returns whether it has yet to arrive.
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
            screen: (0., 0.),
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
            done: false,
        }
    }

    fn area(&self, instance: &str, cx: &App) -> Option<Area> {
        let desk = cx.global::<Desk>();
        Some(desk.area(desk.slot(instance)?, self.screen))
    }

    /// Remembers `before` if anything is different now.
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

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.drag = None;
        if let Some(now) = &cx.global::<Desk>().arranging {
            // Someone may have changed the file meanwhile.
            let before = Config::load().unwrap_or_else(|_| now.before.clone());
            desk::apply(before, cx);
        }
        self.leave(window, cx);
    }

    fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.let_go(cx);
        if let Err(error) = cx.global::<Desk>().config.save() {
            eprintln!("trilith: couldn't save the settings: {error:#}");
        }
        self.leave(window, cx);
    }

    /// Gives every widget its own window again, then the screen back.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.done, true) {
            return;
        }
        let desk = cx.global_mut::<Desk>();
        desk.arranging = None;
        desk.leaving = true;
        for slot in desk.config.widgets.clone() {
            desk::open_window(&slot, cx);
        }
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            // Until they have drawn something and the row has slid out.
            cx.background_executor().timer(HANDOVER).await;
            let _ = this.update_in(cx, |this, window, cx| {
                if let Some(hidden) = this.hidden.take() {
                    cx.background_executor()
                        .spawn(async move { hidden.end() })
                        .detach();
                }
                window.remove_window();
            });
            // Not through the window, which is gone.
            let app: &mut gpui::AsyncApp = cx;
            app.update(|cx| cx.global_mut::<Desk>().leaving = false);
        })
        .detach();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" => match self.drag.take() {
                Some(drag) => {
                    self.landing = None;
                    desk::apply(drag.before, cx);
                    cx.notify();
                }
                None if self.shelf != Shelf::Widgets => self.show(Shelf::Widgets, cx),
                None => self.cancel(window, cx),
            },
            "enter" => self.apply(window, cx),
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
        let screen = (size.width.into(), size.height.into());
        if self.screen != screen {
            self.screen = screen;
            self.first = 0;
            // The first size isn't the final one. Nothing should fly from where
            // it would have been.
            self.shown.clear();
        }
        self.load_next(cx);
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
            .filter_map(|frame| self.widget(frame, colors, cx))
            .collect();
        // While something is dragged all of it is out of the way. When it is
        // folded the buttons stay, as far from the edge as the row was.
        let gone = self.drag.is_some() || self.done;
        let hidden = self.away / 300.;
        let header = if self.shelf == Shelf::Widgets {
            0.
        } else {
            HEADER - 8.
        };
        // The names below the pictures, and the border.
        let row_height = PREVIEW.1 + 2. * PADDING + 50. + header;
        let dock = div()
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
            .child(div().opacity(1. - hidden).child(self.row(colors, cx)));
        let this = cx.weak_entity();
        let pointer = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let moved = this.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = moved.update(cx, |this, cx| this.moved(at(event.position), cx));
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
            .child(pointer.absolute().size_full())
            .children(landing)
            .children(widgets)
            .children(guides)
            .child(dock)
    }
}
