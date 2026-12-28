//! Round and drawn things.

use super::*;

pub(super) fn on_circle(center: Point<Pixels>, radius: f32, turn: f32) -> Point<Pixels> {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    point(center.x + px(radius * sin), center.y - px(radius * cos))
}

pub(super) fn circle(path: &mut PathBuilder, center: Point<Pixels>, radius: f32) {
    let radii = point(px(radius), px(radius));
    path.move_to(on_circle(center, radius, 0.));
    path.arc_to(radii, px(0.), false, true, on_circle(center, radius, 0.5));
    path.arc_to(radii, px(0.), false, true, on_circle(center, radius, 1.));
    path.close();
}

/// A pie that is `level` full.
pub(super) fn disc(level: f32, fill: Hsla, track: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let center = bounds.center();
            let radius = f32::from(bounds.size.width) / 2.;
            let mut back = PathBuilder::fill();
            circle(&mut back, center, radius);
            if let Ok(path) = back.build() {
                window.paint_path(path, track);
            }
            let mut slice = PathBuilder::fill();
            if level > 0.999 {
                circle(&mut slice, center, radius);
            } else {
                slice.move_to(center);
                slice.line_to(on_circle(center, radius, 0.));
                slice.arc_to(
                    point(px(radius), px(radius)),
                    px(0.),
                    level > 0.5,
                    true,
                    on_circle(center, radius, level),
                );
                slice.close();
            }
            if let Ok(path) = slice.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .size_full()
}

pub(super) fn arc(level: f32, scale: f32, fill: Hsla, track: Hsla) -> impl IntoElement {
    let thick = 8. * scale;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let radius = f32::from(bounds.size.width) / 2. - thick / 2.;
            let mut back = PathBuilder::stroke(px(thick));
            circle(&mut back, bounds.center(), radius);
            if let Ok(path) = back.build() {
                window.paint_path(path, track);
            }
            // A full turn ends where it starts, which would draw nothing.
            let level = level.min(0.999);
            let mut front = PathBuilder::stroke(px(thick));
            front.move_to(on_circle(bounds.center(), radius, 0.));
            front.arc_to(
                point(px(radius), px(radius)),
                px(0.),
                level > 0.5,
                true,
                on_circle(bounds.center(), radius, level),
            );
            if let Ok(path) = front.build() {
                window.paint_path(path, fill);
            }
        },
    )
    .size_full()
}

pub(super) fn line(
    values: &[f32],
    bounds: Bounds<Pixels>,
    scale: f32,
    ink: Hsla,
    fill: Hsla,
    window: &mut Window,
) {
    if values.len() < 2 {
        return;
    }
    let step = f32::from(bounds.size.width) / (values.len() - 1) as f32;
    let height = f32::from(bounds.size.height) - 4. * scale;
    let at = |index: usize| {
        point(
            bounds.origin.x + px(step * index as f32),
            bounds.origin.y + px(2. * scale + height * (1. - values[index].clamp(0., 1.))),
        )
    };
    let mut area = PathBuilder::fill();
    let mut top = PathBuilder::stroke(px(2. * scale));
    area.move_to(point(bounds.origin.x, bounds.bottom()));
    top.move_to(at(0));
    for index in 0..values.len() {
        area.line_to(at(index));
        if index > 0 {
            top.line_to(at(index));
        }
    }
    area.line_to(point(bounds.right(), bounds.bottom()));
    area.close();
    if let Ok(path) = area.build() {
        window.paint_path(path, fill.alpha(fill.a.min(0.25)));
    }
    if let Ok(path) = top.build() {
        window.paint_path(path, ink);
    }
}

pub(super) fn weather(sky: Sky, night: bool, ink: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let unit = f32::from(bounds.size.width) / 20.;
            let place = |x: f32, y: f32| {
                point(
                    bounds.origin.x + px(x * unit),
                    bounds.origin.y + px(y * unit),
                )
            };
            let mut round = |x, y, radius: f32, color| {
                let mut path = PathBuilder::fill();
                circle(&mut path, place(x, y), radius * unit);
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            match sky {
                Sky::Clear => round(10., 10., if night { 5. } else { 7. }, ink),
                Sky::Partly => round(14., 6., 4., ink.alpha(0.6)),
                _ => {}
            }
            if sky != Sky::Clear {
                for (x, y, radius) in [(6., 11., 3.5), (11., 8.5, 4.5), (15., 11.5, 3.)] {
                    round(x, y, radius, ink);
                }
            }
            if matches!(sky, Sky::Rain | Sky::Snow | Sky::Storm) {
                for x in [6., 10., 14.] {
                    round(x, 17.5, if sky == Sky::Snow { 1. } else { 0.7 }, ink);
                }
            }
        },
    )
    .size_full()
}
