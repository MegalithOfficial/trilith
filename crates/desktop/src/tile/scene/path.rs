//! Lines and shapes, and parts of them.

use super::*;

/// A rectangle with round corners as a path.
pub(super) fn outline(block: &Block) -> Vec<Step> {
    let (l, t) = (block.left, block.top);
    let (r, b) = (l + block.width, t + block.height);
    let radius = &block.radius;
    let at = |x, y| wire::Point { x, y };
    // How far the handles of a curve reach to look like a quarter circle.
    let k = 1. - 0.5523;
    let (a, c, d, e) = (
        radius.top_left,
        radius.top_right,
        radius.bottom_right,
        radius.bottom_left,
    );
    vec![
        Step::MoveTo(at(l + a, t)),
        Step::LineTo(at(r - c, t)),
        Step::CurveTo((at(r - c * k, t), at(r, t + c * k), at(r, t + c))),
        Step::LineTo(at(r, b - d)),
        Step::CurveTo((at(r, b - d * k), at(r - d * k, b), at(r - d, b))),
        Step::LineTo(at(l + e, b)),
        Step::CurveTo((at(l + e * k, b), at(l, b - e * k), at(l, b - e))),
        Step::LineTo(at(l, t + a)),
        Step::CurveTo((at(l, t + a * k), at(l + a * k, t), at(l + a, t))),
        Step::Close,
    ]
}

pub(super) fn follow(steps: &[Step], place: &Placed, path: &mut PathBuilder) {
    for step in steps {
        match step {
            Step::MoveTo(to) => path.move_to(place.point(to.x, to.y)),
            Step::LineTo(to) => path.line_to(place.point(to.x, to.y)),
            Step::CurveTo((a, b, to)) => path.cubic_bezier_to(
                place.point(to.x, to.y),
                place.point(a.x, a.y),
                place.point(b.x, b.y),
            ),
            Step::Close => path.close(),
        }
    }
}

pub(super) fn shape(
    steps: &[Step],
    place: &Placed,
    fill: &Paint,
    rule: FillRule,
    window: &mut Window,
) {
    let options = gpui::FillOptions { fill_rule: rule };
    let mut path = PathBuilder::fill().with_style(PathStyle::Fill(options));
    follow(steps, place, &mut path);
    if let Ok(path) = path.build() {
        window.paint_path(path, background(fill, place.turn));
    }
}

pub(super) fn line(steps: &[Step], place: &Placed, stroke: &Stroke, window: &mut Window) {
    if stroke.width <= 0. || place.drawn < 0.0005 {
        return;
    }
    let scale = place.scale.abs();
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: stroke.width * scale,
        line_cap: match stroke.cap {
            Cap::Butt => LineCap::Butt,
            Cap::Round => LineCap::Round,
            Cap::Square => LineCap::Square,
        },
        line_join: if stroke.cap == Cap::Round {
            LineJoin::Round
        } else {
            LineJoin::Miter
        },
        ..Default::default()
    }));
    if !stroke.dashes.is_empty() {
        let dashes: Vec<_> = stroke
            .dashes
            .iter()
            .map(|length| px(length * scale))
            .collect();
        path = path.dash_array(&dashes);
    }
    if place.drawn < 0.9995 {
        for piece in start_of(steps, place.drawn) {
            for (index, (x, y)) in piece.into_iter().enumerate() {
                let to = place.point(x, y);
                if index == 0 {
                    path.move_to(to)
                } else {
                    path.line_to(to)
                }
            }
        }
    } else {
        follow(steps, place, &mut path);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, background(&stroke.paint, place.turn));
    }
}

/// The first `part` of a path by length, in straight pieces.
pub(super) fn start_of(steps: &[Step], part: f32) -> Vec<Vec<(f32, f32)>> {
    const PIECES: usize = 20;
    let mut lines: Vec<Vec<(f32, f32)>> = Vec::new();
    for step in steps {
        let from = lines
            .last()
            .and_then(|line| line.last())
            .copied()
            .unwrap_or_default();
        match step {
            Step::MoveTo(to) => {
                lines.push(vec![(to.x, to.y)]);
                continue;
            }
            _ if lines.is_empty() => lines.push(vec![from]),
            _ => {}
        }
        let line = lines.last_mut().expect("there is one by now");
        match step {
            Step::MoveTo(_) => {}
            Step::LineTo(to) => line.push((to.x, to.y)),
            Step::Close => line.push(line[0]),
            Step::CurveTo((a, b, to)) => line.extend((1..=PIECES).map(|piece| {
                let t = piece as f32 / PIECES as f32;
                let u = 1. - t;
                let mix = |p0: f32, p1: f32, p2: f32, p3: f32| {
                    u * u * u * p0 + 3. * u * u * t * p1 + 3. * u * t * t * p2 + t * t * t * p3
                };
                (mix(from.0, a.x, b.x, to.x), mix(from.1, a.y, b.y, to.y))
            })),
        }
    }
    let length = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let total: f32 = lines
        .iter()
        .flat_map(|line| line.windows(2))
        .map(|pair| length(pair[0], pair[1]))
        .sum();
    let mut left = total * part;
    let mut result = Vec::new();
    for line in lines {
        let mut kept = vec![line[0]];
        for pair in line.windows(2) {
            let step = length(pair[0], pair[1]);
            if step >= left {
                let part = left / step.max(1e-6);
                kept.push((
                    pair[0].0 + (pair[1].0 - pair[0].0) * part,
                    pair[0].1 + (pair[1].1 - pair[0].1) * part,
                ));
                result.push(kept);
                return result;
            }
            left -= step;
            kept.push(pair[1]);
        }
        result.push(kept);
    }
    result
}
