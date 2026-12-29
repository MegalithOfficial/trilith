use crate::{
    app, arrange,
    config::Value,
    desk::{
        self, Desk, looks,
        x11::{self, Role},
    },
    packages,
    ui::input::TextInput,
    ui::{self, Colors, icon},
};
use gpui::{
    AnyElement, App, Bounds, Context, Entity, FocusHandle, KeyDownEvent, Pixels, Point,
    SharedString, Subscription, Window, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowKind, WindowOptions, div, point,
    popup::{PopupAnchor, PopupConstraintAdjustment, PopupGravity, PopupOptions},
    prelude::*,
    px, size,
};
use std::rc::Rc;
use trilith_runtime::Setting;

const WIDTH: f32 = 248.;
const PADDING: f32 = 6.;

#[derive(Clone, Debug, PartialEq)]
enum Act {
    Design(String),
    Style(String),
    Everywhere(String),
    Toggle(String, bool),
    More,
    Arrange,
    Remove,
    Quit,
}

enum Row {
    Heading(SharedString),
    Choice(SharedString, bool, Act),
    TooLarge(SharedString),
    Toggle(SharedString, bool, Act),
    Field(SharedString, Entity<TextInput>),
    Plain(SharedString, Act),
    Line,
}

impl Row {
    fn height(&self) -> f32 {
        match self {
            Self::Heading(_) => 28.,
            Self::Choice(..) | Self::TooLarge(_) | Self::Toggle(..) | Self::Plain(..) => 30.,
            Self::Field(..) => 62.,
            Self::Line => 11.,
        }
    }

    fn acts(&self) -> Vec<Act> {
        match self {
            Self::Choice(.., act) | Self::Toggle(.., act) | Self::Plain(_, act) => {
                vec![act.clone()]
            }
            Self::Heading(_) | Self::TooLarge(_) | Self::Field(..) | Self::Line => Vec::new(),
        }
    }
}

struct Menu {
    instance: String,
    chosen: Option<Act>,
    flipped: Option<String>,
    fields: Vec<(String, SharedString, Entity<TextInput>)>,
    focus: FocusHandle,
    /// X11 popups aren't dismissed by clicks elsewhere, so there it closes when
    /// it loses focus.
    leaving: Option<Subscription>,
}

pub fn open(instance: &str, position: Point<Pixels>, window: &mut Window, cx: &mut App) {
    desk::close_menu(cx);
    let menu = cx.new(|cx| Menu::new(instance, cx));
    let height = menu.read(cx).height(cx);
    let on_x11 = x11::get().and_then(|x11| {
        let free = x11.free(cx)?;
        let size = size(px(WIDTH), px(height).min(free.size.height));
        let corner = window.bounds().origin + position;
        let origin = point(
            corner.x.min(free.right() - size.width).max(free.left()),
            corner.y.min(free.bottom() - size.height).max(free.top()),
        );
        Some((x11, Bounds::new(origin, size)))
    });
    let options = WindowOptions {
        titlebar: None,
        window_bounds: Some(WindowBounds::Windowed(on_x11.map_or_else(
            || Bounds::new(point(px(0.), px(0.)), size(px(WIDTH), px(height))),
            |(_, bounds)| bounds,
        ))),
        window_decorations: Some(WindowDecorations::Client),
        window_background: WindowBackgroundAppearance::Transparent,
        kind: if on_x11.is_some() {
            WindowKind::PopUp
        } else {
            WindowKind::AnchoredPopup(PopupOptions {
                parent: window.window_handle(),
                anchor_rect: Bounds::new(position, size(px(1.), px(1.))),
                anchor: PopupAnchor::BottomRight,
                gravity: PopupGravity::BottomRight,
                constraint_adjustment: PopupConstraintAdjustment::FLIP_X
                    | PopupConstraintAdjustment::SLIDE_X
                    | PopupConstraintAdjustment::SLIDE_Y
                    | PopupConstraintAdjustment::RESIZE_Y,
                offset: Point::default(),
                grab: true,
            })
        },
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        menu.read(cx).focus.clone().focus(window, cx);
        if let Some((x11, bounds)) = on_x11 {
            x11.settle(window, Role::Menu, bounds);
            window.activate_window();
            menu.update(cx, |menu, cx| {
                menu.leaving = Some(cx.observe_window_activation(window, |_, window, cx| {
                    if !window.is_window_active() {
                        cx.defer(desk::close_menu);
                    }
                }));
            });
        }
        menu
    });
    cx.spawn(async move |cx| match opened.await {
        Ok(window) => cx.update(|cx| {
            desk::close_menu(cx);
            cx.global_mut::<Desk>().menu = Some(window.into());
        }),
        Err(error) => eprintln!("trilith: couldn't open the menu: {error:#}"),
    })
    .detach();
}

impl Menu {
    fn new(instance: &str, cx: &mut Context<Self>) -> Self {
        let mut menu = Self {
            instance: instance.into(),
            chosen: None,
            flipped: None,
            fields: Vec::new(),
            focus: cx.focus_handle(),
            leaving: None,
        };
        let Some(manifest) = cx.global::<Desk>().manifest(instance) else {
            return menu;
        };
        for (name, setting) in &manifest.settings {
            if matches!(Setting::from(&setting.default), Setting::Toggle(_)) {
                continue;
            }
            let input = cx.new(TextInput::new);
            let (this, name_) = (cx.weak_entity(), name.clone());
            input.update(cx, |input, _| {
                input.on_submit = Some(Rc::new(move |text, cx| {
                    let _ = this.update(cx, |menu, cx| menu.submit(&name_, text, cx));
                }));
            });
            menu.fields
                .push((name.clone(), setting.label.clone().into(), input));
        }
        menu
    }

    fn setting(&self, name: &str, cx: &App) -> Option<Setting> {
        let desk = cx.global::<Desk>();
        looks::setting(
            &*desk.manifest(&self.instance)?,
            desk.slot(&self.instance)?,
            name,
        )
    }

    fn submit(&mut self, name: &str, text: String, cx: &mut Context<Self>) {
        let now = self.setting(name, cx);
        let Some(value) = now.and_then(|now| looks::typed(&now, text)) else {
            return;
        };
        desk::edit_slot(&self.instance, cx, |slot| {
            slot.settings.insert(name.into(), value);
        });
        cx.notify();
    }

    fn rows(&self, cx: &App) -> Vec<Row> {
        let desk = cx.global::<Desk>();
        let Some(slot) = desk.slot(&self.instance) else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        if let Some(manifest) = desk.manifest(&self.instance) {
            let designs = packages::designs(&manifest);
            let design = designs
                .iter()
                .find(|design| Some(&design.id) == slot.design.as_ref());
            if !designs.is_empty() {
                rows.push(Row::Heading("Designs".into()));
            }
            for other in &designs {
                let on = Some(&other.id) == slot.design.as_ref();
                let name = other.name.clone().into();
                rows.push(match desk::room(&self.instance, &other.sizes, cx) {
                    Some(_) => Row::Choice(name, on, Act::Design(other.id.clone())),
                    None => Row::TooLarge(name),
                });
            }
            rows.push(Row::Heading("Styles".into()));
            let style = slot.style.as_ref().unwrap_or(&desk.config.style);
            let room = desk::room(&self.instance, &manifest.sizes, cx);
            for other in packages::styles() {
                let on = design.is_none() && other.id == *style;
                rows.push(match room {
                    Some(_) => Row::Choice(other.name.into(), on, Act::Style(other.id)),
                    None => Row::TooLarge(other.name.into()),
                });
            }
            if design.is_none() && *style != desk.config.style {
                rows.push(Row::Plain(
                    "Use this style everywhere".into(),
                    Act::Everywhere(style.clone()),
                ));
            }
            if !manifest.settings.is_empty() {
                rows.push(Row::Line);
            }
            for (name, setting) in &manifest.settings {
                if let Some(Setting::Toggle(on)) = self.setting(name, cx) {
                    rows.push(Row::Toggle(
                        setting.label.clone().into(),
                        on,
                        Act::Toggle(name.clone(), !on),
                    ));
                }
            }
            for (_, label, input) in &self.fields {
                rows.push(Row::Field(label.clone(), input.clone()));
            }
            rows.push(Row::Line);
        }
        rows.push(Row::Plain("More…".into(), Act::More));
        rows.push(Row::Plain("Edit desktop".into(), Act::Arrange));
        rows.push(Row::Plain("Remove".into(), Act::Remove));
        rows.push(Row::Line);
        rows.push(Row::Plain("Quit Trilith".into(), Act::Quit));
        rows
    }

    fn height(&self, cx: &App) -> f32 {
        let rows: f32 = self.rows(cx).iter().map(Row::height).sum();
        rows + 2. * PADDING + 2.
    }

    fn act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let instance = self.instance.clone();
        self.flipped = None;
        match act {
            Act::Design(id) => {
                let sizes = cx.global::<Desk>().manifest(&instance).and_then(|widget| {
                    let mut designs = packages::designs(&widget).into_iter();
                    designs.find(|design| design.id == id)
                });
                let sizes = sizes.map(|design| design.sizes).unwrap_or_default();
                if let Some(size) = desk::room(&instance, &sizes, cx) {
                    desk::edit_slot(&instance, cx, |slot| {
                        slot.design = Some(id);
                        slot.size = Some(size.to_string());
                    });
                }
            }
            Act::Style(id) => {
                let desk = cx.global::<Desk>();
                let usual = desk.config.style == id;
                let sizes = desk.manifest(&instance).map(|widget| widget.sizes.clone());
                if let Some(size) = desk::room(&instance, &sizes.unwrap_or_default(), cx) {
                    desk::edit_slot(&instance, cx, |slot| {
                        slot.design = None;
                        slot.style = (!usual).then_some(id);
                        slot.size = Some(size.to_string());
                    });
                }
            }
            Act::Everywhere(id) => desk::edit(cx, |config| {
                for slot in &mut config.widgets {
                    slot.style = None;
                }
                config.style = id;
            }),
            Act::Toggle(name, on) => {
                desk::edit_slot(&instance, cx, |slot| {
                    slot.settings.insert(name.clone(), Value::Toggle(on));
                });
                self.flipped = Some(name);
            }
            Act::More => {
                cx.defer(move |cx| {
                    desk::close_menu(cx);
                    app::open(Some(&instance), cx);
                });
                return;
            }
            Act::Arrange => {
                cx.defer(arrange::open);
                return;
            }
            Act::Quit => {
                cx.quit();
                return;
            }
            Act::Remove => {
                cx.defer(move |cx| {
                    desk::close_menu(cx);
                    desk::edit(cx, |config| {
                        config.widgets.retain(|slot| slot.instance != instance);
                    });
                });
                return;
            }
        }
        window.resize(size(px(WIDTH), px(self.height(cx))));
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if key == "escape" {
            cx.defer(desk::close_menu);
            return;
        }
        if !self.focus.is_focused(window) {
            return;
        }
        let acts: Vec<Act> = self.rows(cx).iter().flat_map(Row::acts).collect();
        let at = self
            .chosen
            .as_ref()
            .and_then(|now| acts.iter().position(|act| act == now));
        let next = match key {
            "down" | "right" => at.map_or(0, |at| (at + 1) % acts.len()),
            "up" | "left" => at.unwrap_or(0).checked_sub(1).unwrap_or(acts.len() - 1),
            "enter" | "space" => {
                if let Some(at) = at {
                    self.act(acts[at].clone(), window, cx);
                    self.chosen = self.rows(cx).iter().flat_map(Row::acts).nth(at);
                }
                return;
            }
            _ => return,
        };
        self.chosen = acts.get(next).cloned();
        cx.notify();
    }

    fn pressable(
        &self,
        name: impl Into<SharedString>,
        act: Act,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let chosen = self.chosen.as_ref() == Some(&act);
        div()
            .id(name.into())
            .flex()
            .items_center()
            .rounded(px(7.))
            .when(chosen, |row| row.bg(colors.hover))
            .hover(|style| style.bg(colors.hover))
            .on_mouse_move(cx.listener(|menu, _, _, cx| {
                if menu.chosen.take().is_some() {
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |menu, _, window, cx| menu.act(act.clone(), window, cx)))
    }

    fn row(&self, row: Row, colors: Colors, cx: &mut Context<Self>) -> AnyElement {
        let height = px(row.height());
        match row {
            Row::Heading(text) => div()
                .h(height)
                .flex_none()
                .flex()
                .items_end()
                .px(px(10.))
                .pb(px(4.))
                .text_size(px(12.))
                .text_color(colors.quiet)
                .child(text)
                .into_any_element(),
            Row::Choice(text, on, act) => self
                .pressable(format!("choice {text} {act:?}"), act, colors, cx)
                .h(height)
                .flex_none()
                .px(px(10.))
                .child(div().flex_1().truncate().child(text))
                .when(on, |row| row.child(icon("check", 14., colors.accent)))
                .into_any_element(),
            Row::Plain(text, act) => self
                .pressable(text.clone(), act, colors, cx)
                .h(height)
                .flex_none()
                .px(px(10.))
                .child(text)
                .into_any_element(),
            Row::TooLarge(text) => div()
                .h(height)
                .flex_none()
                .flex()
                .items_center()
                .gap(px(8.))
                .px(px(10.))
                .text_color(colors.quiet)
                .child(div().flex_1().truncate().child(text))
                .child(div().text_size(px(12.)).child("Needs more room"))
                .into_any_element(),
            Row::Toggle(text, on, act) => {
                let name = match &act {
                    Act::Toggle(name, _) => name.clone(),
                    _ => String::new(),
                };
                let switch = ui::switch(&name, on, self.flipped.as_ref() == Some(&name), colors);
                self.pressable(format!("toggle {name}"), act, colors, cx)
                    .h(height)
                    .flex_none()
                    .px(px(10.))
                    .child(div().flex_1().truncate().child(text))
                    .child(switch)
                    .into_any_element()
            }
            Row::Field(label, input) => div()
                .h(height)
                .flex_none()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(4.))
                .px(px(10.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(colors.quiet)
                        .child(label),
                )
                .child(
                    div()
                        .h(px(28.))
                        .flex()
                        .items_center()
                        .px(px(8.))
                        .rounded(px(7.))
                        .bg(colors.hover)
                        .child(input),
                )
                .into_any_element(),
            Row::Line => div()
                .h(height)
                .flex_none()
                .flex()
                .items_center()
                .px(px(10.))
                .child(div().w_full().h(px(1.)).bg(colors.border))
                .into_any_element(),
        }
    }
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        for (name, _, input) in &self.fields {
            let now = match self.setting(name, cx) {
                Some(Setting::Text(text)) => text,
                Some(Setting::Number(number)) => number.to_string(),
                _ => String::new(),
            };
            input.update(cx, |input, _| input.placeholder = now.into());
        }
        let colors = Colors::of(window);
        let rows: Vec<_> = self
            .rows(cx)
            .into_iter()
            .map(|row| self.row(row, colors, cx))
            .collect();
        div()
            .id("menu")
            .size_full()
            .overflow_y_scroll()
            .p(px(PADDING))
            .flex()
            .flex_col()
            .rounded(px(12.))
            .border_1()
            .border_color(colors.border)
            .bg(colors.back)
            .font_family(ui::FONT)
            .text_size(px(14.))
            .line_height(px(18.))
            .text_color(colors.ink)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .children(rows)
    }
}
