//! Draws one widget, with its style or as its design wants.

mod draw;
pub mod icons;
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
use gpui::{
    AnyElement, Context, Corners, Entity, MouseButton, Task, Window, WindowBackgroundAppearance,
    div, prelude::*, px,
};
use icons::Icons;
use std::{borrow::Cow, rc::Rc, sync::Arc};
use trilith_runtime::{
    State, Widget,
    manifest::Size,
    view::{Part, Role, Tone},
};

/// One widget on screen.
pub struct Tile {
    /// What it is called on the desktop, where it has a window to itself that it
    /// can blur and round off. None in `trilith dev`.
    pub instance: Option<String>,
    pub widget: Widget,
    state: State,
    pub size: Size,
    pub style: Style,
    pub around: Surroundings,
    /// Below 1 for a smaller picture of it.
    pub scale: f32,
    field: Option<Entity<TextInput>>,
    pub stage: Entity<Stage>,
    /// Those the widget brings along.
    pub icons: Icons,
    speed: f32,
    /// How often its animations were asked for again.
    replays: usize,
    /// Whether a style has something to animate in it.
    moves: bool,
    _watching: Task<()>,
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
            widget,
            state: State::Loading,
            size,
            style,
            around,
            scale: 1.,
            field: None,
            stage: cx.new(|_| Stage::new(files)),
            icons: Icons::default(),
            speed: 1.,
            replays: 0,
            moves: false,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.state != State::Loading
    }

    pub fn replay(&mut self, cx: &mut Context<Self>) {
        self.replays += 1;
        self.stage.update(cx, |stage, _| stage.replay());
        cx.notify();
    }

    /// Below 1 is slow motion.
    pub fn set_speed(&mut self, speed: f32, cx: &mut Context<Self>) {
        if self.speed != speed {
            self.speed = speed;
            self.stage.update(cx, |stage, _| stage.speed = speed);
            cx.notify();
        }
    }

    pub fn moves(&self) -> bool {
        match &self.state {
            State::Drawn(scene) => Stage::moves(scene),
            State::Showing(_) => self.moves,
            _ => false,
        }
    }

    pub fn problem(&self) -> Option<&str> {
        match &self.state {
            State::Stopped(reason) => Some(reason),
            _ => None,
        }
    }

    /// Draws again whenever the widget has something new.
    fn watch(widget: &Widget, cx: &mut Context<Self>) -> Task<()> {
        let mut state = widget.state();
        cx.spawn(async move |this, cx| {
            loop {
                let now = state.borrow_and_update().clone();
                let update = this.update(cx, |this: &mut Tile, cx| {
                    // A widget that starts again keeps its last picture until
                    // it has a new one.
                    if this.state != now && now != State::Loading {
                        this.state = now;
                        cx.notify();
                    }
                });
                if update.is_err() || state.changed().await.is_err() {
                    return;
                }
            }
        })
    }

    /// Puts another widget in this one's place.
    pub fn replace(&mut self, widget: Widget, cx: &mut Context<Self>) {
        self._watching = Self::watch(&widget, cx);
        self.widget = widget;
    }

    /// The text field outlives the views it appears in, or typing would stop
    /// at every redraw.
    fn field(
        &mut self,
        tree: &trilith_runtime::Tree,
        cx: &mut Context<Self>,
    ) -> Option<Entity<TextInput>> {
        let wanted = tree.root.walk().find_map(|node| match &node.part {
            Part::Field(field) => Some(field.clone()),
            _ => None,
        })?;
        let field = self
            .field
            .get_or_insert_with(|| cx.new(TextInput::new))
            .clone();
        let this = cx.weak_entity();
        field.update(cx, |field, _| {
            field.placeholder = wanted.placeholder.into();
            field.on_submit = Some(Rc::new(move |text, cx| {
                let _ = this.update(cx, |this, _| this.widget.act(wanted.submit, Some(text)));
            }));
        });
        Some(field)
    }
}

impl Render for Tile {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        // While the desktop is being arranged it shares a window with others.
        let alone = self.instance.clone().filter(|_| {
            let root = window.root::<Tile>().flatten();
            root.is_some_and(|root| root == cx.entity())
        });
        let content = self.content(alone.is_some(), window, cx);
        let Some(instance) = alone else {
            return content;
        };
        div()
            .size_full()
            .on_mouse_down(MouseButton::Left, |_, _, cx| desk::close_menu(cx))
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                menu::open(&instance, event.position, window, cx);
            })
            .child(content)
            .into_any_element()
    }
}

impl Tile {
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
                    window.set_client_corner_radii(Corners::all(px(scene.blur.unwrap_or(0.))));
                }
                let tell: scene::Tell = Rc::new(move |message, text, cx| {
                    let _ = this.update(cx, |this, _| this.widget.tell(message, text));
                });
                let runtime = cx.global::<Desk>().runtime.clone();
                let picture = |id| runtime.pictures().get(id);
                return Stage::draw(&stage, &scene, self.scale, &tell, &picture, window, cx);
            }
            State::Stopped(reason) => Arc::new(stopped(reason)),
        };
        if alone {
            // A design may have been here before.
            window.set_background_appearance(if self.style.tile.blur {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Transparent
            });
            window.set_client_corner_radii(Corners::all(px(self.style.tile.radius)));
        }
        let field = self.field(&tree, cx);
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
            press: Rc::new(move |message, _, cx| {
                let _ = this.update(cx, |this, _| this.widget.act(message, None));
            }),
            picture: &|id| desk.runtime.pictures().get(id),
            icons: &self.icons,
            field: field.map(|field| field.into_any_element()),
            // Parts with new ids start from the beginning.
            next: self.replays * 10_000,
            speed: self.speed,
            grows: self.replays > 0,
            moves: false,
            beside: 0.,
        };
        let tile = draw.tile(&tree, window);
        self.moves = draw.moves;
        tile.into_any_element()
    }
}

/// What to show in place of a widget that crashed too often.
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
                tight: true,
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
