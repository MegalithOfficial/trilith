//! Draws one widget, with its style or as its design wants.

use crate::{
    config,
    desk::Desk,
    draw::Draw,
    input::TextInput,
    scene::{self, Files, Stage},
    style::{Style, Surroundings},
};
use gpui::{Context, Corners, Entity, Task, WindowBackgroundAppearance, div, prelude::*, px};
use std::{rc::Rc, sync::Arc};
use trilith_runtime::{
    State, Widget,
    manifest::Size,
    view::{Part, Role, Tone},
};

/// One widget on screen.
pub struct Tile {
    /// It has a window to itself, which it can blur and round off.
    pub alone: bool,
    pub widget: Widget,
    state: State,
    size: Size,
    pub style: Style,
    around: Surroundings,
    field: Option<Entity<TextInput>>,
    pub stage: Entity<Stage>,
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
            alone: true,
            _watching: Self::watch(&widget, cx),
            widget,
            state: State::Loading,
            size,
            style,
            around,
            field: None,
            stage: cx.new(|_| Stage::new(files)),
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
        let tree = match self.state.clone() {
            State::Loading => return div().into_any_element(),
            State::Showing(tree) => tree,
            State::Drawn(scene) => {
                let this = cx.weak_entity();
                let stage = self.stage.clone();
                if self.alone {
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
                return Stage::draw(&stage, &scene, &tell, &picture, window, cx);
            }
            State::Stopped(reason) => Arc::new(stopped(reason)),
        };
        if self.alone {
            // A design may have been here before.
            window.set_background_appearance(if self.style.tile.blur {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Transparent
            });
            window.set_client_corner_radii(Corners::all(px(self.style.tile.radius)));
        }
        let field = self.field(&tree, cx);
        let this = cx.weak_entity();
        let desk = cx.global::<Desk>();
        Draw {
            style: &self.style,
            around: self.around,
            width: config::width(self.size),
            height: config::height(self.size),
            press: Rc::new(move |message, _, cx| {
                let _ = this.update(cx, |this, _| this.widget.act(message, None));
            }),
            picture: &|id| desk.runtime.pictures().get(id),
            field: field.map(|field| field.into_any_element()),
            next: 0,
            beside: 0.,
        }
        .tile(&tree, window)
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
