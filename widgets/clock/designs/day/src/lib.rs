use std::f32::consts::PI;
use trilith_design::prelude::*;

#[derive(Deserialize)]
struct Time {
    now: Now,
    hours24: bool,
}

#[derive(Deserialize)]
struct Now {
    hour: u8,
    minute: u8,
}

/// The sky by the hour: top, horizon, far hill, near hill.
const SKY: [(f32, [&str; 4]); 8] = [
    (0., ["#0b1033", "#232a63", "#161b45", "#0c1030"]),
    (5., ["#141a4a", "#4a3f7d", "#262457", "#14153a"]),
    (6.5, ["#4a5aa8", "#ffab7a", "#6b4f7e", "#33305c"]),
    (9., ["#4f9fe0", "#cfe9f5", "#6fae7a", "#2f7350"]),
    (16., ["#4795dc", "#d8ecf0", "#74ad6d", "#2f6f4b"]),
    (18.5, ["#5a4a94", "#ff9360", "#7d4a68", "#3a2850"]),
    (20.5, ["#151a4c", "#54407c", "#2a2356", "#161538"]),
    (24., ["#0b1033", "#232a63", "#161b45", "#0c1030"]),
];

const RISE: f32 = 6.5;
const SET: f32 = 18.5;

fn sky(hour: f32) -> [Color; 4] {
    let next = SKY
        .iter()
        .position(|(at, _)| *at > hour)
        .unwrap_or(SKY.len() - 1);
    let ((before, from), (after, to)) = (SKY[next - 1], SKY[next]);
    let part = (hour - before) / (after - before);
    std::array::from_fn(|index| mix(from[index], to[index], part))
}

/// A hill that fills the bottom of the tile, including its round corners.
fn hill(w: f32, h: f32, radius: f32, left: f32, right: f32, bump: f32) -> Layer {
    let k = radius * 0.45;
    path(|p| {
        p.start(0., left)
            .curve((w * 0.3, left - bump), (w * 0.62, right + bump), (w, right))
            .line(w, h - radius)
            .curve((w, h - k), (w - k, h), (w - radius, h))
            .line(radius, h)
            .curve((k, h), (0., h - k), (0., h - radius))
            .close()
    })
}

fn draw(Time { now, hours24 }: Time, place: &Place) -> Scene {
    let (w, h) = (place.width, place.height);
    let hour = f32::from(now.hour) + f32::from(now.minute) / 60.;
    let [top, horizon, far, near] = sky(hour);
    let day = (RISE..SET).contains(&hour);

    // The sun by day and the moon by night cross on the same arc.
    let part = if day {
        (hour - RISE) / (SET - RISE)
    } else {
        ((hour - SET).rem_euclid(24.)) / (24. - SET + RISE)
    };
    let x = w * (0.08 + 0.84 * part);
    let y = h * (0.72 - 0.52 * (part * PI).sin());
    let size = h.min(w) * 0.12;

    let shown = match (now.hour, hours24) {
        (hour, true) => hour,
        (hour, false) => (hour + 11) % 12 + 1,
    };
    let stars = (0..26).filter(|_| !day).map(|index| {
        // Scattered, but the same every time.
        let spread = |step: f32| (index as f32 * step).fract();
        let size = 0.7 + spread(0.37) * 1.1;
        circle(size)
            .fill("#ffffff")
            .opacity(0.35 + spread(0.73) * 0.65)
            .at(
                w * (0.04 + 0.92 * spread(0.618)),
                h * (0.06 + 0.5 * spread(0.414)),
            )
            .enter(|from| from.opacity(0.))
            .delay(index * 30)
    });
    let rise = |layer: Layer| {
        layer
            .at(x, y)
            .enter(|from| from.at(x - w * 0.12, h * 0.95))
            .spring(40., 12.)
    };
    let light = Color::from(if day { "#fff3b8" } else { "#e9ecff" });
    let body = if day {
        circle(size)
    } else {
        // Round on one side and hollow on the other.
        let r = size;
        path(|p| {
            p.start(0., -r)
                .curve((-r * 1.333, -r), (-r * 1.333, r), (0., r))
                .curve((-r * 0.62, r * 0.6), (-r * 0.62, -r * 0.6), (0., -r))
                .close()
        })
        .turn(-0.07)
    };

    Scene::new()
        .add(rect(w, h).radius(28.).fill(gradient(top, horizon)))
        .extend(stars)
        .add(
            // The clip keeps its light out of the round corners at the bottom.
            group([rise(circle(size * 3.2)).name("glow").fill(radial(
                light.alpha(if day { 0.55 } else { 0.3 }),
                light.alpha(0.),
            ))])
            .clip(0., 0., w, h - 28.),
        )
        .add(rise(body).name("body").fill(light))
        .add(hill(w, h, 28., h * 0.74, h * 0.62, h * 0.16).fill(far))
        .add(hill(w, h, 28., h * 0.78, h * 0.86, h * 0.12).fill(near))
        .add(
            text(format!("{shown}:{:02}", now.minute))
                .font("Trilith Bricolage")
                .weight(600.)
                .size(26.)
                .fill("#ffffff")
                .at(20., h - 16.),
        )
}

trilith_design::design!(draw);
