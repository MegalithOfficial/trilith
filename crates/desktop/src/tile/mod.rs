mod draw;
mod glow;
pub mod icons;
mod past;
pub mod sample;
pub mod scene;
pub mod style;

use crate::{
    config,
    desk::menu,
    desk::{self, Desk},
    tile::draw::Draw,
    tile::scene::{Files, Stage},
    tile::style::{Style, Surroundings},
    ui::input::TextInput,
};
use glow::Glow;
use gpui::{
    AnyElement, Context, Corners, Entity, MouseButton, Pixels, Point, Task, Window,
    WindowBackgroundAppearance, div, prelude::*, px,
};
use icons::Icons;
use past::Past;
use std::{borrow::Cow, rc::Rc, sync::Arc, time::Instant};
use trilith_runtime::{
    State, Tree, Widget,
    manifest::Size,
    view::{Part, Role, Tone},
};

/// How a widget stands out on the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Chosen,
    Pointed,
}

/// Seconds.
const TURN: f32 = 0.28;

struct Turn {
    before: Arc<Tree>,
    since: Instant,
}

pub struct Tile {
    /// None in `trilith dev`.
    pub instance: Option<String>,
    pub widget: Arc<Widget>,
    state: State,
    pub size: Size,
    pub style: Style,
    pub around: Surroundings,
    pub scale: f32,
    field: Option<Entity<TextInput>>,
    /// Where somebody pressed, until the widget shows something else.
    pressed: Option<Point<Pixels>>,
    turn: Option<Turn>,
    /// The button that opened the text field.
    opener: Option<Point<Pixels>>,
    pub stage: Entity<Stage>,
    pub icons: Icons,
    glow: Rc<Glow>,
    past: Past,
    _watching: Task<()>,
    mark: Option<Mark>,
    /// Whether nobody can see it.
    rests: bool,
    /// Around it in its own window, for the shadow.
    pub room: f32,
    /// Counts the styles and designs it has had.
    pub dressed: usize,
}

impl Tile {
    pub fn new(
        widget: Widget,
        size: Size,
        style: Style,
        around: Surroundings,
        files: Files,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            instance: None,
            _watching: Self::watch(&widget, cx),
            widget: widget.into(),
            state: State::Loading,
            size,
            style,
            around,
            scale: 1.,
            field: None,
            pressed: None,
            turn: None,
            opener: None,
            stage: cx.new(|_| Stage::new(files)),
            icons: Icons::default(),
            glow: Rc::default(),
            past: Past::default(),
            mark: None,
            rests: false,
            room: 0.,
            dressed: 0,
        }
    }

    /// Shows the same running widget somewhere else, once it is watched.
    pub fn twin(of: &Entity<Self>, stays: bool, cx: &mut Context<Self>) -> Self {
        let files = of.read(cx).stage.read(cx).files();
        let stage = cx.new(|_| {
            let mut stage = Stage::new(Files::default());
            stage.use_files(files);
            stage.rests = stays;
            stage
        });
        let widget = of.read(cx).widget.clone();
        let _watching = match stays {
            true => Task::ready(()),
            false => Self::watch(&widget, cx),
        };
        let of = of.read(cx);
        Self {
            instance: None,
            widget,
            state: of.state.clone(),
            size: of.size,
            style: of.style.clone(),
            around: of.around,
            scale: of.scale,
            field: None,
            pressed: None,
            turn: None,
            opener: None,
            stage,
            icons: of.icons.clone(),
            glow: Rc::default(),
            past: Past::default(),
            _watching,
            mark: None,
            rests: stays,
            room: 0.,
            dressed: of.dressed,
        }
    }

    /// Looks like the other one again after that has changed.
    pub fn follow(&mut self, other: &Entity<Self>, cx: &mut Context<Self>) {
        let other = other.read(cx);
        (self.size, self.around, self.dressed) = (other.size, other.around, other.dressed);
        self.style = other.style.clone();
        let stage = other.stage.clone();
        let files = stage.read(cx).files();
        self.stage.update(cx, |stage, _| stage.use_files(files));
        cx.notify();
    }

    pub fn radius(&self) -> f32 {
        let radius = match &self.state {
            State::Drawn(scene) => scene.blur.unwrap_or(24.),
            _ => self.style.tile.radius,
        };
        radius * self.scale
    }

    pub fn set_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        if self.scale != scale {
            self.scale = scale;
            cx.notify();
        }
    }

    pub fn mark(&mut self, mark: Option<Mark>, cx: &mut Context<Self>) {
        if self.mark != mark {
            self.mark = mark;
            cx.notify();
        }
    }

    pub fn rest(&mut self, rests: bool, cx: &mut Context<Self>) {
        if self.rests != rests {
            self.rests = rests;
            self.stage.update(cx, |stage, _| stage.rests = rests);
            if !rests {
                cx.notify();
            }
        }
    }

    pub fn is_ready(&self) -> bool {
        self.state != State::Loading
    }

    pub fn problem(&self) -> Option<&str> {
        match &self.state {
            State::Stopped(reason) => Some(reason),
            _ => None,
        }
    }

    fn watch(widget: &Widget, cx: &mut Context<Self>) -> Task<()> {
        let mut state = widget.state();
        cx.spawn(async move |this, cx| {
            loop {
                let now = state.borrow_and_update().clone();
                let update = this.update(cx, |this: &mut Tile, cx| {
                    if this.state != now && now != State::Loading {
                        this.turn_to(&now);
                        this.state = now;
                        if !this.rests {
                            cx.notify();
                        }
                    }
                });
                if update.is_err() || state.changed().await.is_err() {
                    return;
                }
            }
        })
    }

    /// Only after a press: what changes by itself does so without a transition.
    fn turn_to(&mut self, now: &State) {
        let (State::Showing(before), State::Showing(now)) = (&self.state, now) else {
            return;
        };
        let Some(pressed) = self.pressed.take() else {
            return;
        };
        if !has_field(before) && has_field(now) {
            self.opener = Some(pressed);
        }
        self.turn = Some(Turn {
            before: before.clone(),
            since: Instant::now(),
        });
    }

    pub fn replace(&mut self, widget: Widget, cx: &mut Context<Self>) {
        self._watching = Self::watch(&widget, cx);
        self.widget = widget.into();
    }

    /// Kept across redraws, or typing would lose focus. One that appears after a
    /// press, like a search, is ready to type in.
    fn field(
        &mut self,
        tree: &trilith_runtime::Tree,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<TextInput>> {
        let wanted = tree.root.walk().find_map(|node| match &node.part {
            Part::Field(field) => Some(field.clone()),
            _ => None,
        });
        let Some(wanted) = wanted else {
            self.field = None;
            return None;
        };
        let field = match &self.field {
            Some(field) => field.clone(),
            None => {
                let field = cx.new(TextInput::new);
                if self.turn.is_some() {
                    gpui::Focusable::focus_handle(&field, cx).focus(window, cx);
                }
                self.field.insert(field).clone()
            }
        };
        let this = cx.weak_entity();
        field.update(cx, |field, _| {
            field.placeholder = wanted.placeholder.into();
            let send = Rc::new(move |text, cx: &mut gpui::App| {
                let _ = this.update(cx, |this, _| {
                    if !wanted.live {
                        this.pressed = this.opener.or(Some(Point::default()));
                    }
                    this.widget.act(wanted.submit, Some(text));
                });
            });
            match wanted.live {
                true => field.on_change = Some(send),
                false => field.on_submit = Some(send),
            }
        });
        Some(field)
    }
}

impl Render for Tile {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let alone = self.instance.clone().filter(|_| {
            let root = window.root::<Tile>().flatten();
            root.is_some_and(|root| root == cx.entity())
        });
        let content = self.content(alone.is_some(), window, cx);
        let Some(instance) = alone else {
            return content;
        };
        let tile = div()
            .relative()
            .size_full()
            .on_mouse_down(MouseButton::Left, |_, _, cx| desk::close_menu(cx))
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                menu::open(&instance, event.position, window, cx);
            })
            .child(content)
            .children(self.mark.map(|mark| self.ring(mark, window)));
        div()
            .size_full()
            .p(px(self.room))
            .child(tile)
            .into_any_element()
    }
}

impl Tile {
    /// Drawn on the inside, because the window ends where the tile does.
    fn ring(&self, mark: Mark, window: &Window) -> gpui::Div {
        let accent = crate::ui::Colors::of(window).accent;
        let radius = self.radius();
        let line = |inset: f32, width: f32| {
            div()
                .absolute()
                .inset(px(inset))
                .rounded(px((radius - inset).max(0.)))
                .border(px(width))
        };
        line(0., 4.)
            .border_color(accent)
            .when(mark == Mark::Pointed, |ring| ring.bg(accent.opacity(0.3)))
            .child(line(0., 1.5).border_color(gpui::white()))
    }

    fn content(&mut self, alone: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let tree = match self.state.clone() {
            State::Loading => return div().into_any_element(),
            State::Showing(tree) => tree,
            State::Drawn(scene) => {
                let this = cx.weak_entity();
                let stage = self.stage.clone();
                if alone {
                    window.set_background_appearance(match scene.blur {
                        Some(_) => WindowBackgroundAppearance::Blurred,
                        None => WindowBackgroundAppearance::Transparent,
                    });
                    window.set_client_corner_radii(Corners::all(px(
                        scene.blur.unwrap_or(0.) * self.scale
                    )));
                }
                let tell: scene::Tell = Rc::new(move |message, text, cx| {
                    let _ = this.update(cx, |this, _| this.widget.tell(message, text));
                });
                let runtime = cx.global::<Desk>().runtime.clone();
                let picture = |id| runtime.pictures().get(id);
                let glow = self.glow.clone();
                let tile = Stage::draw(
                    &stage, &scene, self.scale, &tell, &picture, &glow, window, cx,
                );
                if !self.rests {
                    glow.finish(window, cx);
                }
                return tile;
            }
            State::Stopped(reason) => Arc::new(stopped(reason)),
        };
        if alone {
            window.set_background_appearance(if self.style.tile.blur {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Transparent
            });
            window.set_client_corner_radii(Corners::all(px(self.style.tile.radius * self.scale)));
        }
        let field = self.field(&tree, window, cx);
        let share = self.turn.as_ref().map(|turn| {
            let share = turn.since.elapsed().as_secs_f32() / TURN;
            if cx.reduce_motion() { 1. } else { share }
        });
        if share.is_some_and(|share| share >= 1.) {
            self.turn = None;
        } else if share.is_some() && !self.rests {
            window.request_animation_frame();
        }
        self.past
            .still
            .set(self.rests || share.is_some() || cx.reduce_motion());
        let style = match self.scale {
            1. => Cow::Borrowed(&self.style),
            scale => Cow::Owned(self.style.scaled(scale)),
        };
        let this = cx.weak_entity();
        let desk = cx.global::<Desk>();
        let mut draw = Draw {
            style: &style,
            around: self.around,
            scale: self.scale,
            width: config::width(self.size) * self.scale,
            height: config::height(self.size) * self.scale,
            press: Rc::new(move |message, window, cx| {
                let at = window.mouse_position();
                let _ = this.update(cx, |this, _| {
                    this.pressed = Some(at);
                    this.widget.act(message, None);
                });
            }),
            picture: &|id| desk.runtime.pictures().get(id),
            icons: &self.icons,
            glow: &self.glow,
            past: &self.past,
            field: field.map(|field| field.into_any_element()),
            next: 0,
            grows: false,
            hovered: window.is_window_hovered(),
            room: gpui::Size::default(),
            turn: self
                .turn
                .as_ref()
                .zip(share)
                .map(|(turn, share)| draw::Turn {
                    before: &turn.before.root,
                    share,
                    from: self.opener,
                }),
            passing: None,
        };
        let tile = draw.tile(&tree, window);
        if !self.rests {
            self.glow.finish(window, cx);
        }
        tile.into_any_element()
    }
}

fn has_field(tree: &Tree) -> bool {
    tree.root
        .walk()
        .any(|node| matches!(node.part, Part::Field(_)))
}

fn stopped(reason: String) -> trilith_runtime::Tree {
    use trilith_runtime::{
        Node, Tree,
        view::{self, Align},
    };
    let text = |content: String, role| Node {
        part: Part::Text(view::Text {
            content,
            role,
            tone: Tone::Plain,
            align: Align::Start,
        }),
        children: Vec::new(),
        grow: false,
        press: None,
    };
    Tree {
        tile: view::Tile {
            level: None,
            tone: Tone::Plain,
            sky: None,
            press: None,
        },
        root: Node {
            part: Part::Column(view::Group {
                children: Vec::new(),
                align: Align::Start,
                spread: false,
                spacing: view::Spacing::Tight,
            }),
            children: vec![
                text("This widget isn't running".into(), Role::Label),
                text(reason, Role::Body),
            ],
            grow: true,
            press: None,
        },
    }
}
