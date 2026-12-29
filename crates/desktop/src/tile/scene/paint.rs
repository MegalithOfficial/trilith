use super::*;

pub(super) fn color(color: u32) -> Hsla {
    gpui::rgba(color).into()
}

pub(super) fn paint(
    layer: &Layer,
    place: &Placed,
    image: &Option<Arc<RenderImage>>,
    lit: Option<&Lit>,
    files: &Files,
    window: &mut Window,
) {
    let block = match &layer.content {
        Content::Block(block) => Some(block),
        Content::Image(image) => Some(&image.block),
        _ => None,
    };
    if let Some(block) = block
        && !layer.shadows.is_empty()
    {
        let scale = place.scale.abs();
        let shadows: Vec<_> = layer
            .shadows
            .iter()
            .map(|shadow| BoxShadow {
                color: color(shadow.color),
                offset: point(px(shadow.across * scale), px(shadow.down * scale)),
                blur_radius: px(shadow.blur * scale),
                spread_radius: px(shadow.spread * scale),
                inset: false,
            })
            .collect();
        window.paint_drop_shadows(place.bounds(block), corners(block, scale), &shadows);
    }
    match &layer.content {
        Content::Group | Content::Field(_) => {}
        Content::Block(block) => {
            let half = block.width.max(block.height) / 2. - 0.01;
            let round = block.radius.top_left >= half
                && block.radius.top_right >= half
                && block.radius.bottom_right >= half
                && block.radius.bottom_left >= half
                && (block.left + block.width / 2.).abs() < 0.01
                && (block.top + block.height / 2.).abs() < 0.01;
            if let (Some(image), true) = (image, place.is_straight() || round) {
                let (shown, corners) = place.cut(block);
                let bounds = place.bounds(block);
                let _ = window.paint_image(shown, bounds, corners, image.clone(), 0, false);
            } else if let Some(fill) = &layer.fill {
                if place.is_straight() || round {
                    let (bounds, corners) = match fill {
                        Paint::Solid(_) => place.cut(block),
                        // Cutting it would squeeze the gradient.
                        Paint::Gradient(_) => {
                            (place.bounds(block), corners(block, place.scale.abs()))
                        }
                    };
                    let quad = gpui::fill(bounds, background(fill, place.turn));
                    window.paint_quad(quad.corner_radii(corners));
                } else {
                    shape(&outline(block), place, fill, FillRule::EvenOdd, window);
                }
            }
            if let Some(stroke) = &layer.outline {
                line(&outline(block), place, stroke, window);
            }
        }
        Content::Path(steps) => {
            if let Some(fill) = &layer.fill {
                shape(steps, place, fill, FillRule::EvenOdd, window);
            }
            if let Some(stroke) = &layer.outline {
                line(steps, place, stroke, window);
            }
        }
        Content::Icon(shown) => {
            let (front, back) = &*icon(shown);
            if let Some(fill) = &layer.fill {
                if !back.is_empty() {
                    let fill = faint(fill, trilith_icons::BACK);
                    shape(back, place, &fill, FillRule::NonZero, window);
                }
                shape(front, place, fill, FillRule::NonZero, window);
            }
            if let Some(stroke) = &layer.outline {
                line(front, place, stroke, window);
            }
        }
        Content::Image(shown) => {
            if let Some(image) = image {
                let bounds = place.bounds(&shown.block);
                let natural = image.size(0);
                let (w, h) = (
                    natural.width.0.max(1) as f32,
                    natural.height.0.max(1) as f32,
                );
                let across = f32::from(bounds.size.width) / w;
                let down = f32::from(bounds.size.height) / h;
                let (across, down) = match shown.fit {
                    Fit::Cover => (across.max(down), across.max(down)),
                    Fit::Contain => (across.min(down), across.min(down)),
                    Fit::Stretch => (across, down),
                };
                let picture =
                    Bounds::centered_at(bounds.center(), size(px(w * across), px(h * down)));
                let (bounds, corners) = place.cut(&shown.block);
                let _ = window.paint_image(bounds, picture, corners, image.clone(), 0, false);
            } else if let Some(fill) = &layer.fill {
                shape(
                    &outline(&shown.block),
                    place,
                    fill,
                    FillRule::EvenOdd,
                    window,
                );
            }
        }
        Content::Text(text) => {
            if let Some(lit) = lit {
                write(text, layer, place, lit, files, window);
            }
        }
    }
}

pub(super) fn faint(paint: &Paint, part: f32) -> Paint {
    let faint = |color: u32| color & 0xffff_ff00 | ((color & 0xff) as f32 * part).round() as u32;
    match paint {
        Paint::Solid(color) => Paint::Solid(faint(*color)),
        Paint::Gradient(gradient) => {
            let mut gradient = gradient.clone();
            for stop in &mut gradient.stops {
                stop.color = faint(stop.color);
            }
            Paint::Gradient(gradient)
        }
    }
}

pub(super) fn corners(block: &Block, scale: f32) -> Corners<Pixels> {
    Corners {
        top_left: px(block.radius.top_left * scale),
        top_right: px(block.radius.top_right * scale),
        bottom_right: px(block.radius.bottom_right * scale),
        bottom_left: px(block.radius.bottom_left * scale),
    }
}

pub(super) fn background(paint: &Paint, turned: f32) -> Background {
    match paint {
        Paint::Solid(solid) => solid_background(color(*solid)),
        Paint::Gradient(gradient) => {
            // GPUI's paths only support gradients with two stops.
            let (Some(first), Some(last)) = (gradient.stops.first(), gradient.stops.last()) else {
                return solid_background(gpui::transparent_black());
            };
            linear_gradient(
                ((gradient.turn + turned) * 360.).rem_euclid(360.),
                linear_color_stop(color(first.color), first.at),
                linear_color_stop(color(last.color), last.at.max(first.at + 0.001)),
            )
        }
    }
}

pub(super) fn raster(gradient: &wire::Gradient, width: u32, height: u32) -> RenderImage {
    let stops: Vec<(f32, [f32; 4])> = gradient
        .stops
        .iter()
        .map(|stop| {
            let Rgba { r, g, b, a } = gpui::rgba(stop.color);
            (stop.at, [r * a, g * a, b * a, a])
        })
        .collect();
    let shade = |at: f32| {
        let after = stops
            .iter()
            .position(|(stop, _)| *stop > at)
            .unwrap_or(stops.len());
        if after == 0 {
            return stops[0].1;
        }
        let (from, start) = stops[after - 1];
        let Some(&(to, end)) = stops.get(after) else {
            return start;
        };
        let part = (at - from) / (to - from).max(1e-6);
        std::array::from_fn(|index| start[index] + (end[index] - start[index]) * part)
    };
    let (sin, cos) = (gradient.turn * TAU).sin_cos();
    let (w, h) = (width as f32, height as f32);
    let length = (w * sin).abs() + (h * cos).abs();
    let picture = image::RgbaImage::from_fn(width, height, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - w / 2., y as f32 + 0.5 - h / 2.);
        let at = match gradient.spread {
            Spread::Linear => (dx * sin - dy * cos) / length + 0.5,
            Spread::Radial => (dx / w).hypot(dy / h) * 2.,
            Spread::Conic => (dx.atan2(-dy) / TAU - gradient.turn).rem_euclid(1.),
        };
        let [r, g, b, a] = shade(at);
        // `shade` returns premultiplied RGBA, GPUI expects straight BGRA.
        let channel = |value: f32| (value / a.max(1e-4) * 255.).round().clamp(0., 255.) as u8;
        image::Rgba([channel(b), channel(g), channel(r), (a * 255.).round() as u8])
    });
    RenderImage::new(vec![image::Frame::new(picture)])
}
