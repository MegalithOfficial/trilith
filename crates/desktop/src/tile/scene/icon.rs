//! Built-in icons as shapes, so that they can have any paint and size.

use super::*;
use kurbo::{Affine, BezPath, PathEl};
use std::sync::{LazyLock, Mutex};
use trilith_icons::{Weight, drawing};

/// The front and the fainter back.
type Shapes = Arc<(Vec<Step>, Vec<Step>)>;
/// Shapes by name, weight and the bits of their size.
type Known = HashMap<(String, Weight, u32), Shapes>;

pub(super) fn icon(icon: &wire::Icon) -> Shapes {
    static KNOWN: LazyLock<Mutex<Known>> = LazyLock::new(Mutex::default);
    let weight = match icon.weight {
        wire::Weight::Thin => Weight::Thin,
        wire::Weight::Light => Weight::Light,
        wire::Weight::Regular => Weight::Regular,
        wire::Weight::Bold => Weight::Bold,
        wire::Weight::Fill => Weight::Fill,
        wire::Weight::Duotone => Weight::Duotone,
    };
    let key = (icon.name.clone(), weight, icon.size.to_bits());
    let mut known = KNOWN.lock().unwrap_or_else(|known| known.into_inner());
    if let Some(shapes) = known.get(&key) {
        return shapes.clone();
    }
    // A design may ask for another size every time.
    if known.len() > 500 {
        known.clear();
    }
    let drawing = drawing(&icon.name, weight);
    let shapes = Arc::new((
        steps(drawing.front, drawing.side, icon.size),
        steps(drawing.back, drawing.side, icon.size),
    ));
    known.insert(key, shapes.clone());
    shapes
}

fn steps(shape: &str, side: f32, size: f32) -> Vec<Step> {
    // All drawings are tested to be readable.
    let mut path = BezPath::from_svg(shape).unwrap_or_default();
    let (scale, half) = (f64::from(size / side), f64::from(size / 2.));
    path.apply_affine(Affine::translate((-half, -half)) * Affine::scale(scale));
    let point = |at: kurbo::Point| wire::Point {
        x: at.x as f32,
        y: at.y as f32,
    };
    let mut last = kurbo::Point::ZERO;
    path.elements()
        .iter()
        .map(|element| {
            let before = last;
            last = element.end_point().unwrap_or(last);
            match *element {
                PathEl::MoveTo(to) => Step::MoveTo(point(to)),
                PathEl::LineTo(to) => Step::LineTo(point(to)),
                PathEl::QuadTo(by, to) => Step::CurveTo((
                    point(before.lerp(by, 2. / 3.)),
                    point(to.lerp(by, 2. / 3.)),
                    point(to),
                )),
                PathEl::CurveTo(a, b, to) => Step::CurveTo((point(a), point(b), point(to))),
                PathEl::ClosePath => Step::Close,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drawing_is_readable() {
        for weight in Weight::ALL {
            for name in trilith_icons::NAMES {
                let drawing = drawing(name, weight);
                assert!(BezPath::from_svg(drawing.front).is_ok(), "{name}");
                assert!(BezPath::from_svg(drawing.back).is_ok(), "{name}");
            }
        }
    }

    #[test]
    fn icons_are_around_their_origin() {
        let shapes = icon(&wire::Icon {
            name: "circle".into(),
            size: 100.,
            weight: wire::Weight::Fill,
        });
        for step in &shapes.0 {
            if let Step::MoveTo(to) | Step::LineTo(to) | Step::CurveTo((_, _, to)) = step {
                assert!(to.x.hypot(to.y) < 51., "{to:?}");
            }
        }
    }
}
