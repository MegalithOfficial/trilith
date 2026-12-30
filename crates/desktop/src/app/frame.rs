use crate::ui::{Colors, round};
use gpui::{
    AnyElement, Bounds, BoxShadow, CursorStyle, Decorations, HitboxBehavior, MouseButton, Pixels,
    Point, ResizeEdge, Size, Window, black, canvas, div, point, prelude::*, px,
};

const SHADOW: Pixels = px(16.);
const RADIUS: Pixels = px(round::WINDOW);
const BORDER: Pixels = px(1.);

/// Of the corners inside the border of the window.
pub fn radius(window: &Window) -> Pixels {
    match window.window_decorations() {
        Decorations::Client { tiling } if !tiling.is_tiled() => RADIUS - BORDER,
        _ => px(0.),
    }
}

pub fn corner(window: &Window) -> Point<Pixels> {
    match window.window_decorations() {
        Decorations::Client { tiling } if !tiling.is_tiled() => {
            point(SHADOW + BORDER, SHADOW + BORDER)
        }
        _ => Point::default(),
    }
}

/// The room for what is in the window.
pub fn room(window: &Window) -> (f32, f32) {
    let around = match window.window_decorations() {
        Decorations::Client { tiling } if !tiling.is_tiled() => 2. * f32::from(SHADOW + BORDER),
        _ => 0.,
    };
    let size = window.viewport_size();
    (
        f32::from(size.width) - around,
        f32::from(size.height) - around,
    )
}

pub fn frame(content: impl IntoElement, colors: Colors, window: &mut Window) -> AnyElement {
    let body = div()
        .size_full()
        .bg(colors.floor)
        .overflow_hidden()
        .child(content);
    let Decorations::Client { tiling } = window.window_decorations() else {
        window.set_client_inset(px(0.));
        return body.into_any_element();
    };
    let inset = if tiling.is_tiled() { px(0.) } else { SHADOW };
    window.set_client_inset(inset);
    if tiling.is_tiled() {
        return body.into_any_element();
    }
    let edges = canvas(
        |_, window, _| {
            let all = Bounds::new(point(px(0.), px(0.)), window.viewport_size());
            window.insert_hitbox(all, HitboxBehavior::Normal)
        },
        |_, hitbox, window, _| {
            if let Some(edge) = edge(window.mouse_position(), window.viewport_size()) {
                window.set_cursor_style(cursor(edge), &hitbox);
            }
        },
    );
    div()
        .size_full()
        .relative()
        .p(SHADOW)
        .child(edges.absolute().inset_0().size_full())
        .on_mouse_move(|_, window, _| window.refresh())
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            if let Some(edge) = edge(event.position, window.viewport_size()) {
                window.start_window_resize(edge);
            }
        })
        .child(
            body.rounded(RADIUS)
                .border_1()
                .border_color(colors.border)
                .shadow(vec![
                    BoxShadow::new(px(0.), px(3.), black().opacity(0.28)).blur_radius(px(12.)),
                ])
                .cursor(CursorStyle::Arrow)
                .on_mouse_move(|_, _, cx| cx.stop_propagation()),
        )
        .into_any_element()
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

fn edge(at: Point<Pixels>, size: Size<Pixels>) -> Option<ResizeEdge> {
    let near = |distance: Pixels| distance < SHADOW * 2.;
    let on = |distance: Pixels| distance < SHADOW;
    let (left, right) = (at.x, size.width - at.x);
    let (top, bottom) = (at.y, size.height - at.y);
    if !(on(left) || on(right) || on(top) || on(bottom)) {
        return None;
    }
    Some(match (near(left), near(right), near(top), near(bottom)) {
        (true, _, true, _) => ResizeEdge::TopLeft,
        (_, true, true, _) => ResizeEdge::TopRight,
        (true, _, _, true) => ResizeEdge::BottomLeft,
        (_, true, _, true) => ResizeEdge::BottomRight,
        (true, ..) => ResizeEdge::Left,
        (_, true, ..) => ResizeEdge::Right,
        (_, _, true, _) => ResizeEdge::Top,
        _ => ResizeEdge::Bottom,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    #[test]
    fn edges_are_only_around_the_window() {
        let all = size(px(1000.), px(800.));
        let at = |x: f32, y: f32| edge(point(px(x), px(y)), all);
        assert_eq!(at(500., 400.), None);
        assert_eq!(at(20., 20.), None);
        assert_eq!(at(4., 400.), Some(ResizeEdge::Left));
        assert_eq!(at(996., 400.), Some(ResizeEdge::Right));
        assert_eq!(at(500., 4.), Some(ResizeEdge::Top));
        assert_eq!(at(500., 796.), Some(ResizeEdge::Bottom));
        assert_eq!(at(4., 25.), Some(ResizeEdge::TopLeft));
        assert_eq!(at(980., 797.), Some(ResizeEdge::BottomRight));
    }
}
