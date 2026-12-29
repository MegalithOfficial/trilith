use super::Colors;
use gpui::{
    App, Bounds, Canvas, DispatchPhase, Hitbox, HitboxBehavior, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Point, Window, canvas, div, point, prelude::*, px,
    relative, rgb,
};
use std::{cell::Cell, rc::Rc};

/// The area that is dragged in at the moment.
pub type Held = Rc<Cell<Option<&'static str>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Start,
    Move,
    End,
}

/// Fills its parent and says where the pointer is in it, from 0 to 1 each way.
pub fn area(
    name: &'static str,
    held: Held,
    tell: impl Fn(Point<f32>, Step, &mut Window, &mut App) + 'static,
) -> Canvas<Hitbox> {
    let tell = Rc::new(tell);
    let place = |bounds: Bounds<Pixels>, at: Point<Pixels>| {
        let part = |at: Pixels, start: Pixels, length: Pixels| {
            (f32::from(at - start) / f32::from(length).max(1.)).clamp(0., 1.)
        };
        point(
            part(at.x, bounds.origin.x, bounds.size.width),
            part(at.y, bounds.origin.y, bounds.size.height),
        )
    };
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            let (held_, tell_) = (held.clone(), tell.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble
                    && event.button == MouseButton::Left
                    && hitbox.is_hovered(window)
                {
                    held_.set(Some(name));
                    tell_(place(bounds, event.position), Step::Start, window, cx);
                    cx.stop_propagation();
                }
            });
            let (held_, tell_) = (held.clone(), tell.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && held_.get() == Some(name) {
                    let step = if event.dragging() {
                        Step::Move
                    } else {
                        held_.set(None);
                        Step::End
                    };
                    tell_(place(bounds, event.position), step, window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && held.get() == Some(name) {
                    held.set(None);
                    tell(place(bounds, event.position), Step::End, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_full()
}

/// `part` is from 0 to 1. Without a `line` of its own it fills up to there.
pub fn slider(
    name: &'static str,
    part: f32,
    line: Option<gpui::Div>,
    colors: Colors,
    held: Held,
    tell: impl Fn(f32, Step, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    const KNOB: f32 = 18.;
    let part = part.clamp(0., 1.);
    let line = line.unwrap_or_else(|| {
        div().h(px(4.)).bg(colors.border).child(
            div()
                .h_full()
                .w(relative(part))
                .rounded_full()
                .bg(colors.accent),
        )
    });
    div()
        .id(name)
        .relative()
        .h(px(28.))
        .w_full()
        .flex()
        .items_center()
        .cursor_pointer()
        .child(line.w_full().rounded_full())
        .child(
            div().absolute().inset_0().mr(px(KNOB)).child(
                div()
                    .absolute()
                    .left(relative(part))
                    .top(px((28. - KNOB) / 2.))
                    .size(px(KNOB))
                    .rounded_full()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(gpui::rgba(0x00000033))
                    .shadow_sm(),
            ),
        )
        .child(area(name, held, move |at, step, window, cx| {
            tell(at.x, step, window, cx);
        }))
}
