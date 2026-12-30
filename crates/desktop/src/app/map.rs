use super::*;
use crate::{
    config::{self, Config},
    desk::{
        layout::{self, Area, Spot},
        screens::{self, Screen},
    },
    tile::{sample, style::Surroundings},
    ui::icon,
};
use gpui::{
    AnyElement, Div, FontWeight, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, canvas, rgb,
    rgba,
};
use std::cell::Cell;

const EDGE: f32 = round::INSET;
/// How much further inside the lists begin, below the title of the page.
const INDENT: f32 = installed::EDGE - EDGE;
const CORNER: f32 = round::PANEL;
const PANEL: f32 = 316.;
/// How much of the desktop stays next to a large panel.
const BESIDE: f32 = 340.;
const APART: f32 = round::INSET;
/// Around several screens, with room for their names.
const AROUND: f32 = 26.;
const LARGEST: f32 = 760.;
/// How much of the page the map may take.
const TALLEST: f32 = 0.6;

#[derive(Default)]
pub(super) struct Map {
    pub view: Option<String>,
    pointed: Option<String>,
    pressed: Option<Pressed>,
    drag: Option<Drag>,
    stage: Rc<Cell<Bounds<Pixels>>>,
    camera: [f32; 3],
    /// The widget whose panel is open, or still on its way out.
    last: Option<String>,
    /// What the camera looks at. It only flies when that changes, not when the
    /// window gets another size.
    aim: Option<Aim>,
}

#[derive(PartialEq)]
struct Aim {
    chosen: Option<String>,
    view: Option<String>,
    is_large: bool,
    area: Option<[f32; 4]>,
    screens: usize,
}

struct Pressed {
    instance: String,
    at: (f32, f32),
}

struct Drag {
    instance: String,
    /// From its corner to the pointer, on the desktop.
    grip: (f32, f32),
    pointer: (f32, f32),
    landing: Option<(Screen, Spot)>,
}

fn frame_of(area: &Area) -> [f32; 4] {
    let (width, height) = area.size();
    [area.left, area.top, width, height]
}

fn around(screens: &[&Screen]) -> [f32; 4] {
    let least = |of: fn(&Area) -> f32| {
        let all = screens.iter().map(|screen| of(&screen.whole));
        all.fold(f32::MAX, f32::min)
    };
    let most = |of: fn(&Area) -> f32| {
        let all = screens.iter().map(|screen| of(&screen.whole));
        all.fold(f32::MIN, f32::max)
    };
    let (left, top) = (least(|area| area.left), least(|area| area.top));
    [
        left,
        top,
        most(|area| area.right) - left,
        most(|area| area.bottom) - top,
    ]
}

/// Shows all of `whole` in the middle of the stage.
fn fitting(whole: [f32; 4], stage: (f32, f32), pad: f32) -> [f32; 3] {
    let scale = ((stage.0 - 2. * pad) / whole[2]).min((stage.1 - 2. * pad) / whole[3]);
    [
        (stage.0 - whole[2] * scale) / 2. - whole[0] * scale,
        (stage.1 - whole[3] * scale) / 2. - whole[1] * scale,
        scale,
    ]
}

/// Goes close to one widget without showing what is outside of its screen.
fn closeup(widget: [f32; 4], screen: [f32; 4], stage: (f32, f32)) -> [f32; 3] {
    let near = ((stage.0 - 88.) / widget[2]).min((stage.1 - 88.) / widget[3]);
    let scale = near
        .min(1.3)
        .max(stage.0 / screen[2])
        .max(stage.1 / screen[3]);
    let along = |axis: usize, room: f32| {
        let middle = room / 2. - (widget[axis] + widget[axis + 2] / 2.) * scale;
        let last = room - (screen[axis] + screen[axis + 2]) * scale;
        middle.max(last).min(-screen[axis] * scale)
    };
    [along(0, stage.0), along(1, stage.1), scale]
}

impl Map {
    pub fn pointed(&self) -> Option<&str> {
        self.pointed.as_deref()
    }
}

impl Shell {
    fn screens(&self, cx: &App) -> Vec<Screen> {
        let mut screens = cx.global::<Desk>().screens.clone();
        screens.sort_by(|one, other| one.whole.left.total_cmp(&other.whole.left));
        screens
    }

    /// The widgets that can be seen now, in the order of the settings.
    fn there(&self, cx: &App) -> Vec<Slot> {
        let desk = cx.global::<Desk>();
        let slots = desk.config.widgets.iter();
        let slots = slots.filter(|slot| {
            let screen = desk.screen_of(slot);
            screen.is_some_and(|screen| {
                let view = self.map.view.as_ref();
                view.is_none_or(|view| *view == screen.name)
            })
        });
        slots.cloned().collect()
    }

    pub(super) fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let all = self.there(cx);
        let now = self.chosen.as_ref();
        let Some(at) = all.iter().position(|slot| Some(&slot.instance) == now) else {
            return;
        };
        let next = (at as isize + by).rem_euclid(all.len() as isize) as usize;
        self.choose(Some(all[next].instance.clone()), cx);
    }

    pub(super) fn desktop(
        &mut self,
        (wide, tall): (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> nav::View {
        let screens = self.screens(cx);
        if self.map.view.as_ref().is_some_and(|view| {
            screens.len() < 2 || screens.iter().all(|screen| screen.name != *view)
        }) {
            self.map.view = None;
        }
        let room = wide - 2. * EDGE;
        let whole = self.in_view(&screens);
        let open = (room, (room * whole[3] / whole[2]).min(tall * TALLEST));
        let large = (room - BESIDE - APART).min(LARGEST);
        let can_grow = large > PANEL + 120.;
        let panel = if self.large && can_grow { large } else { PANEL };

        let desk = cx.global::<Desk>();
        let slot_of = |name: &Option<String>| desk.slot(name.as_ref()?).cloned();
        let chosen = slot_of(&self.chosen);
        let leaving = slot_of(&self.map.last);
        let stage = match &chosen {
            Some(_) => (room - panel - APART, tall - EDGE),
            None => open,
        };
        let [stage_wide, stage_tall, panel] = self.fly(&chosen, whole, stage, panel, cx);
        self.map.last = self.chosen.clone().or(self.map.last.take());

        let map = self.map((stage_wide, stage_tall), &chosen, cx);
        let share = self.motion.show("list", chosen.is_none());
        let page = room - 2. * INDENT;
        let list = (share > 0.01).then(|| {
            div()
                .absolute()
                .left(px(EDGE + INDENT))
                .top(px(open.1))
                .w(px(page))
                .opacity(share)
                .child(self.lines(page, cx))
                .child(self.wardrobe(page, window, cx))
        });
        let scrolls = chosen.is_none();
        let is_open = stage_wide < room - 1.;
        let side = chosen.or(leaving.filter(|_| is_open)).map(|slot| {
            div()
                .absolute()
                .left(px(EDGE + stage_wide + APART))
                .top_0()
                .w(px(panel))
                .h(px(tall - EDGE))
                .opacity(self.motion.appear("side"))
                .child(self.inspector(&slot, panel, can_grow, window, cx))
        });
        if side.is_none() {
            self.motion.forget("side");
            self.map.last = None;
        }
        let body = div()
            .id("desktop")
            .size_full()
            .relative()
            .when(scrolls, |page| page.overflow_y_scroll())
            .child(div().h(px((open.1 + self.below(page, cx)).max(tall - 1.))))
            .children(list)
            .child(div().absolute().left(px(EDGE)).top_0().child(map))
            .children(side)
            .into_any_element();
        nav::View {
            title: self.desktop_title(&screens, cx),
            tools: self.desktop_tools(cx),
            body,
        }
    }

    /// What the screens in view cover together.
    fn in_view(&self, screens: &[Screen]) -> [f32; 4] {
        let view = self.map.view.as_ref();
        let seen = screens
            .iter()
            .filter(|screen| view.is_none_or(|view| *view == screen.name));
        around(&seen.collect::<Vec<_>>())
    }

    /// Moves the camera, and gives the size of the stage and the width of the
    /// panel next to it.
    fn fly(
        &mut self,
        chosen: &Option<Slot>,
        whole: [f32; 4],
        stage: (f32, f32),
        panel: f32,
        cx: &App,
    ) -> [f32; 3] {
        let desk = cx.global::<Desk>();
        let area = chosen.as_ref().and_then(|slot| desk.placed(slot));
        let several = desk.screens.len() > 1 && self.map.view.is_none();
        let camera = match (chosen, &area) {
            (Some(slot), Some(area)) => {
                let screen = desk.screen_of(slot);
                let screen = screen.map_or(whole, |screen| frame_of(&screen.whole));
                closeup(frame_of(area), screen, stage)
            }
            _ => fitting(whole, stage, if several { AROUND } else { 0. }),
        };
        let aim = Aim {
            chosen: self.chosen.clone(),
            view: self.map.view.clone(),
            is_large: self.large,
            area: area.as_ref().map(frame_of),
            screens: desk.screens.len(),
        };
        let stage = [stage.0, stage.1, panel, 0.];
        let camera = [camera[0], camera[1], camera[2], 0.];
        let resized = self.map.aim.as_ref() == Some(&aim)
            && !(self.motion.goes_to("camera", camera) && self.motion.goes_to("stage", stage));
        if resized || self.map.aim.is_none() {
            self.motion.set("stage", stage);
            self.motion.set("camera", camera);
        }
        self.map.aim = Some(aim);
        let [x, y, scale, _] = self.motion.travel("camera", camera);
        self.map.camera = [x, y, scale];
        let [wide, tall, panel, _] = self.motion.travel("stage", stage);
        [wide, tall, panel]
    }

    fn desktop_title(&mut self, screens: &[Screen], cx: &mut Context<Self>) -> AnyElement {
        let title = nav::title("Desktop");
        if screens.len() < 2 {
            return title.into_any_element();
        }
        let mut views = vec![("All".into(), None)];
        for screen in screens {
            views.push((screen.name.clone().into(), Some(screen.name.clone())));
        }
        let now = self.map.view.clone();
        let views = self.segments("views", &views, &now, 92., cx, |shell, view, cx| {
            shell.choose(None, cx);
            shell.map.view = view;
        });
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .child(title)
            .child(views.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()))
            .into_any_element()
    }

    fn desktop_tools(&mut self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let undo = (!self.past.is_empty()).then(|| {
            let share = self.motion.appear("undo");
            self.button("undo", "Undo")
                .opacity(share)
                .on_click(cx.listener(|shell, _, _, cx| shell.undo(cx)))
                .into_any_element()
        });
        let edit = self
            .button("edit-desktop", "Edit on desktop")
            .on_click(cx.listener(|_, _, _, cx| cx.defer(arrange::open)))
            .into_any_element();
        let add = self
            .main_button("add-widget", "Add a widget")
            .on_click(cx.listener(|shell, _, _, cx| shell.go(Tab::Installed, cx)))
            .into_any_element();
        undo.into_iter().chain([edit, add]).collect()
    }

    /// Where something on the desktop is on the stage.
    fn on_stage(&self, [left, top, width, height]: [f32; 4]) -> Div {
        let [x, y, scale] = self.map.camera;
        div()
            .absolute()
            .left(px(x + left * scale))
            .top(px(y + top * scale))
            .w(px(width * scale))
            .h(px(height * scale))
    }

    fn map(&mut self, stage: (f32, f32), chosen: &Option<Slot>, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let screens = self.screens(cx);
        let several = screens.len() > 1 && self.map.view.is_none() && chosen.is_none();
        let walls: Vec<_> = screens
            .iter()
            .filter_map(|screen| self.wall(screen, several, cx))
            .collect();
        let slots = cx.global::<Desk>().config.widgets.clone();
        let held = self.map.drag.as_ref().map(|drag| drag.instance.clone());
        let front = held.or_else(|| self.chosen.clone());
        // What is held or looked at lies above the others.
        let (front, tiles): (Vec<_>, Vec<_>) = slots
            .iter()
            .partition(|slot| Some(&slot.instance) == front.as_ref());
        let front: Vec<_> = front
            .into_iter()
            .filter_map(|slot| self.tile(slot, cx))
            .collect();
        let tiles: Vec<_> = tiles
            .into_iter()
            .filter_map(|slot| self.tile(slot, cx))
            .collect();
        let dim = if chosen.is_some() { 0.52 } else { 0. };
        let dim = self.motion.fade("dim", dim);
        div()
            .relative()
            .w(px(stage.0))
            .h(px(stage.1))
            .overflow_hidden()
            .child(self.backdrop(stage, CORNER))
            .child(div().absolute().inset_0().bg(rgba(0x0c0d0e80)))
            .child(self.pointer(cx))
            .children(walls)
            .children(tiles)
            .child(div().absolute().inset_0().bg(rgb(0x0c0d0e)).opacity(dim))
            .children(self.landing(cx))
            .children(front)
            .when(slots.is_empty(), |map| map.child(self.invitation(cx)))
            .children(corners(colors))
    }

    /// A screen with its wallpaper, and its name if there are `several`.
    fn wall(&mut self, screen: &Screen, several: bool, cx: &mut Context<Self>) -> Option<Div> {
        let name = screen.name.clone();
        let view = self.map.view.as_ref();
        let seen = view.is_none_or(|view| *view == name);
        let share = self.motion.show(&format!("screen {name}"), seen);
        if share <= 0. {
            return None;
        }
        let [.., scale] = self.map.camera;
        let whole = frame_of(&screen.whole);
        let size = (whole[2] * scale, whole[3] * scale);
        let radius = if several { 9. } else { 0. };
        let picture = self.picture.clone();
        let caption = several.then(|| {
            div()
                .absolute()
                .top(px(size.1 + 5.))
                .w_full()
                .text_center()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(gpui::white())
                .child(name.clone())
        });
        let wall = div()
            .id(SharedString::from(format!("screen {name}")))
            .size_full()
            .rounded(px(radius))
            .bg(cx.global::<Desk>().palette.tiles[1].back)
            .children(picture.map(|picture| filling(picture, size, radius)))
            .on_click(cx.listener(move |shell, _, _, cx| {
                if shell.chosen.is_some() {
                    shell.choose(None, cx);
                } else if several {
                    shell.map.view = Some(name.clone());
                    cx.notify();
                }
            }));
        Some(
            self.on_stage(whole)
                .opacity(share)
                .child(wall)
                .children(caption),
        )
    }

    /// Where the widget lands when it is dropped now.
    fn landing(&mut self, cx: &App) -> Option<Div> {
        let desk = cx.global::<Desk>();
        let place = self.map.drag.as_ref().and_then(|drag| {
            let (screen, spot) = drag.landing.as_ref()?;
            let slot = desk.slot(&drag.instance)?;
            let size = desk::size_of(slot, desk.manifest(&slot.instance).as_deref());
            let area = Area::new(*spot, size, screen.size());
            Some(frame_of(&area.shifted(screen.origin())))
        });
        let Some(place) = place else {
            self.motion.forget("landing");
            return None;
        };
        let place = self.motion.travel("landing", place);
        let [.., scale] = self.map.camera;
        Some(
            self.on_stage(place)
                .rounded(px(24. * scale.max(0.3)))
                .border_2()
                .border_dashed()
                .border_color(gpui::white())
                .bg(rgba(0xffffff2e)),
        )
    }

    fn invitation(&self, cx: &mut Context<Self>) -> Div {
        let choose = self
            .main_button("first", "Choose one")
            .on_click(cx.listener(|shell, _, _, cx| shell.go(Tab::Installed, cx)));
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .p(px(22.))
                    .rounded(px(round::PANEL))
                    .bg(self.colors.pop)
                    .border_1()
                    .border_color(self.colors.border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.))
                    .child(nav::title("Your desktop has no widgets yet"))
                    .child(choose),
            )
    }

    /// None if it is on a screen that isn't shown.
    fn tile(&mut self, slot: &Slot, cx: &mut Context<Self>) -> Option<Div> {
        let desk = cx.global::<Desk>();
        let area = frame_of(&desk.placed(slot)?);
        let screen = desk.screen_of(slot).map(|screen| screen.name.clone());
        if self.map.view.is_some() && screen != self.map.view && self.chosen.is_none() {
            return None;
        }
        let instance = slot.instance.clone();
        let key = format!("tile {instance}");
        let held = self.map.drag.as_ref();
        let held = held.filter(|drag| drag.instance == instance).map(|drag| {
            let (left, top) = (drag.pointer.0 - drag.grip.0, drag.pointer.1 - drag.grip.1);
            [left, top, area[2], area[3]]
        });
        let place = match held {
            Some(place) => {
                self.motion.set(&key, place);
                place
            }
            None => self.motion.travel(&key, area),
        };
        let held = held.is_some();
        let is_chosen = self.chosen.as_ref() == Some(&instance);
        let is_behind = self.chosen.is_some() && !is_chosen;
        let [.., camera] = self.map.camera;
        let scale = camera * config::scale();
        let shown = self.mirrors.get(
            &format!("map {instance}"),
            &instance,
            scale,
            self.motion.fades,
            cx,
        );
        let radius = cx
            .global::<Desk>()
            .open
            .get(&instance)
            .map_or(24., |open| open.tile.read(cx).radius());
        let radius = radius * camera;
        let pointed = self.map.pointed.as_ref() == Some(&instance) && !is_chosen;
        let ring = self
            .motion
            .show(&format!("ring {instance}"), pointed || held);
        let born = self.motion.appear(&format!("born {instance}"));
        let (over, press) = (instance.clone(), instance.clone());
        let tile = self.on_stage(place).opacity(born).children(shown).child(
            div()
                .id(SharedString::from(format!("tile {instance}")))
                .absolute()
                .inset_0()
                .rounded(px(radius))
                .block_mouse_except_scroll()
                .cursor_pointer()
                .when(ring > 0., |tile| {
                    tile.border_2().border_color(gpui::white().opacity(ring))
                })
                .on_hover(cx.listener(move |shell, on: &bool, _, cx| {
                    shell.point(on.then(|| over.clone()), &over, cx);
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |shell, event: &gpui::MouseDownEvent, window, cx| {
                        shell.focus.focus(window, cx);
                        shell.map.pressed = Some(Pressed {
                            instance: press.clone(),
                            at: (event.position.x.into(), event.position.y.into()),
                        });
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .when(is_behind, |tile| tile.opacity(0.)),
        );
        Some(tile)
    }

    fn point(&mut self, now: Option<String>, over: &str, cx: &mut Context<Self>) {
        if now.is_some() {
            self.map.pointed = now;
        } else if self.map.pointed.as_deref() == Some(over) {
            self.map.pointed = None;
        }
        cx.notify();
    }

    /// Follows a pressed widget everywhere, also outside of the map.
    fn pointer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (this, bounds) = (cx.weak_entity(), self.map.stage.clone());
        let follows = self.map.pressed.is_some() || self.map.drag.is_some();
        canvas(
            move |now, _, _| bounds.set(now),
            move |_, (), window, _| {
                if !follows {
                    return;
                }
                let mover = this.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        let at = (event.position.x.into(), event.position.y.into());
                        let _ = mover.update(cx, |shell, cx| shell.dragged(at, cx));
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture && event.button == MouseButton::Left {
                        let _ = this.update(cx, |shell, cx| shell.dropped(cx));
                    }
                });
            },
        )
        .absolute()
        .size_full()
    }

    fn on_desktop(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let corner = self.map.stage.get().origin;
        let [left, top, scale] = self.map.camera;
        (
            (x - f32::from(corner.x) - left) / scale,
            (y - f32::from(corner.y) - top) / scale,
        )
    }

    fn dragged(&mut self, at: (f32, f32), cx: &mut Context<Self>) {
        let (x, y) = self.on_desktop(at);
        if let Some(pressed) = &self.map.pressed {
            let far = (at.0 - pressed.at.0).hypot(at.1 - pressed.at.1) >= 5.;
            if !far || self.chosen.is_some() || cx.global::<Desk>().arranging.is_some() {
                return;
            }
            let start = self.on_desktop(pressed.at);
            let desk = cx.global::<Desk>();
            let area = desk
                .slot(&pressed.instance)
                .and_then(|slot| desk.placed(slot));
            if let Some(area) = area {
                self.map.drag = Some(Drag {
                    instance: pressed.instance.clone(),
                    grip: (start.0 - area.left, start.1 - area.top),
                    pointer: (x, y),
                    landing: None,
                });
            }
            self.map.pressed = None;
        }
        let view = self.map.view.clone();
        let Some(drag) = &mut self.map.drag else {
            return;
        };
        drag.pointer = (x, y);
        let desk = cx.global::<Desk>();
        let screen = match view {
            Some(view) => desk.screens.iter().find(|screen| screen.name == view),
            None => screens::at(&desk.screens, (x, y)),
        };
        drag.landing = screen
            .zip(desk.slot(&drag.instance))
            .and_then(|(screen, slot)| {
                let size = desk::size_of(slot, desk.manifest(&slot.instance).as_deref());
                let (left, top) = screen.origin();
                let corner = (x - drag.grip.0 - left, y - drag.grip.1 - top);
                let others = desk.others(&drag.instance, screen);
                let spot = layout::snap(corner, size, &others, screen.size())?;
                Some((screen.clone(), spot))
            });
        cx.notify();
    }

    fn dropped(&mut self, cx: &mut Context<Self>) {
        if let Some(pressed) = self.map.pressed.take() {
            self.choose(Some(pressed.instance), cx);
        }
        let Some(drag) = self.map.drag.take() else {
            return;
        };
        cx.notify();
        let Some((screen, spot)) = drag.landing else {
            return;
        };
        let desk = cx.global::<Desk>();
        let Some(mut slot) = desk.slot(&drag.instance).cloned() else {
            return;
        };
        let before = slot.clone();
        desk.put(&mut slot, &screen, spot);
        if slot != before {
            self.edit_slot(&drag.instance, None, cx, |old| *old = slot);
        }
    }

    /// The height of what is below the map.
    fn below(&self, room: f32, cx: &App) -> f32 {
        let count = cx.global::<Desk>().config.widgets.len();
        let lines = count.div_ceil(columns(room, 240.)).max(1) as f32;
        let styles = self.dresses.len().div_ceil(columns(room, 138.)) as f32;
        50. + lines * 60. + 50. + styles * 64. + 24.
    }

    fn lines(&mut self, room: f32, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let desk = cx.global::<Desk>();
        let slots = desk.config.widgets.iter().filter(|slot| {
            let screen = desk.screen_of(slot);
            let view = self.map.view.as_ref();
            view.is_none_or(|view| screen.is_none_or(|screen| screen.name == *view))
        });
        let slots: Vec<_> = slots.cloned().collect();
        let count = match slots.len() {
            1 => "1 widget".into(),
            count => format!("{count} widgets"),
        };
        let several = desk.screens.len() > 1 && self.map.view.is_none();
        let lines: Vec<_> = slots
            .iter()
            .map(|slot| self.line(slot, several, cx))
            .collect();
        div()
            .child(caption(
                count,
                "Click one to change it. Drag it to move it.",
                colors,
            ))
            .child(
                div()
                    .grid()
                    .grid_cols(columns(room, 240.) as u16)
                    .gap(px(8.))
                    .children(lines),
            )
    }

    fn line(&self, slot: &Slot, several: bool, cx: &mut Context<Self>) -> AnyElement {
        let colors = self.colors;
        let desk = cx.global::<Desk>();
        let screen = desk.screen_of(slot).map(|screen| screen.name.clone());
        let item = self.item(&slot.id);
        let name = item.map_or(slot.id.clone(), |item| item.manifest.name.clone());
        let look = item.and_then(|item| item.looks.iter().find(|look| look.is_on(slot)));
        let size = desk::size_of(slot, item.map(|item| &*item.manifest));
        let open = desk.open.get(&slot.instance);
        let stopped = open.is_none_or(|open| open.tile.read(cx).problem().is_some());
        let shape = inspector::written(size);
        let (about, ink) = match (&screen, look) {
            (None, _) => {
                let name = slot.screen.as_deref().unwrap_or("its screen");
                (format!("Waits for {name}"), colors.quiet)
            }
            _ if stopped => ("Stopped".into(), colors.danger),
            (Some(screen), look) => {
                let look = look
                    .map(|look| format!("{}, ", look.name))
                    .unwrap_or_default();
                let screen = match several {
                    true => format!(", {screen}"),
                    false => String::new(),
                };
                (format!("{look}{shape}{screen}"), colors.quiet)
            }
        };
        let is_there = screen.is_some();
        let (over, press) = (slot.instance.clone(), slot.instance.clone());
        let pointed = self.map.pointed.as_ref() == Some(&slot.instance);
        div()
            .id(SharedString::from(format!("line {}", slot.instance)))
            .h(px(52.))
            .min_w_0()
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .rounded(px(round::PANEL))
            .bg(if pointed { colors.raised } else { colors.hover })
            .on_hover(cx.listener(move |shell, on: &bool, _, cx| {
                shell.point(on.then(|| over.clone()), &over, cx);
            }))
            .on_click(cx.listener(move |shell, _, window, cx| {
                shell.focus.focus(window, cx);
                if is_there {
                    shell.choose(Some(press.clone()), cx);
                } else {
                    shell.bring(&press, cx);
                }
            }))
            .child(
                div()
                    .w(px(40.))
                    .flex_none()
                    .flex()
                    .justify_center()
                    .child(shape_of(size, 5., colors.quiet)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().font_weight(FontWeight::MEDIUM).child(name))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.5))
                            .line_height(px(17.))
                            .text_color(ink)
                            .child(about),
                    ),
            )
            .into_any_element()
    }

    fn wardrobe(&mut self, room: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let colors = self.colors;
        let now = cx.global::<Desk>().config.style.clone();
        let mut styles = Vec::new();
        for index in 0..self.dresses.len() {
            let sample = self.swatch(index, 40., window, cx);
            let dress = &self.dresses[index];
            let (id, on) = (dress.id.clone(), dress.id == now);
            styles.push(
                div()
                    .id(SharedString::from(format!("wear {id}")))
                    .h(px(56.))
                    .min_w_0()
                    .px(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .rounded(px(round::PANEL))
                    .font_weight(FontWeight::MEDIUM)
                    .bg(if on { colors.main } else { colors.hover })
                    .text_color(if on { colors.on_main } else { colors.ink })
                    .when(!on, |style| style.hover(|style| style.bg(colors.raised)))
                    .on_click(cx.listener(move |shell, _, _, cx| shell.wear(&id, cx)))
                    .child(
                        div()
                            .relative()
                            .w(px(48.))
                            .h(px(44.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(self.backdrop((48., 44.), round::inside(round::PANEL, 6.)))
                            .child(sample),
                    )
                    .child(div().min_w_0().truncate().child(dress.name.clone())),
            );
        }
        div()
            .child(caption(
                "Style",
                "Worn by every widget that has no look of its own.",
                colors,
            ))
            .child(
                div()
                    .grid()
                    .grid_cols(columns(room, 138.) as u16)
                    .gap(px(8.))
                    .children(styles),
            )
    }

    pub(super) fn surroundings(&self, index: usize, cx: &App) -> Surroundings {
        let desk = cx.global::<Desk>();
        Surroundings {
            swatch: desk.palette.tiles[index % desk.palette.tiles.len()],
            dark: desk.is_mostly_dark(),
        }
    }

    /// A small widget in a style, without running one.
    pub(super) fn swatch(
        &self,
        index: usize,
        side: f32,
        window: &mut Window,
        cx: &App,
    ) -> AnyElement {
        let scale = side / (2. * config::PITCH - config::GAP);
        let around = self.surroundings(0, cx);
        let press: sample::Press = Rc::new(|_, _, _| {});
        div()
            .relative()
            .size(px(side))
            .child(sample::one(
                &self.dresses[index].style,
                0,
                around,
                scale,
                0,
                &press,
                window,
            ))
            .child(div().absolute().size_full())
            .into_any_element()
    }

    /// The wallpaper, blurred so much that only its colours are left.
    pub(super) fn backdrop(&self, (width, height): (f32, f32), radius: f32) -> Div {
        div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(width))
            .h(px(height))
            .rounded(px(radius))
            .bg(rgb(0x33362f))
            .children(
                self.calm
                    .clone()
                    .map(|calm| filling(calm, (width, height), radius)),
            )
    }

    pub(super) fn wear(&mut self, id: &str, cx: &mut Context<Self>) {
        if cx.global::<Desk>().config.style == id {
            return;
        }
        let name = self.dress_name(id);
        let id = id.to_owned();
        let toast = format!("Your widgets wear {name} now");
        self.edit(Some(toast), cx, |config: &mut Config| config.style = id);
        self.reload(cx);
    }

    fn bring(&mut self, instance: &str, cx: &mut Context<Self>) {
        let main = cx.global::<Desk>().screens.first();
        if let Some(main) = main.map(|screen| screen.name.clone()) {
            self.move_to(instance, &main, cx);
        }
    }
}

pub(super) fn columns(room: f32, least: f32) -> usize {
    (((room + 8.) / (least + 8.)) as usize).max(2)
}

pub(super) fn shape_of(size: trilith_runtime::manifest::Size, cell: f32, ink: gpui::Hsla) -> Div {
    div()
        .w(px(f32::from(size.columns) * cell))
        .h(px(f32::from(size.rows) * cell))
        .rounded(px(3.))
        .border(px(1.5))
        .border_color(ink)
}

fn caption(name: impl Into<SharedString>, note: &'static str, colors: Colors) -> Div {
    div()
        .h(px(50.))
        .pt(px(8.))
        .px(px(4.))
        .flex()
        .items_center()
        .justify_between()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(name.into()))
        .child(
            div()
                .text_size(px(13.))
                .text_color(colors.quiet)
                .child(note),
        )
}

/// GPUI clips to rectangles, so round corners are covered up instead.
fn corners(colors: Colors) -> [Div; 2] {
    let around = div()
        .absolute()
        .inset(px(-CORNER))
        .rounded(px(CORNER * 2.))
        .border(px(CORNER))
        .border_color(colors.floor);
    let line = div()
        .absolute()
        .inset_0()
        .rounded(px(CORNER))
        .border_1()
        .border_color(colors.border);
    [around, line]
}

pub(super) fn small_icon(name: &str, colors: Colors) -> gpui::Stateful<Div> {
    div()
        .id(SharedString::from(name.to_owned()))
        .size(px(28.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(round::CONTROL))
        .hover(|style| style.bg(colors.hover))
        .child(icon(name, 14., colors.ink))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_shows_the_widget_and_nothing_outside() {
        let screen = [0., 0., 3440., 1440.];
        let stage = (696., 732.);
        for widget in [[16., 16., 368., 368.], [2864., 1000., 560., 368.]] {
            let [x, y, scale] = closeup(widget, screen, stage);
            assert!(x <= 0. && y <= 0.);
            assert!(x + 3440. * scale >= stage.0 - 0.01);
            assert!(y + 1440. * scale >= stage.1 - 0.01);
            let left = x + widget[0] * scale;
            assert!(left >= 0. && left + widget[2] * scale <= stage.0);
        }
    }

    #[test]
    fn all_screens_fit_on_the_stage() {
        let [x, y, scale] = fitting([-100., 0., 5460., 1540.], (1028., 430.), 18.);
        assert!(((x - 100. * scale) - 18.).abs() < 0.01);
        assert!(y >= 18. && y + 1540. * scale <= 412.01);
    }
}
